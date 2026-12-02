//! CFF fonts: the Type 1C and CIDFontType0C programs of PDF font files, and OpenType fonts with a
//! `CFF ` table. Reads the header, the INDEX structures, the Top DICT, the Private DICTs with
//! their local subroutines, the charset (glyph names, or CIDs for CID-keyed fonts) and FDSelect.
//! Glyph shapes come from the Type 2 interpreter.

use std::collections::HashMap;

use super::cff_names::STANDARD_STRINGS;
use super::type2::{self, Subrs};
use super::{
    CharGlyph, MAX_GLYPHS, Outline, bytes, invalid, offset_at, resolve_seac,
    units_per_em_from_matrix,
};
use crate::{PathSegment, PdfError};

/// The number of standard strings: string identifiers from here up index the String INDEX.
const STANDARD_COUNT: usize = 391;

/// An INDEX: the byte range of each item in the font's data.
#[derive(Debug, Default)]
pub(crate) struct Index {
    items: Vec<(usize, usize)>,
}

impl Index {
    /// Reads the INDEX at `at`. Returns it and the offset just past it.
    fn parse(data: &[u8], at: usize) -> Result<(Index, usize), PdfError> {
        let count = usize::from(super::u16_at(data, at)?);
        if count == 0 {
            return Ok((Index::default(), at + 2));
        }
        if count > MAX_GLYPHS {
            return Err(PdfError::Limit(format!(
                "INDEX has {count} items, over the limit of {MAX_GLYPHS}"
            )));
        }
        let size = usize::from(super::u8_at(data, at + 2)?);
        if !(1..=4).contains(&size) {
            return Err(invalid("INDEX offset size is not 1 to 4"));
        }
        let offsets_at = at + 3;
        let base = offsets_at + (count + 1) * size - 1;
        let mut offsets = Vec::with_capacity(count + 1);
        for i in 0..=count {
            offsets.push(offset_at(data, offsets_at + i * size, size)?);
        }
        let mut items = Vec::with_capacity(count);
        for pair in offsets.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            if from < 1 || to < from {
                return Err(invalid("INDEX offsets are out of order"));
            }
            let (start, end) = (base + from, base + to);
            if end > data.len() {
                return Err(invalid("INDEX item lies outside the font"));
            }
            items.push((start, end));
        }
        Ok((Index { items }, base + offsets[count]))
    }

    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    /// The bytes of item `i`.
    pub(crate) fn get<'a>(&self, data: &'a [u8], i: usize) -> Option<&'a [u8]> {
        let &(start, end) = self.items.get(i)?;
        data.get(start..end)
    }
}

/// The operands of each operator of a DICT. Two-byte operators `12 x` are keyed as `1200 + x`.
fn parse_dict(data: &[u8]) -> Result<HashMap<u16, Vec<f64>>, PdfError> {
    let mut out = HashMap::new();
    let mut operands: Vec<f64> = Vec::new();
    let mut at = 0;
    while let Some(&b) = data.get(at) {
        at += 1;
        match b {
            12 => {
                let op = super::u8_at(data, at)?;
                at += 1;
                out.insert(1200 + u16::from(op), std::mem::take(&mut operands));
            }
            0..=21 => {
                out.insert(u16::from(b), std::mem::take(&mut operands));
            }
            28 => {
                operands.push(f64::from(super::i16_at(data, at)?));
                at += 2;
            }
            29 => {
                operands.push(f64::from(super::i32_at(data, at)?));
                at += 4;
            }
            30 => {
                let (value, next) = real(data, at)?;
                operands.push(value);
                at = next;
            }
            32..=246 => operands.push(f64::from(b) - 139.0),
            247..=250 => {
                let w = super::u8_at(data, at)?;
                at += 1;
                operands.push((f64::from(b) - 247.0) * 256.0 + f64::from(w) + 108.0);
            }
            251..=254 => {
                let w = super::u8_at(data, at)?;
                at += 1;
                operands.push(-(f64::from(b) - 251.0) * 256.0 - f64::from(w) - 108.0);
            }
            _ => return Err(invalid("reserved byte in DICT")),
        }
        if operands.len() > 256 {
            return Err(invalid("DICT operand stack is too deep"));
        }
    }
    Ok(out)
}

