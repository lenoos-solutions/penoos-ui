//! Glyph outlines from embedded font programs: TrueType, OpenType with a `CFF ` table, CFF
//! (Type 1C and CID-keyed), and Type 1.
//!
//! Every parser takes a byte slice, checks each read, and fails with [`PdfError::Invalid`] on
//! malformed data or [`PdfError::Limit`] past the limits below. Outlines are in font units; divide
//! by [`Outline::units_per_em`] for em units. Quadratic TrueType curves are elevated to cubic
//! segments. Hints are skipped, and a flex is drawn as its two curves.

mod cff;
mod cff_names;
#[cfg(test)]
pub(crate) mod fixtures;
mod truetype;
mod type1;
mod type1_charstring;
mod type2;

use crate::display::Point;
use crate::{PathSegment, PdfError};

/// Most glyphs in one font program, and most entries in one INDEX.
pub(crate) const MAX_GLYPHS: usize = 65_536;
/// Most charstring operators run for one glyph, counting every subroutine.
pub(crate) const MAX_CHARSTRING_OPS: usize = 100_000;
/// Deepest nesting of subroutine calls, and of TrueType composite glyphs.
pub(crate) const MAX_SUBR_DEPTH: usize = 10;
/// Most path segments in one glyph.
const MAX_SEGMENTS: usize = 1 << 20;

/// The outline of one glyph, in font units.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    /// The path, in painting order. Each subpath starts with a `Move`.
    pub segments: Vec<PathSegment>,
    /// Font units per em: 1000 for CFF and Type 1 unless the FontMatrix says otherwise.
    pub units_per_em: f64,
}

/// A parsed font program of any supported format.
#[derive(Debug)]
pub(crate) enum Program {
    TrueType(truetype::TrueType),
    Cff(cff::Cff),
    Type1(type1::Type1),
}

impl Program {
    /// Parses a font program, detecting its format from the first bytes.
    pub(crate) fn load(data: &[u8]) -> Result<Program, PdfError> {
        match data {
            [0, 1, 0, 0, ..] | [b't', b'r', b'u', b'e', ..] | [b't', b't', b'c', b'f', ..] => {
                Ok(Program::TrueType(truetype::TrueType::parse(data.to_vec())?))
            }
            [b'O', b'T', b'T', b'O', ..] => {
                let (at, len) = truetype::find_table(data, b"CFF ")?
                    .ok_or_else(|| invalid("OpenType font has no CFF table"))?;
                let cff = bytes(data, at, len)?.to_vec();
                Ok(Program::Cff(cff::Cff::parse(cff)?))
            }
            [0x80, 0x01, ..] | [b'%', b'!', ..] => Ok(Program::Type1(type1::Type1::parse(data)?)),
            [1, 0, header, ..] if *header >= 4 => Ok(Program::Cff(cff::Cff::parse(data.to_vec())?)),
            _ => Err(invalid("unknown font program format")),
        }
    }

    /// The outline of glyph `gid`. `Ok(None)` when the program has no such glyph.
    pub(crate) fn outline(&self, gid: u32) -> Result<Option<Outline>, PdfError> {
        match self {
            Program::TrueType(font) => font.outline(gid),
            Program::Cff(font) => font.outline(gid),
            Program::Type1(font) => font.outline(gid),
        }
    }

    /// The glyph named `name` in a CFF or Type 1 program.
    pub(crate) fn gid_for_name(&self, name: &str) -> Option<u32> {
        match self {
            Program::TrueType(_) => None,
            Program::Cff(font) => font.gid_for_name(name),
            Program::Type1(font) => font.gid_for_name(name),
        }
    }

    /// The glyph of CID `cid` in a CFF program: the charset of a CID-keyed font, else the CID
    /// itself as a glyph index.
    pub(crate) fn gid_for_cid(&self, cid: u32) -> Option<u32> {
        match self {
            Program::Cff(font) => font.gid_for_cid(cid),
            _ => None,
        }
    }

