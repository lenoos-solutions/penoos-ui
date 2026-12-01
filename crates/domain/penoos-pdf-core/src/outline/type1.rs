//! Type 1 fonts in PFA or PFB form. Reads the cleartext FontMatrix and built-in encoding, decrypts
//! the eexec section (binary or hex), and collects the `Subrs` and `CharStrings` entries with
//! their `lenIV` charstring decryption. Glyph shapes come from the Type 1 interpreter.

use std::collections::HashMap;

use super::type1_charstring;
use super::{
    bytes, invalid, resolve_seac, u8_at, units_per_em_from_matrix, CharGlyph, Outline, MAX_GLYPHS,
};
use crate::{PathSegment, PdfError};

const EEXEC_KEY: u16 = 55_665;
const CHARSTRING_KEY: u16 = 4_330;
const DEFAULT_LEN_IV: i64 = 4;

#[derive(Debug)]
pub(crate) struct Type1 {
    /// Decrypted charstrings, by glyph index.
    charstrings: Vec<Vec<u8>>,
    names: HashMap<String, u32>,
    /// Decrypted subroutines, by index.
    subrs: Vec<Vec<u8>>,
    units_per_em: f64,
    /// The built-in encoding by code, or `None` when it is StandardEncoding or absent.
    encoding: Option<Vec<Option<String>>>,
}

impl Type1 {
    pub(crate) fn parse(data: &[u8]) -> Result<Type1, PdfError> {
        let buffer = flatten_pfb(data)?;
        let eexec = find(&buffer, b"eexec").ok_or_else(|| invalid("no eexec section"))?;
        let clear = &buffer[..eexec];
        let mut start = eexec + 5;
        while matches!(buffer.get(start), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            start += 1;
        }
        let rest = &buffer[start..];
        let cipher = if rest.len() >= 4 && rest[..4].iter().all(u8::is_ascii_hexdigit) {
            hex_decode(rest)
        } else {
            rest.to_vec()
        };
        let private = decrypt(&cipher, EEXEC_KEY, 4);

        let units_per_em = units_per_em_from_matrix(font_matrix(clear).as_deref());
        let encoding = builtin_encoding(clear);
        let len_iv = match find(&private, b"/lenIV") {
            Some(at) => Scanner::new(&private, at + 6)
                .int()
                .unwrap_or(DEFAULT_LEN_IV),
            None => DEFAULT_LEN_IV,
        };
        let subrs = match find(&private, b"/Subrs") {
            Some(at) => read_subrs(&private, at + 6, len_iv)?,
            None => Vec::new(),
        };
        let (charstrings, names) = match find(&private, b"/CharStrings") {
            Some(at) => read_charstrings(&private, at + 12, len_iv)?,
            None => return Err(invalid("no CharStrings in the private section")),
        };
        Ok(Type1 {
            charstrings,
            names,
            subrs,
            units_per_em,
            encoding,
        })
    }

    pub(crate) fn outline(&self, gid: u32) -> Result<Option<Outline>, PdfError> {
        let Some(code) = self.charstrings.get(gid as usize) else {
            return Ok(None);
        };
        let glyph = type1_charstring::run(code, &self.subrs)?;
        let segments = resolve_seac(glyph, &|code| self.standard_glyph(code))?;
        Ok(Some(Outline {
            segments,
            units_per_em: self.units_per_em,
        }))
    }

    fn charstring_glyph(&self, gid: u32) -> Option<CharGlyph> {
        let code = self.charstrings.get(gid as usize)?;
        type1_charstring::run(code, &self.subrs).ok()
    }

    fn standard_glyph(&self, code: u8) -> Option<Vec<PathSegment>> {
        let name = crate::font::names::STANDARD[usize::from(code)];
        let gid = *self.names.get(name)?;
        self.charstring_glyph(gid).map(|glyph| glyph.segments)
    }

    pub(crate) fn gid_for_name(&self, name: &str) -> Option<u32> {
        self.names.get(name).copied()
    }

    pub(crate) fn builtin_encoding(&self) -> Option<&[Option<String>]> {
        self.encoding.as_deref()
    }
}

