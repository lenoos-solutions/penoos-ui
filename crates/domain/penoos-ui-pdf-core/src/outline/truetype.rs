//! TrueType outlines: `head`, `maxp`, `loca` and `glyf` give glyph shapes, and `cmap` maps
//! character codes to glyphs. Quadratic curves are elevated to cubic segments, and composite
//! glyphs are expanded with their component transforms.

use super::{
    MAX_GLYPHS, MAX_SUBR_DEPTH, Outline, Path, bytes, i16_at, invalid, map_points, u8_at, u16_at,
    u32_at,
};
use crate::{PathSegment, PdfError};

/// Subtables kept from one `cmap` table.
const MAX_SUBTABLES: usize = 64;

/// A point of a simple glyph: its position and whether it is on the curve.
type GlyphPoint = ((f64, f64), bool);

#[derive(Debug)]
pub(crate) struct TrueType {
    data: Vec<u8>,
    units_per_em: f64,
    /// The start of each glyph in `glyf`, with one more entry for the end of the last glyph.
    offsets: Vec<usize>,
    /// The start of `glyf` in `data`.
    glyf: usize,
    cmaps: Vec<Subtable>,
}

/// A `cmap` subtable: its platform and encoding IDs, and its bytes in `data`.
#[derive(Debug)]
struct Subtable {
    platform: u16,
    encoding: u16,
    start: usize,
    end: usize,
}

/// The `(offset, length)` in `data` of the table with `tag`, if the directory lists it.
pub(crate) fn find_table(data: &[u8], tag: &[u8; 4]) -> Result<Option<(usize, usize)>, PdfError> {
    let base = if data.starts_with(b"ttcf") {
        u32_at(data, 12)? as usize
    } else {
        0
    };
    let count = usize::from(u16_at(data, base + 4)?);
    for i in 0..count {
        let at = base + 12 + 16 * i;
        if bytes(data, at, 4)? == tag {
            let offset = u32_at(data, at + 8)? as usize;
            let len = u32_at(data, at + 12)? as usize;
            if offset.saturating_add(len) > data.len() {
                return Err(invalid("table lies outside the font file"));
            }
            return Ok(Some((offset, len)));
        }
    }
    Ok(None)
}

impl TrueType {
    pub(crate) fn parse(data: Vec<u8>) -> Result<TrueType, PdfError> {
        let head = find_table(&data, b"head")?
            .ok_or_else(|| invalid("no head table"))?
            .0;
        let units_per_em = f64::from(u16_at(&data, head + 18)?);
        if units_per_em == 0.0 {
            return Err(invalid("unitsPerEm is zero"));
        }
        let long_loca = i16_at(&data, head + 50)? != 0;

        let maxp = find_table(&data, b"maxp")?
            .ok_or_else(|| invalid("no maxp table"))?
            .0;
        let count = usize::from(u16_at(&data, maxp + 4)?);
        if count > MAX_GLYPHS {
            return Err(PdfError::Limit(format!(
                "font has {count} glyphs, over the limit of {MAX_GLYPHS}"
            )));
        }

        let (loca, loca_len) =
            find_table(&data, b"loca")?.ok_or_else(|| invalid("no loca table"))?;
        let width = if long_loca { 4 } else { 2 };
        if loca_len < (count + 1) * width {
            return Err(invalid("loca table is too short"));
        }
        let mut offsets = Vec::with_capacity(count + 1);
        for i in 0..=count {
            let at = loca + i * width;
            let offset = if long_loca {
                u32_at(&data, at)? as usize
            } else {
                2 * usize::from(u16_at(&data, at)?)
            };
            offsets.push(offset);
        }

        let (glyf, glyf_len) =
            find_table(&data, b"glyf")?.ok_or_else(|| invalid("no glyf table"))?;
        if offsets.windows(2).any(|w| w[1] < w[0]) || offsets.last().is_some_and(|&o| o > glyf_len)
        {
            return Err(invalid("loca offsets are out of order or past glyf"));
        }

        let cmaps = match find_table(&data, b"cmap")? {
            Some((cmap, cmap_len)) => read_subtables(&data, cmap, cmap_len)?,
            None => Vec::new(),
        };
        Ok(TrueType {
            data,
            units_per_em,
            offsets,
            glyf,
            cmaps,
        })
    }