    /// Whether a TrueType program has a `cmap` subtable for `platform` and `encoding`.
    pub(crate) fn has_cmap(&self, platform: u16, encoding: u16) -> bool {
        match self {
            Program::TrueType(font) => font.has_cmap(platform, encoding),
            _ => false,
        }
    }

    /// The glyph for `code` in the `cmap` subtable of `platform` and `encoding`.
    pub(crate) fn cmap(&self, platform: u16, encoding: u16, code: u32) -> Option<u32> {
        match self {
            Program::TrueType(font) => font.cmap(platform, encoding, code),
            _ => None,
        }
    }

    /// The built-in encoding of a Type 1 program, by code. `None` for StandardEncoding.
    pub(crate) fn builtin_encoding(&self) -> Option<&[Option<String>]> {
        match self {
            Program::Type1(font) => font.builtin_encoding(),
            _ => None,
        }
    }
}

/// A seac composite: the base and accent glyphs, the accent's offset, and their codes in the
/// standard encoding.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seac {
    pub(crate) dx: f64,
    pub(crate) dy: f64,
    pub(crate) base: u8,
    pub(crate) accent: u8,
}

/// One glyph as a charstring interpreter left it: its own path, and a seac to resolve.
#[derive(Debug)]
pub(crate) struct CharGlyph {
    pub(crate) segments: Vec<PathSegment>,
    pub(crate) seac: Option<Seac>,
}

/// Resolves a seac composite: the path, then the base and the translated accent. `standard`
/// returns the path of a glyph by its standard-encoding code.
pub(crate) fn resolve_seac(
    glyph: CharGlyph,
    standard: &dyn Fn(u8) -> Option<Vec<PathSegment>>,
) -> Result<Vec<PathSegment>, PdfError> {
    let CharGlyph { mut segments, seac } = glyph;
    if let Some(seac) = seac {
        let base = standard(seac.base).unwrap_or_default();
        let mut accent = standard(seac.accent).unwrap_or_default();
        map_points(&mut accent, |(x, y)| (x + seac.dx, y + seac.dy));
        segments.extend(base);
        segments.extend(accent);
        if segments.len() > MAX_SEGMENTS {
            return Err(PdfError::Limit(format!(
                "glyph has more than {MAX_SEGMENTS} path segments"
            )));
        }
    }
    Ok(segments)
}

/// Applies `f` to every point of `segments`.
pub(crate) fn map_points(segments: &mut [PathSegment], f: impl Fn(Point) -> Point) {
    for segment in segments {
        match segment {
            PathSegment::Move(p) | PathSegment::Line(p) => *p = f(*p),
            PathSegment::Cubic { c1, c2, end } => {
                *c1 = f(*c1);
                *c2 = f(*c2);
                *end = f(*end);
            }
            PathSegment::Close => {}
        }
    }
}

/// A path under construction, capped at `MAX_SEGMENTS`.
#[derive(Debug, Default)]
pub(crate) struct Path {
    segments: Vec<PathSegment>,
}

impl Path {
    pub(crate) fn push(&mut self, segment: PathSegment) -> Result<(), PdfError> {
        if self.segments.len() >= MAX_SEGMENTS {
            return Err(PdfError::Limit(format!(
                "glyph has more than {MAX_SEGMENTS} path segments"
            )));
        }
        self.segments.push(segment);
        Ok(())
    }

    pub(crate) fn segments(&self) -> &[PathSegment] {
        &self.segments
    }

    pub(crate) fn into_segments(self) -> Vec<PathSegment> {
        self.segments
    }
}

/// The units per em of a font whose FontMatrix is `matrix`: `1 / matrix[0]`, or 1000 when the
/// matrix is missing or unusable.
pub(crate) fn units_per_em_from_matrix(matrix: Option<&[f64]>) -> f64 {
    let a = matrix
        .and_then(|m| m.first().copied())
        .unwrap_or(0.001)
        .abs();
    if !(a.is_finite() && a > 0.0) {
        return 1000.0;
    }
    let units = 1.0 / a;
    if (units - units.round()).abs() < 1e-9 {
        units.round()
    } else {
        units
    }
}