/// The bytes of a PFB file's text and binary segments, joined. A file without PFB headers is
/// returned as it is.
fn flatten_pfb(data: &[u8]) -> Result<Vec<u8>, PdfError> {
    if data.first() != Some(&0x80) {
        return Ok(data.to_vec());
    }
    let mut out = Vec::new();
    let mut at = 0;
    while at < data.len() {
        if u8_at(data, at)? != 0x80 {
            return Err(invalid("bad PFB segment header"));
        }
        let kind = u8_at(data, at + 1)?;
        if kind == 3 {
            break;
        }
        if kind != 1 && kind != 2 {
            return Err(invalid("unknown PFB segment type"));
        }
        let len_bytes = bytes(data, at + 2, 4)?;
        let len = u32::from_le_bytes([len_bytes[0], len_bytes[1], len_bytes[2], len_bytes[3]]);
        let segment = bytes(data, at + 6, len as usize)?;
        out.extend_from_slice(segment);
        at += 6 + len as usize;
    }
    Ok(out)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Hex digits as bytes, skipping white space, up to the first character that is neither.
fn hex_decode(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2);
    let mut high: Option<u8> = None;
    for &c in data {
        let digit = match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            b' ' | b'\t' | b'\r' | b'\n' => continue,
            _ => break,
        };
        match high.take() {
            Some(h) => out.push((h << 4) | digit),
            None => high = Some(digit),
        }
    }
    out
}

/// The Type 1 cipher: decrypts `data` with `key`, then drops the first `skip` bytes.
pub(crate) fn decrypt(data: &[u8], key: u16, skip: usize) -> Vec<u8> {
    let mut r = key;
    let mut out = Vec::with_capacity(data.len());
    for &c in data {
        out.push(c ^ (r >> 8) as u8);
        r = (u16::from(c))
            .wrapping_add(r)
            .wrapping_mul(52_845)
            .wrapping_add(22_719);
    }
    out.drain(..skip.min(out.len()));
    out
}

/// A charstring or subroutine after decryption: `len_iv` bytes dropped, or none when it is -1.
fn decrypt_charstring(data: &[u8], len_iv: i64) -> Vec<u8> {
    match usize::try_from(len_iv) {
        Ok(skip) => decrypt(data, CHARSTRING_KEY, skip),
        Err(_) => data.to_vec(),
    }
}

/// The Subrs array: `dup index length RD binary NP`, until the next name.
fn read_subrs(private: &[u8], at: usize, len_iv: i64) -> Result<Vec<Vec<u8>>, PdfError> {
    let mut s = Scanner::new(private, at);
    let count = s.int().ok_or_else(|| invalid("Subrs has no count"))?;
    let count = usize::try_from(count).map_err(|_| invalid("Subrs count is negative"))?;
    if count > MAX_GLYPHS {
        return Err(PdfError::Limit(format!(
            "font has {count} subroutines, over the limit of {MAX_GLYPHS}"
        )));
    }
    let mut subrs = vec![Vec::new(); count];
    loop {
        match s.token() {
            None => break,
            Some(b"dup") => {
                let index = s.int().ok_or_else(|| invalid("bad Subrs entry"))?;
                let len = s.int().ok_or_else(|| invalid("bad Subrs entry"))?;
                s.token();
                s.skip_one_space();
                let binary = s.take(len)?;
                if let Some(slot) = usize::try_from(index).ok().and_then(|i| subrs.get_mut(i)) {
                    *slot = decrypt_charstring(binary, len_iv);
                }
            }
            Some(token) if token.first() == Some(&b'/') => break,
            Some(_) => {}
        }
    }
    Ok(subrs)
}

/// Decrypted charstrings in glyph order, and the glyph index of each name.
type Charstrings = (Vec<Vec<u8>>, HashMap<String, u32>);

/// The CharStrings dictionary: `/name length RD binary ND`, until `end`.
fn read_charstrings(private: &[u8], at: usize, len_iv: i64) -> Result<Charstrings, PdfError> {
    let mut s = Scanner::new(private, at);
    let mut charstrings = Vec::new();
    let mut names = HashMap::new();
    while let Some(token) = s.token() {
        if token == b"end" {
            break;
        }
        if token.len() > 1 && token[0] == b'/' {
            let name = String::from_utf8_lossy(&token[1..]).into_owned();
            let len = s.int().ok_or_else(|| invalid("bad CharStrings entry"))?;
            s.token();
            s.skip_one_space();
            let binary = s.take(len)?;
            if charstrings.len() >= MAX_GLYPHS {
                return Err(PdfError::Limit(format!(
                    "font has more than {MAX_GLYPHS} glyphs"
                )));
            }
            let gid = charstrings.len() as u32;
            names.entry(name).or_insert(gid);
            charstrings.push(decrypt_charstring(binary, len_iv));
        }
    }
    Ok((charstrings, names))
}