    fn glyph_count(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    pub(crate) fn outline(&self, gid: u32) -> Result<Option<Outline>, PdfError> {
        let gid = gid as usize;
        if gid >= self.glyph_count() {
            return Ok(None);
        }
        let path = self.glyph(gid, 0)?;
        Ok(Some(Outline {
            segments: path.into_segments(),
            units_per_em: self.units_per_em,
        }))
    }

    /// The path of glyph `gid`, expanding composite components up to `MAX_SUBR_DEPTH` levels.
    fn glyph(&self, gid: usize, depth: usize) -> Result<Path, PdfError> {
        if depth > MAX_SUBR_DEPTH {
            return Err(PdfError::Limit(
                "composite glyphs nest too deeply".to_string(),
            ));
        }
        if gid >= self.glyph_count() {
            return Err(invalid("composite glyph refers to a missing glyph"));
        }
        let start = self.glyf + self.offsets[gid];
        let len = self.offsets[gid + 1] - self.offsets[gid];
        if len == 0 {
            return Ok(Path::default());
        }
        let data = bytes(&self.data, start, len)?;
        let contours = i16_at(data, 0)?;
        if contours >= 0 {
            simple_glyph(data, usize::try_from(contours).unwrap_or(0))
        } else {
            self.composite_glyph(data, depth)
        }
    }

    fn composite_glyph(&self, data: &[u8], depth: usize) -> Result<Path, PdfError> {
        const ARG_WORDS: u16 = 0x0001;
        const ARGS_ARE_XY: u16 = 0x0002;
        const WE_HAVE_A_SCALE: u16 = 0x0008;
        const MORE_COMPONENTS: u16 = 0x0020;
        const X_AND_Y_SCALE: u16 = 0x0040;
        const TWO_BY_TWO: u16 = 0x0080;

        let mut out = Path::default();
        let mut at = 10;
        loop {
            let flags = u16_at(data, at)?;
            let index = usize::from(u16_at(data, at + 2)?);
            at += 4;
            let (dx, dy) = if flags & ARG_WORDS != 0 {
                let args = (
                    f64::from(i16_at(data, at)?),
                    f64::from(i16_at(data, at + 2)?),
                );
                at += 4;
                args
            } else {
                let args = (
                    f64::from(u8_at(data, at)? as i8),
                    f64::from(u8_at(data, at + 1)? as i8),
                );
                at += 2;
                args
            };
            let (dx, dy) = if flags & ARGS_ARE_XY != 0 {
                (dx, dy)
            } else {
                (0.0, 0.0)
            };
            let f2dot14 = |v: i16| f64::from(v) / 16384.0;
            let (a, b, c, d) = if flags & WE_HAVE_A_SCALE != 0 {
                let s = f2dot14(i16_at(data, at)?);
                at += 2;
                (s, 0.0, 0.0, s)
            } else if flags & X_AND_Y_SCALE != 0 {
                let sx = f2dot14(i16_at(data, at)?);
                let sy = f2dot14(i16_at(data, at + 2)?);
                at += 4;
                (sx, 0.0, 0.0, sy)
            } else if flags & TWO_BY_TWO != 0 {
                let m = [
                    f2dot14(i16_at(data, at)?),
                    f2dot14(i16_at(data, at + 2)?),
                    f2dot14(i16_at(data, at + 4)?),
                    f2dot14(i16_at(data, at + 6)?),
                ];
                at += 8;
                (m[0], m[1], m[2], m[3])
            } else {
                (1.0, 0.0, 0.0, 1.0)
            };

            let child = self.glyph(index, depth + 1)?;
            let mut moved = child.segments().to_vec();
            // TrueType: x' = a*x + c*y + dx and y' = b*x + d*y + dy.
            map_points(&mut moved, |(x, y)| {
                (a * x + c * y + dx, b * x + d * y + dy)
            });
            for segment in moved {
                out.push(segment)?;
            }
            if flags & MORE_COMPONENTS == 0 {
                break;
            }
        }
        Ok(out)
    }

    pub(crate) fn has_cmap(&self, platform: u16, encoding: u16) -> bool {
        self.cmaps
            .iter()
            .any(|s| s.platform == platform && s.encoding == encoding)
    }

    /// The glyph for `code` in the `(platform, encoding)` subtable, if it is mapped.
    pub(crate) fn cmap(&self, platform: u16, encoding: u16, code: u32) -> Option<u32> {
        let sub = self
            .cmaps
            .iter()
            .find(|s| s.platform == platform && s.encoding == encoding)?;
        let table = self.data.get(sub.start..sub.end)?;
        lookup(table, code)
    }
}

/// The subtables of a `cmap` table whose format this module reads.
fn read_subtables(data: &[u8], cmap: usize, cmap_len: usize) -> Result<Vec<Subtable>, PdfError> {
    let count = usize::from(u16_at(data, cmap + 2)?).min(MAX_SUBTABLES);
    let mut out = Vec::new();
    for i in 0..count {
        let record = cmap + 4 + 8 * i;
        let platform = u16_at(data, record)?;
        let encoding = u16_at(data, record + 2)?;
        let offset = u32_at(data, record + 4)? as usize;
        if offset >= cmap_len {
            continue;
        }
        let start = cmap + offset;
        let end = cmap + cmap_len;
        let format = u16_at(data, start)?;
        let min_len = match format {
            0 => 262,
            4 => 16,
            6 => 10,
            12 => 16,
            _ => continue,
        };
        if end - start < min_len {
            continue;
        }
        out.push(Subtable {
            platform,
            encoding,
            start,
            end,
        });
    }
    Ok(out)
}

/// The glyph for `code` in one `cmap` subtable. Glyph 0 and malformed tables give `None`.
fn lookup(table: &[u8], code: u32) -> Option<u32> {
    find_glyph(table, code).filter(|&gid| gid != 0)
}

fn find_glyph(table: &[u8], code: u32) -> Option<u32> {
    match u16_at(table, 0).ok()? {
        0 => {
            if code < 256 {
                table.get(6 + code as usize).map(|&g| u32::from(g))
            } else {
                None
            }
        }
        4 => lookup_format4(table, code),
        6 => {
            let first = u32::from(u16_at(table, 6).ok()?);
            let count = u32::from(u16_at(table, 8).ok()?);
            if code < first || code - first >= count {
                return None;
            }
            let at = 10 + 2 * (code - first) as usize;
            u16_at(table, at).ok().map(u32::from)
        }
        12 => {
            let groups = u32_at(table, 12).ok()?;
            for i in 0..groups as usize {
                let at = 16 + 12 * i;
                let start = u32_at(table, at).ok()?;
                let end = u32_at(table, at + 4).ok()?;
                let glyph = u32_at(table, at + 8).ok()?;
                if (start..=end).contains(&code) {
                    return glyph.checked_add(code - start);
                }
            }
            None
        }
        _ => None,
    }
}

fn lookup_format4(table: &[u8], code: u32) -> Option<u32> {
    let code = u16::try_from(code).ok()?;
    let segments = usize::from(u16_at(table, 6).ok()? / 2);
    for i in 0..segments {
        let end = u16_at(table, 14 + 2 * i).ok()?;
        if code > end {
            continue;
        }
        let start = u16_at(table, 16 + 2 * segments + 2 * i).ok()?;
        if code < start {
            return None;
        }
        let delta = u16_at(table, 16 + 4 * segments + 2 * i).ok()?;
        let range_at = 16 + 6 * segments + 2 * i;
        let range = u16_at(table, range_at).ok()?;
        let glyph = if range == 0 {
            code.wrapping_add(delta)
        } else {
            let at = range_at + usize::from(range) + 2 * usize::from(code - start);
            let found = u16_at(table, at).ok()?;
            if found == 0 {
                return None;
            }
            found.wrapping_add(delta)
        };
        return Some(u32::from(glyph));
    }
    None
}

/// Reads a simple glyph of `contours` contours: its points, then one path per contour.
fn simple_glyph(data: &[u8], contours: usize) -> Result<Path, PdfError> {
    let mut at = 10;
    let mut ends = Vec::with_capacity(contours);
    for _ in 0..contours {
        ends.push(usize::from(u16_at(data, at)?));
        at += 2;
    }
    let points_len = ends.last().map_or(0, |&e| e + 1);
    let instructions = usize::from(u16_at(data, at)?);
    at += 2 + instructions;

    let mut flags = Vec::with_capacity(points_len);
    while flags.len() < points_len {
        let flag = u8_at(data, at)?;
        at += 1;
        flags.push(flag);
        if flag & 8 != 0 {
            let repeat = usize::from(u8_at(data, at)?);
            at += 1;
            let room = points_len - flags.len();
            flags.extend(std::iter::repeat_n(flag, repeat.min(room)));
        }
    }

    let mut xs = Vec::with_capacity(points_len);
    let mut x = 0.0;
    for &flag in &flags {
        x += coordinate(data, &mut at, flag, 2, 16)?;
        xs.push(x);
    }
    let mut ys = Vec::with_capacity(points_len);
    let mut y = 0.0;
    for &flag in &flags {
        y += coordinate(data, &mut at, flag, 4, 32)?;
        ys.push(y);
    }

    let points: Vec<GlyphPoint> = xs
        .iter()
        .zip(&ys)
        .zip(&flags)
        .map(|((&x, &y), &flag)| ((x, y), flag & 1 != 0))
        .collect();
    let mut path = Path::default();
    let mut first = 0;
    for &end in &ends {
        if end < first || end >= points_len {
            return Err(invalid("contour end points are out of order"));
        }
        contour(&points[first..=end], &mut path)?;
        first = end + 1;
    }
    Ok(path)
}

/// One coordinate delta: a byte when `short` is set, and the same value (zero) when `same` is set,
/// else a signed word. The sign of a byte is in `same`.
fn coordinate(data: &[u8], at: &mut usize, flag: u8, short: u8, same: u8) -> Result<f64, PdfError> {
    if flag & short != 0 {
        let v = f64::from(u8_at(data, *at)?);
        *at += 1;
        Ok(if flag & same != 0 { v } else { -v })
    } else if flag & same != 0 {
        Ok(0.0)
    } else {
        let v = f64::from(i16_at(data, *at)?);
        *at += 2;
        Ok(v)
    }
}

/// Adds one closed contour. Consecutive off-curve points imply an on-curve midpoint between them.
fn contour(points: &[GlyphPoint], path: &mut Path) -> Result<(), PdfError> {
    let Some(first_on) = points.iter().position(|p| p.1) else {
        // All off the curve: the contour starts at the midpoint of its last and first points.
        let start = midpoint(points[points.len() - 1].0, points[0].0);
        return run_contour(start, points.iter().copied(), path);
    };
    let start = points[first_on].0;
    let rest = points[first_on + 1..]
        .iter()
        .chain(&points[..first_on])
        .copied()
        .chain(std::iter::once((start, true)));
    run_contour(start, rest, path)
}

fn run_contour(
    start: (f64, f64),
    points: impl Iterator<Item = GlyphPoint>,
    path: &mut Path,
) -> Result<(), PdfError> {
    path.push(PathSegment::Move(start))?;
    let mut current = start;
    let mut control: Option<(f64, f64)> = None;
    for (p, on) in points {
        if on {
            match control.take() {
                Some(c) => quadratic(path, current, c, p)?,
                None => path.push(PathSegment::Line(p))?,
            }
            current = p;
        } else {
            if let Some(c) = control {
                let m = midpoint(c, p);
                quadratic(path, current, c, m)?;
                current = m;
            }
            control = Some(p);
        }
    }
    if let Some(c) = control {
        quadratic(path, current, c, start)?;
    }
    path.push(PathSegment::Close)
}

/// A quadratic curve from `p0` with control `p1` to `p2`, as the equivalent cubic.
fn quadratic(
    path: &mut Path,
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
) -> Result<(), PdfError> {
    let c1 = (
        p0.0 + 2.0 / 3.0 * (p1.0 - p0.0),
        p0.1 + 2.0 / 3.0 * (p1.1 - p0.1),
    );
    let c2 = (
        p2.0 + 2.0 / 3.0 * (p1.0 - p2.0),
        p2.1 + 2.0 / 3.0 * (p1.1 - p2.1),
    );
    path.push(PathSegment::Cubic { c1, c2, end: p2 })
}

fn midpoint(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::fixtures::{TtGlyph, fuzz, truetype};

    #[test]
    fn a_triangle_has_three_points_and_its_bounds() {
        let font = TrueType::parse(truetype(&[TtGlyph::triangle()], &[(0x41, 1)])).unwrap();
        let outline = font.outline(1).unwrap().expect("glyph 1");
        assert_eq!(outline.units_per_em, 1000.0);
        let points = points_of(&outline.segments);
        assert_eq!(
            points.len(),
            4,
            "move, two lines, and the closing line point"
        );
        assert_eq!(bounds(&outline.segments), (0.0, 0.0, 500.0, 700.0));
        assert_eq!(font.cmap(3, 1, 0x41), Some(1));
        assert_eq!(font.cmap(3, 1, 0x42), None);
        assert_eq!(font.outline(7).unwrap(), None, "a glyph past numGlyphs");
    }

    #[test]
    fn quadratic_curves_become_equivalent_cubics() {
        let font = TrueType::parse(truetype(&[TtGlyph::quad()], &[(0x41, 1)])).unwrap();
        let outline = font.outline(1).unwrap().unwrap();
        assert!(matches!(
            outline.segments[..],
            [
                PathSegment::Move(_),
                PathSegment::Cubic { .. },
                PathSegment::Line(_),
                PathSegment::Close,
            ]
        ));
        // A quadratic control (500, 1000) from (0, 0) becomes a first cubic control of 2/3 of it.
        let PathSegment::Cubic { c1, end, .. } = outline.segments[1] else {
            panic!("the segment after the move is a curve")
        };
        assert!((c1.0 - 1000.0 / 3.0).abs() < 1e-9 && (c1.1 - 2000.0 / 3.0).abs() < 1e-9);
        assert_eq!(end, (1000.0, 0.0));
    }

    #[test]
    fn composite_glyphs_apply_offsets_and_scales() {
        let font = TrueType::parse(truetype(
            &[TtGlyph::triangle(), TtGlyph::composite(1, 100, 200, 8192)],
            &[(0x41, 1), (0x42, 2)],
        ))
        .unwrap();
        let outline = font.outline(2).unwrap().unwrap();
        // The triangle spans (0, 0) to (500, 700); halved (2.14 scale 8192) and moved by (100, 200).
        assert_eq!(bounds(&outline.segments), (100.0, 200.0, 350.0, 550.0));
    }

    #[test]
    fn cmap_formats_zero_four_six_and_twelve_map_codes() {
        let f0 = {
            let mut t = vec![0u8; 262];
            t[..2].copy_from_slice(&0u16.to_be_bytes());
            t[6 + 0x41] = 9;
            t
        };
        assert_eq!(lookup(&f0, 0x41), Some(9));
        assert_eq!(lookup(&f0, 0x42), None);

        let f6 = be(&[6u16, 10, 0, 0x40, 2, 5, 6]);
        assert_eq!(lookup(&f6, 0x40), Some(5));
        assert_eq!(lookup(&f6, 0x41), Some(6));
        assert_eq!(lookup(&f6, 0x42), None, "past the entry count");
        assert_eq!(lookup(&f6, 0x3f), None, "before the first code");

        let mut f12 = Vec::new();
        f12.extend_from_slice(&12u16.to_be_bytes());
        f12.extend_from_slice(&[0, 0]);
        f12.extend_from_slice(&[0, 0, 0, 16]);
        f12.extend_from_slice(&[0, 0, 0, 0]);
        f12.extend_from_slice(&1u32.to_be_bytes());
        f12.extend_from_slice(&0x1F600u32.to_be_bytes());
        f12.extend_from_slice(&0x1F601u32.to_be_bytes());
        f12.extend_from_slice(&30u32.to_be_bytes());
        assert_eq!(lookup(&f12, 0x1F601), Some(31));
        assert_eq!(lookup(&f12, 0x41), None);
    }

    #[test]
    fn format_four_uses_id_range_offsets_and_deltas() {
        let table = crate::outline::fixtures::cmap4(&[
            (0x41, 0x43, 0, Some(10)),
            (0x61, 0x61, -0x50, None),
        ]);
        assert_eq!(lookup(&table, 0x41), Some(10));
        assert_eq!(lookup(&table, 0x43), Some(12));
        assert_eq!(
            lookup(&table, 0x61),
            Some(0x11),
            "delta applied to code 0x61"
        );
        assert_eq!(lookup(&table, 0x62), None);
    }

    fn be(words: &[u16]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_be_bytes()).collect()
    }