/// A real number in DICT nibble form, starting at `at`. Returns the value and the next offset.
fn real(data: &[u8], mut at: usize) -> Result<(f64, usize), PdfError> {
    let mut text = String::new();
    'digits: loop {
        let byte = super::u8_at(data, at)?;
        at += 1;
        for nibble in [byte >> 4, byte & 0x0f] {
            match nibble {
                0..=9 => text.push(char::from(b'0' + nibble)),
                0xa => text.push('.'),
                0xb => text.push('E'),
                0xc => text.push_str("E-"),
                0xe => text.push('-'),
                0xf => break 'digits,
                _ => {}
            }
        }
        if text.len() > 64 {
            return Err(invalid("real number in DICT is too long"));
        }
    }
    let value = if text.is_empty() {
        0.0
    } else {
        text.parse::<f64>()
            .map_err(|_| invalid("malformed real number in DICT"))?
    };
    Ok((value, at))
}

/// The first `n` operands of `key`, or `None` when the operator is absent or short.
fn operands(dict: &HashMap<u16, Vec<f64>>, key: u16, n: usize) -> Option<&[f64]> {
    dict.get(&key).filter(|v| v.len() >= n).map(|v| &v[..n])
}

/// The offset operand of `key`, if present.
fn offset(dict: &HashMap<u16, Vec<f64>>, key: u16) -> Option<usize> {
    let v = *dict.get(&key)?.first()?;
    usize::try_from(v as i64).ok()
}

/// The local subroutines of a font dictionary's Private DICT, or none.
fn local_subrs(data: &[u8], dict: &HashMap<u16, Vec<f64>>) -> Result<Index, PdfError> {
    let Some(private) = operands(dict, 18, 2) else {
        return Ok(Index::default());
    };
    let size = usize::try_from(private[0] as i64).map_err(|_| invalid("bad Private size"))?;
    let at = usize::try_from(private[1] as i64).map_err(|_| invalid("bad Private offset"))?;
    let private_dict = parse_dict(bytes(data, at, size)?)?;
    match offset(&private_dict, 19) {
        Some(subrs) => Ok(Index::parse(data, at + subrs)?.0),
        None => Ok(Index::default()),
    }
}

/// A CFF font program.
#[derive(Debug)]
pub(crate) struct Cff {
    data: Vec<u8>,
    charstrings: Index,
    global: Index,
    /// Local subroutines: one entry, or one per font dictionary of a CID-keyed font.
    locals: Vec<Index>,
    /// For CID-keyed fonts, the font dictionary of each glyph.
    fd_select: Vec<u8>,
    cid_keyed: bool,
    /// Glyph index by glyph name, for simple fonts.
    names: HashMap<String, u32>,
    /// Glyph index by CID, for CID-keyed fonts.
    cids: HashMap<u32, u32>,
    units_per_em: f64,
}