/// The FontMatrix of the cleartext, if it has six numbers.
fn font_matrix(clear: &[u8]) -> Option<Vec<f64>> {
    let at = find(clear, b"/FontMatrix")?;
    let mut s = Scanner::new(clear, at + 11);
    let open = s.token()?;
    if open != b"[" && open != b"{" {
        return None;
    }
    let mut values = Vec::new();
    while let Some(v) = s.number() {
        values.push(v);
        if values.len() > 6 {
            return None;
        }
    }
    (values.len() == 6).then_some(values)
}

/// The built-in encoding named by `/Encoding`, from its `dup code /name put` entries. `None`
/// for StandardEncoding, or when there are no entries.
fn builtin_encoding(clear: &[u8]) -> Option<Vec<Option<String>>> {
    let at = find(clear, b"/Encoding")?;
    let mut s = Scanner::new(clear, at + 9);
    let first = s.token()?;
    if first == b"StandardEncoding" {
        return None;
    }
    let mut table: Vec<Option<String>> = vec![None; 256];
    let mut found = false;
    while let Some(token) = s.token() {
        if token == b"def" {
            break;
        }
        if token != b"dup" {
            continue;
        }
        let (Some(code), Some(name)) = (s.int(), s.token()) else {
            break;
        };
        if let (Ok(code), true) = (usize::try_from(code), name.first() == Some(&b'/')) {
            if let Some(slot) = table.get_mut(code) {
                *slot = Some(String::from_utf8_lossy(&name[1..]).into_owned());
                found = true;
            }
        }
    }
    found.then_some(table)
}

/// A cursor over PostScript-like text: tokens, integers and numbers, and raw bytes.
struct Scanner<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos }
    }

    fn skip_space(&mut self) {
        loop {
            match self.data.get(self.pos) {
                Some(b' ' | b'\t' | b'\r' | b'\n' | 0x0c | 0) => self.pos += 1,
                Some(b'%') => {
                    while !matches!(self.data.get(self.pos), None | Some(b'\n' | b'\r')) {
                        self.pos += 1;
                    }
                }
                _ => break,
            }
        }
    }

    /// The next token: a delimiter alone, a name with its slash, or a run of regular bytes.
    fn token(&mut self) -> Option<&'a [u8]> {
        self.skip_space();
        let start = self.pos;
        let first = *self.data.get(start)?;
        if first == b'/' {
            self.pos += 1;
        } else if is_delimiter(first) {
            self.pos += 1;
            return self.data.get(start..self.pos);
        }
        while let Some(&c) = self.data.get(self.pos) {
            if is_delimiter(c) || is_space(c) {
                break;
            }
            self.pos += 1;
        }
        self.data.get(start..self.pos)
    }

    fn int(&mut self) -> Option<i64> {
        let token = self.token()?;
        std::str::from_utf8(token).ok()?.parse().ok()
    }

    fn number(&mut self) -> Option<f64> {
        let token = self.token()?;
        std::str::from_utf8(token).ok()?.parse().ok()
    }

    /// Skips the single space that separates a length from binary data.
    fn skip_one_space(&mut self) {
        if matches!(self.data.get(self.pos), Some(&c) if is_space(c)) {
            self.pos += 1;
        }
    }

    /// The next `len` bytes, raw.
    fn take(&mut self, len: i64) -> Result<&'a [u8], PdfError> {
        let len = usize::try_from(len).map_err(|_| invalid("negative binary length"))?;
        let end = self
            .pos
            .checked_add(len)
            .filter(|&end| end <= self.data.len())
            .ok_or_else(|| invalid("binary data runs past the end"))?;
        let out = &self.data[self.pos..end];
        self.pos = end;
        Ok(out)
    }
}