pub(crate) fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(format!("font program: {message}"))
}

/// `len` bytes at `at`, or an error when they are not all in `data`.
pub(crate) fn bytes(data: &[u8], at: usize, len: usize) -> Result<&[u8], PdfError> {
    at.checked_add(len)
        .and_then(|end| data.get(at..end))
        .ok_or_else(|| invalid("truncated data"))
}

pub(crate) fn u8_at(data: &[u8], at: usize) -> Result<u8, PdfError> {
    Ok(bytes(data, at, 1)?[0])
}

pub(crate) fn u16_at(data: &[u8], at: usize) -> Result<u16, PdfError> {
    let b = bytes(data, at, 2)?;
    Ok(u16::from_be_bytes([b[0], b[1]]))
}

pub(crate) fn i16_at(data: &[u8], at: usize) -> Result<i16, PdfError> {
    Ok(u16_at(data, at)? as i16)
}

pub(crate) fn u32_at(data: &[u8], at: usize) -> Result<u32, PdfError> {
    let b = bytes(data, at, 4)?;
    Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

pub(crate) fn i32_at(data: &[u8], at: usize) -> Result<i32, PdfError> {
    Ok(u32_at(data, at)? as i32)
}

/// A big-endian offset of `size` bytes (1 to 4).
pub(crate) fn offset_at(data: &[u8], at: usize, size: usize) -> Result<usize, PdfError> {
    let b = bytes(data, at, size)?;
    Ok(b.iter().fold(0usize, |acc, &x| (acc << 8) | usize::from(x)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_per_em_follows_the_font_matrix() {
        assert_eq!(units_per_em_from_matrix(None), 1000.0);
        assert_eq!(
            units_per_em_from_matrix(Some(&[0.001, 0.0, 0.0, 0.001])),
            1000.0
        );
        assert_eq!(units_per_em_from_matrix(Some(&[0.0005, 0.0])), 2000.0);
        assert_eq!(units_per_em_from_matrix(Some(&[0.0, 0.0])), 1000.0);
    }

    #[test]
    fn unknown_formats_are_rejected_without_panicking() {
        assert!(Program::load(&[]).is_err());
        assert!(Program::load(b"\x00\x01").is_err());
        assert!(Program::load(&[0xff; 64]).is_err());
    }

    #[test]
    fn load_detects_each_program_format() {
        use crate::outline::fixtures::{cff, sfnt, t1_num, truetype, type1, TtGlyph};
        let square = [
            t1_num(0),
            t1_num(500),
            vec![13],
            t1_num(0),
            t1_num(0),
            vec![21],
            vec![14],
        ]
        .concat();
        let tt = truetype(&[TtGlyph::triangle()], &[(0x41, 1)]);
        let cff_bytes = cff(&[vec![14], vec![14]], &["A"], &[], &[]);
        let mut otf = sfnt(&[(b"CFF ", cff_bytes.clone())]);
        otf[..4].copy_from_slice(b"OTTO");
        let pfa = type1(
            &[("A", square.clone())],
            &[],
            true,
            false,
            "[0.001 0 0 0.001 0 0]",
        );
        let pfb = type1(&[("A", square)], &[], false, true, "[0.001 0 0 0.001 0 0]");

        assert!(matches!(Program::load(&tt), Ok(Program::TrueType(_))));
        assert!(matches!(Program::load(&cff_bytes), Ok(Program::Cff(_))));
        assert!(matches!(Program::load(&otf), Ok(Program::Cff(_))));
        assert!(matches!(Program::load(&pfa), Ok(Program::Type1(_))));
        assert!(matches!(Program::load(&pfb), Ok(Program::Type1(_))));
        let program = Program::load(&otf).unwrap();
        assert!(
            program.outline(1).unwrap().is_some(),
            "the CFF table of an OpenType font draws"
        );
        assert_eq!(program.gid_for_name("A"), Some(1));
    }
}