    fn points_of(segments: &[PathSegment]) -> Vec<(f64, f64)> {
        segments
            .iter()
            .filter_map(|s| match s {
                PathSegment::Move(p) | PathSegment::Line(p) => Some(*p),
                PathSegment::Cubic { end, .. } => Some(*end),
                PathSegment::Close => None,
            })
            .collect()
    }

    fn bounds(segments: &[PathSegment]) -> (f64, f64, f64, f64) {
        let pts = points_of(segments);
        let xs = pts.iter().map(|p| p.0);
        let ys = pts.iter().map(|p| p.1);
        (
            xs.clone().fold(f64::MAX, f64::min),
            ys.clone().fold(f64::MAX, f64::min),
            xs.fold(f64::MIN, f64::max),
            ys.fold(f64::MIN, f64::max),
        )
    }

    #[test]
    fn a_composite_that_contains_itself_fails_at_the_depth_limit() {
        let font = TrueType::parse(truetype(&[TtGlyph::composite(1, 0, 0, 16384)], &[])).unwrap();
        assert!(matches!(font.outline(1), Err(PdfError::Limit(_))));
    }

    #[test]
    fn truncated_and_mutated_fonts_never_panic() {
        let seed = truetype(
            &[
                TtGlyph::triangle(),
                TtGlyph::quad(),
                TtGlyph::composite(1, 5, 6, 16384),
            ],
            &[(0x41, 1), (0x42, 2)],
        );
        fuzz(&seed, 3000, |bytes| {
            if let Ok(font) = TrueType::parse(bytes.to_vec()) {
                for gid in 0..4 {
                    let _ = font.outline(gid);
                }
                let _ = font.cmap(3, 1, 0x41);
            }
        });
        for len in 0..seed.len() {
            if let Ok(font) = TrueType::parse(seed[..len].to_vec()) {
                let _ = font.outline(3);
            }
        }
    }
}