impl Cff {
    pub(crate) fn parse(data: Vec<u8>) -> Result<Cff, PdfError> {
        let major = super::u8_at(&data, 0)?;
        let header_size = usize::from(super::u8_at(&data, 2)?);
        if major != 1 || header_size < 4 {
            return Err(invalid("not a CFF font"));
        }
        let (_names, at) = Index::parse(&data, header_size)?;
        let (tops, at) = Index::parse(&data, at)?;
        let (strings, at) = Index::parse(&data, at)?;
        let (global, _) = Index::parse(&data, at)?;

        let top_bytes = tops.get(&data, 0).ok_or_else(|| invalid("no Top DICT"))?;
        let top = parse_dict(top_bytes)?;
        if operands(&top, 1206, 1).is_some_and(|v| v[0] != 2.0) {
            return Err(invalid("only Type 2 charstrings are supported"));
        }
        let charstrings_at = offset(&top, 17).ok_or_else(|| invalid("no CharStrings offset"))?;
        let (charstrings, _) = Index::parse(&data, charstrings_at)?;
        let count = charstrings.len();
        if count == 0 {
            return Err(invalid("CFF font has no glyphs"));
        }
        let matrix: Option<Vec<f64>> = operands(&top, 1207, 6).map(<[f64]>::to_vec);
        let units_per_em = units_per_em_from_matrix(matrix.as_deref());

        let cid_keyed = top.contains_key(&1230);
        let (locals, fd_select) = if cid_keyed {
            let fd_array = offset(&top, 1236).ok_or_else(|| invalid("CID font has no FDArray"))?;
            let (fds, _) = Index::parse(&data, fd_array)?;
            let mut locals = Vec::with_capacity(fds.len());
            for i in 0..fds.len() {
                let fd = fds
                    .get(&data, i)
                    .ok_or_else(|| invalid("bad FDArray item"))?;
                locals.push(local_subrs(&data, &parse_dict(fd)?)?);
            }
            if locals.is_empty() {
                locals.push(Index::default());
            }
            let fd_select = match offset(&top, 1237) {
                Some(at) => read_fd_select(&data, at, count)?,
                None => vec![0; count],
            };
            (locals, fd_select)
        } else {
            (vec![local_subrs(&data, &top)?], Vec::new())
        };

        let charset = read_charset(&data, offset(&top, 15), count)?;
        let mut names = HashMap::new();
        let mut cids = HashMap::new();
        for (gid, &id) in charset.iter().enumerate() {
            let gid = gid as u32;
            if cid_keyed {
                cids.entry(u32::from(id)).or_insert(gid);
            } else if let Some(name) = sid_name(&data, &strings, id) {
                names.entry(name).or_insert(gid);
            }
        }

        Ok(Cff {
            data,
            charstrings,
            global,
            locals,
            fd_select,
            cid_keyed,
            names,
            cids,
            units_per_em,
        })
    }

    pub(crate) fn outline(&self, gid: u32) -> Result<Option<Outline>, PdfError> {
        if gid as usize >= self.charstrings.len() {
            return Ok(None);
        }
        let glyph = self.charstring_glyph(gid as usize)?;
        let segments = resolve_seac(glyph, &|code| self.standard_glyph(code))?;
        Ok(Some(Outline {
            segments,
            units_per_em: self.units_per_em,
        }))
    }

    fn charstring_glyph(&self, gid: usize) -> Result<CharGlyph, PdfError> {
        let fd = if self.cid_keyed {
            usize::from(self.fd_select.get(gid).copied().unwrap_or(0))
        } else {
            0
        };
        let local = self
            .locals
            .get(fd)
            .or_else(|| self.locals.first())
            .ok_or_else(|| invalid("no Private DICT"))?;
        let code = self
            .charstrings
            .get(&self.data, gid)
            .ok_or_else(|| invalid("glyph outside the CharStrings INDEX"))?;
        let subrs = Subrs {
            data: &self.data,
            global: &self.global,
            local,
        };
        type2::run(code, &subrs)
    }

    /// The path of the glyph with standard-encoding code `code`, for a seac accent or base.
    fn standard_glyph(&self, code: u8) -> Option<Vec<PathSegment>> {
        let name = crate::font::names::STANDARD[usize::from(code)];
        let gid = *self.names.get(name)?;
        self.charstring_glyph(gid as usize)
            .ok()
            .map(|glyph| glyph.segments)
    }

    /// The glyph named `name`, in a simple font.
    pub(crate) fn gid_for_name(&self, name: &str) -> Option<u32> {
        self.names.get(name).copied()
    }

    /// The glyph with CID `cid`: from the charset of a CID-keyed font, else the CID itself.
    pub(crate) fn gid_for_cid(&self, cid: u32) -> Option<u32> {
        if self.cid_keyed {
            self.cids.get(&cid).copied()
        } else {
            let gid = cid;
            ((gid as usize) < self.charstrings.len()).then_some(gid)
        }
    }
}