fn is_delimiter(c: u8) -> bool {
    matches!(
        c,
        b'[' | b']' | b'{' | b'}' | b'(' | b')' | b'<' | b'>' | b'/' | b'%'
    )
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n' | 0x0c | 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::fixtures::{encrypt, fuzz, t1_num, type1};

    /// A square glyph `A` (hsbw 0 500, a 100 x 100 square) and a seac glyph `Aacute` that places
    /// `A` (code 65) as its base and as the accent, moved by (100, 0).
    fn square() -> Vec<u8> {
        let mut c = [t1_num(0), t1_num(500), vec![13]].concat();
        c.extend([t1_num(0), t1_num(0), vec![21]].concat());
        c.extend([t1_num(100), t1_num(0), vec![5]].concat());
        c.extend([t1_num(0), t1_num(100), vec![5]].concat());
        c.extend([t1_num(-100), t1_num(0), vec![5], vec![9], vec![14]].concat());
        c
    }

    /// Only a seac: side bearing 0, accent offset (100, 0), base and accent both code 65 (`A`).
    fn accented() -> Vec<u8> {
        [
            t1_num(0),
            t1_num(100),
            t1_num(0),
            t1_num(65),
            t1_num(65),
            vec![12, 6],
        ]
        .concat()
    }

    #[test]
    fn a_pfa_font_yields_its_glyph_outline_and_matrix() {
        let bytes = type1(
            &[("A", square()), ("Aacute", accented())],
            &[],
            true,
            false,
            "[0.001 0 0 0.001 0 0]",
        );
        let font = Type1::parse(&bytes).unwrap();
        assert_eq!(font.gid_for_name("A"), Some(0));
        assert_eq!(font.units_per_em, 1000.0);
        let outline = font.outline(0).unwrap().unwrap();
        assert_eq!(outline.segments.len(), 5);
        assert_eq!(outline.segments[0], PathSegment::Move((0.0, 0.0)));
        assert!(
            font.builtin_encoding().is_none(),
            "StandardEncoding is not a table"
        );
    }

    #[test]
    fn seac_composes_the_base_and_the_accent() {
        let bytes = type1(
            &[("A", square()), ("Aacute", accented())],
            &[],
            true,
            false,
            "[0.001 0 0 0.001 0 0]",
        );
        let font = Type1::parse(&bytes).unwrap();
        let outline = font.outline(1).unwrap().unwrap();
        // The base and the accent are each the five-segment square; the accent is moved by 100.
        assert_eq!(outline.segments.len(), 10);
        assert_eq!(outline.segments[0], PathSegment::Move((0.0, 0.0)));
        assert_eq!(outline.segments[5], PathSegment::Move((100.0, 0.0)));
    }

    #[test]
    fn the_font_matrix_sets_units_per_em() {
        let bytes = type1(
            &[("A", square())],
            &[],
            true,
            false,
            "[0.0005 0 0 0.0005 0 0]",
        );
        let font = Type1::parse(&bytes).unwrap();
        assert_eq!(font.outline(0).unwrap().unwrap().units_per_em, 2000.0);
    }

    #[test]
    fn hex_eexec_pfb_segments_and_subrs_are_read() {
        let subr = [t1_num(20), t1_num(0), vec![5], vec![11]].concat();
        let bytes = type1(
            &[("A", square())],
            &[subr],
            false,
            true,
            "[0.001 0 0 0.001 0 0]",
        );
        let font = Type1::parse(&bytes).unwrap();
        assert_eq!(font.subrs.len(), 1);
        assert_eq!(
            font.subrs[0],
            [t1_num(20), t1_num(0), vec![5], vec![11]].concat()
        );
        assert_eq!(font.outline(0).unwrap().unwrap().segments.len(), 5);
    }

    #[test]
    fn the_eexec_cipher_round_trips() {
        let plain = b"charstring bytes of any length 0123456789";
        let cipher = encrypt(plain, EEXEC_KEY, 4);
        assert_eq!(decrypt(&cipher, EEXEC_KEY, 4), plain);
        assert_eq!(
            decrypt_charstring(&encrypt(plain, CHARSTRING_KEY, 4), 4),
            plain
        );
    }

    #[test]
    fn builtin_encoding_is_read_from_dup_entries() {
        let clear = b"/Encoding 256 array\n0 1 255 {1 index exch /.notdef put} for\n\
            dup 65 /A put\ndup 66 /Bee put\nreadonly def\n";
        let table = builtin_encoding(clear).expect("entries");
        assert_eq!(table[65].as_deref(), Some("A"));
        assert_eq!(table[66].as_deref(), Some("Bee"));
        assert_eq!(table[67], None);
    }

    #[test]
    fn truncated_and_mutated_fonts_never_panic() {
        let seed = type1(
            &[("A", square()), ("Aacute", accented())],
            &[],
            true,
            true,
            "[0.001 0 0 0.001 0 0]",
        );
        fuzz(&seed, 2000, |bytes| {
            if let Ok(font) = Type1::parse(bytes) {
                for gid in 0..3 {
                    let _ = font.outline(gid);
                }
            }
        });
        for len in 0..seed.len() {
            let _ = Type1::parse(&seed[..len]);
        }
    }
}