/// The charset as one identifier per glyph: an SID for simple fonts, a CID for CID-keyed fonts.
/// Predefined charsets (offsets 0 to 2) are read as the identity, which is correct for CID
/// fonts and approximates the ISOAdobe charset.
fn read_charset(data: &[u8], at: Option<usize>, count: usize) -> Result<Vec<u16>, PdfError> {
    let mut out = vec![0u16];
    let at = match at {
        None => return Ok(identity(count)),
        Some(at) if at <= 2 => return Ok(identity(count)),
        Some(at) => at,
    };
    let format = super::u8_at(data, at)?;
    let mut pos = at + 1;
    match format {
        0 => {
            while out.len() < count {
                out.push(super::u16_at(data, pos)?);
                pos += 2;
            }
        }
        1 | 2 => {
            while out.len() < count {
                let first = super::u16_at(data, pos)?;
                let left = if format == 1 {
                    usize::from(super::u8_at(data, pos + 2)?)
                } else {
                    usize::from(super::u16_at(data, pos + 2)?)
                };
                pos += if format == 1 { 3 } else { 4 };
                for k in 0..=left {
                    if out.len() >= count {
                        break;
                    }
                    out.push(first.wrapping_add(k as u16));
                }
            }
        }
        _ => return Err(invalid("unknown charset format")),
    }
    out.truncate(count);
    Ok(out)
}

fn identity(count: usize) -> Vec<u16> {
    (0..count).map(|g| g as u16).collect()
}

/// The font dictionary of each glyph in a CID-keyed font (FDSelect formats 0 and 3).
fn read_fd_select(data: &[u8], at: usize, count: usize) -> Result<Vec<u8>, PdfError> {
    match super::u8_at(data, at)? {
        0 => Ok(bytes(data, at + 1, count)?.to_vec()),
        3 => {
            let ranges = usize::from(super::u16_at(data, at + 1)?);
            let mut out = vec![0u8; count];
            let mut pos = at + 3;
            for _ in 0..ranges {
                let first = usize::from(super::u16_at(data, pos)?);
                let fd = super::u8_at(data, pos + 2)?;
                let next = usize::from(super::u16_at(data, pos + 3)?);
                pos += 3;
                for slot in out.iter_mut().take(next.min(count)).skip(first) {
                    *slot = fd;
                }
            }
            Ok(out)
        }
        _ => Err(invalid("unknown FDSelect format")),
    }
}

/// The glyph name of string identifier `sid`: a standard string, or an entry of the String INDEX.
fn sid_name(data: &[u8], strings: &Index, sid: u16) -> Option<String> {
    let sid = usize::from(sid);
    if sid < STANDARD_COUNT {
        return Some(STANDARD_STRINGS[sid].to_string());
    }
    let text = strings.get(data, sid - STANDARD_COUNT)?;
    Some(String::from_utf8_lossy(text).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::fixtures::{cff, cid_cff, fuzz, t2_num};

    /// `rmoveto 10 20`, `rlineto 100 0`, `rlineto 0 100`, `endchar`.
    fn square_charstring() -> Vec<u8> {
        let mut c = [t2_num(10), t2_num(20), vec![21]].concat();
        c.extend([t2_num(100), t2_num(0), vec![5]].concat());
        c.extend([t2_num(0), t2_num(100), vec![5]].concat());
        c.push(14);
        c
    }

    #[test]
    fn a_cff_glyph_by_name_has_its_path_and_default_units() {
        let font = Cff::parse(cff(
            &[vec![14], square_charstring(), vec![14]],
            &["A", "Mystery"],
            &[],
            &[],
        ))
        .unwrap();
        assert_eq!(font.gid_for_name("A"), Some(1));
        assert_eq!(font.gid_for_name("Mystery"), Some(2));
        assert_eq!(font.gid_for_name("B"), None);
        let outline = font.outline(1).unwrap().unwrap();
        assert_eq!(outline.units_per_em, 1000.0);
        assert_eq!(
            outline.segments,
            vec![
                PathSegment::Move((10.0, 20.0)),
                PathSegment::Line((110.0, 20.0)),
                PathSegment::Line((110.0, 120.0)),
                PathSegment::Close,
            ]
        );
        assert_eq!(font.outline(9).unwrap(), None);
    }

    #[test]
    fn subroutines_and_hint_masks_are_run_or_skipped() {
        // hstem (0 10), hintmask with one mask byte, then callsubr with the bias of a one-entry
        // subroutine table (-107 is subr 0), which does `rmoveto 10 20`. Then `rlineto 100 0`.
        let local = vec![[t2_num(10), t2_num(20), vec![21]].concat()];
        let mut c = [t2_num(0), t2_num(10), vec![1]].concat();
        c.extend([vec![19, 0xff], t2_num(-107), vec![10]].concat());
        c.extend([t2_num(100), t2_num(0), vec![5], vec![14]].concat());
        let font = Cff::parse(cff(&[vec![14], c], &["A"], &local, &[])).unwrap();
        let outline = font.outline(1).unwrap().unwrap();
        assert_eq!(
            outline.segments,
            vec![
                PathSegment::Move((10.0, 20.0)),
                PathSegment::Line((110.0, 20.0)),
                PathSegment::Close,
            ]
        );
    }

    #[test]
    fn a_seac_accent_is_drawn_at_its_offset() {
        // The seac glyph draws the square (code 65, "A") as the base and again as the accent,
        // moved by (100, 0). Glyph 2 is named "B" and is the seac glyph.
        let seac = [t2_num(100), t2_num(0), t2_num(65), t2_num(65), vec![14]].concat();
        let font = Cff::parse(cff(
            &[vec![14], square_charstring(), seac],
            &["A", "B"],
            &[],
            &[],
        ))
        .unwrap();
        let outline = font.outline(2).unwrap().unwrap();
        let moves: Vec<_> = outline
            .segments
            .iter()
            .filter_map(|s| match s {
                PathSegment::Move(p) => Some(*p),
                _ => None,
            })
            .collect();
        assert_eq!(moves, vec![(10.0, 20.0), (110.0, 20.0)]);
    }

    #[test]
    fn a_recursive_subroutine_fails_at_the_depth_limit() {
        // Local subr 0 (bias -107) calls itself.
        let local = vec![[t2_num(-107), vec![10]].concat()];
        let c = [t2_num(-107), vec![10], vec![14]].concat();
        let font = Cff::parse(cff(&[vec![14], c], &["A"], &local, &[])).unwrap();
        assert!(matches!(font.outline(1), Err(PdfError::Limit(_))));
    }

    #[test]
    fn truncated_and_mutated_fonts_never_panic() {
        let seed = cff(
            &[vec![14], square_charstring(), vec![14]],
            &["A", "Mystery"],
            &[],
            &[],
        );
        fuzz(&seed, 3000, |bytes| {
            if let Ok(font) = Cff::parse(bytes.to_vec()) {
                for gid in 0..4 {
                    let _ = font.outline(gid);
                }
            }
        });
        for len in 0..seed.len() {
            if let Ok(font) = Cff::parse(seed[..len].to_vec()) {
                let _ = font.outline(1);
            }
        }
    }

    #[test]
    fn a_cid_keyed_font_maps_cids_through_its_charset() {
        let font = Cff::parse(cid_cff(&[vec![14], square_charstring()], &[0, 500])).unwrap();
        assert_eq!(font.gid_for_cid(500), Some(1));
        assert_eq!(font.gid_for_cid(1), None, "no glyph has CID 1");
        assert_eq!(font.outline(1).unwrap().unwrap().segments.len(), 4);
        assert_eq!(
            font.gid_for_name("A"),
            None,
            "CID-keyed fonts have no glyph names"
        );
    }
}
