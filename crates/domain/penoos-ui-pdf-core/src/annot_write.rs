//! Writes the PDF object text of a new markup annotation, so an application can append it in an
//! incremental update.
//!
//! This module returns only the object body, without `N G obj` and `endobj`. It does not write the
//! incremental update: the cross-reference section, trailer and page `/Annots` change are not
//! built here, and that file writing is a Stage E item. Every number is checked to be finite and
//! every count is bounded before any byte is produced.

use std::fmt::Write as _;

use crate::PdfError;
use crate::doc_annots::ShapeKind;
use crate::graphics::Rgb;

/// Most quadrilaterals in one highlight.
const MAX_QUADS: usize = 1_024;
/// Most paths in one ink annotation.
const MAX_INK_PATHS: usize = 1_024;
/// Most points in one ink annotation, over all its paths.
const MAX_INK_POINTS: usize = 16_384;
/// Longest note text, in bytes of its UTF-8 form.
const MAX_CONTENTS_BYTES: usize = 8 * 1024;

/// An annotation to write.
#[derive(Clone, Debug, PartialEq)]
pub enum AnnotationSpec {
    /// A highlight over text. The `/Rect` is the bounding box of the quads.
    Highlight {
        /// Quads, each `x1 y1 x2 y2 x3 y3 x4 y4`.
        quads: Vec<[f64; 8]>,
        /// The colour.
        color: Rgb,
    },
    /// A square, circle or line. A line runs from the lower-left to the upper-right corner of
    /// `rect`.
    Shape {
        /// Which shape.
        kind: ShapeKind,
        /// The rectangle, in any corner order.
        rect: [f64; 4],
        /// The stroke colour.
        color: Rgb,
        /// The border width in points.
        width: f64,
    },
    /// Freehand ink.
    Ink {
        /// The paths, each a list of `(x, y)` points.
        paths: Vec<Vec<(f64, f64)>>,
        /// The stroke colour.
        color: Rgb,
        /// The stroke width in points.
        width: f64,
    },
    /// A sticky note with text, shown at the icon position `rect`.
    Note {
        /// The rectangle of the icon.
        rect: [f64; 4],
        /// The note text. Non-ASCII text is written as UTF-16BE.
        contents: String,
        /// The colour of the icon.
        color: Rgb,
    },
}

/// The object text of a new annotation: `<< /Type /Annot ... >>`, with `/F 4` (print).
///
/// Fails with `PdfError::Invalid` for a non-finite number, a negative width, an empty highlight or
/// ink, and with `PdfError::Limit` for a count or text over its bound.
pub fn create_annotation_dict(spec: &AnnotationSpec) -> Result<Vec<u8>, PdfError> {
    let mut out = String::from("<< /Type /Annot ");
    match spec {
        AnnotationSpec::Highlight { quads, color } => {
            if quads.is_empty() {
                return Err(invalid("a highlight needs at least one quad"));
            }
            if quads.len() > MAX_QUADS {
                return Err(limit(format!(
                    "{} quads, limit is {MAX_QUADS}",
                    quads.len()
                )));
            }
            let mut flat = Vec::with_capacity(quads.len() * 8);
            let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for quad in quads {
                for pair in quad.as_chunks::<2>().0 {
                    bounds[0] = bounds[0].min(pair[0]);
                    bounds[1] = bounds[1].min(pair[1]);
                    bounds[2] = bounds[2].max(pair[0]);
                    bounds[3] = bounds[3].max(pair[1]);
                }
                flat.extend_from_slice(quad);
            }
            finite_slice(&flat)?;
            let bounds = finite_all(&bounds)?;
            out.push_str("/Subtype /Highlight ");
            push_rect(&mut out, bounds)?;
            push_array(&mut out, "QuadPoints", &flat);
            push_colour(&mut out, *color)?;
        }
        AnnotationSpec::Shape {
            kind,
            rect,
            color,
            width,
        } => {
            let subtype = match kind {
                ShapeKind::Square => "Square",
                ShapeKind::Circle => "Circle",
                ShapeKind::Line => "Line",
            };
            let rect = normalised(*rect);
            write!(out, "/Subtype /{subtype} ").expect("writing to a String");
            push_rect(&mut out, rect)?;
            push_colour(&mut out, *color)?;
            push_border(&mut out, *width)?;
            if *kind == ShapeKind::Line {
                push_array(&mut out, "L", &rect);
            }
        }
        AnnotationSpec::Ink {
            paths,
            color,
            width,
        } => {
            if paths.is_empty() {
                return Err(invalid("ink needs at least one path"));
            }
            if paths.len() > MAX_INK_PATHS {
                return Err(limit(format!(
                    "{} ink paths, limit is {MAX_INK_PATHS}",
                    paths.len()
                )));
            }
            let points: usize = paths.iter().map(Vec::len).sum();
            if points == 0 {
                return Err(invalid("ink needs at least one point"));
            }
            if points > MAX_INK_POINTS {
                return Err(limit(format!(
                    "{points} ink points, limit is {MAX_INK_POINTS}"
                )));
            }
            let mut flat_paths = Vec::with_capacity(paths.len());
            let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for path in paths {
                let mut flat = Vec::with_capacity(path.len() * 2);
                for &(x, y) in path {
                    bounds[0] = bounds[0].min(x);
                    bounds[1] = bounds[1].min(y);
                    bounds[2] = bounds[2].max(x);
                    bounds[3] = bounds[3].max(y);
                    flat.push(x);
                    flat.push(y);
                }
                finite_slice(&flat)?;
                flat_paths.push(flat);
            }
            let bounds = finite_all(&bounds)?;
            out.push_str("/Subtype /Ink ");
            push_rect(&mut out, pad(bounds, *width))?;
            out.push_str("/InkList [");
            for path in &flat_paths {
                out.push('[');
                push_numbers(&mut out, path);
                out.push_str("] ");
            }
            out.push_str("] ");
            push_colour(&mut out, *color)?;
            push_border(&mut out, *width)?;
        }
        AnnotationSpec::Note {
            rect,
            contents,
            color,
        } => {
            if contents.len() > MAX_CONTENTS_BYTES {
                return Err(limit(format!(
                    "note of {} bytes, limit is {MAX_CONTENTS_BYTES}",
                    contents.len()
                )));
            }
            out.push_str("/Subtype /Text ");
            push_rect(&mut out, normalised(*rect))?;
            out.push_str("/Name /Note /Open false ");
            write!(out, "/Contents {} ", text_string(contents)).expect("writing to a String");
            push_colour(&mut out, *color)?;
        }
    }
    out.push_str("/F 4 >>");
    Ok(out.into_bytes())
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

fn limit(message: String) -> PdfError {
    PdfError::Limit(message)
}

/// Corner order fixed so the lower-left corner comes first.
fn normalised(rect: [f64; 4]) -> [f64; 4] {
    [
        rect[0].min(rect[2]),
        rect[1].min(rect[3]),
        rect[0].max(rect[2]),
        rect[1].max(rect[3]),
    ]
}

/// Grows a rectangle by half the border width on each side, so the stroke stays inside the box.
fn pad(rect: [f64; 4], width: f64) -> [f64; 4] {
    let half = width / 2.0;
    [
        rect[0] - half,
        rect[1] - half,
        rect[2] + half,
        rect[3] + half,
    ]
}

fn finite_all<const N: usize>(values: &[f64; N]) -> Result<[f64; N], PdfError> {
    finite_slice(values)?;
    Ok(*values)
}

fn finite_slice(values: &[f64]) -> Result<(), PdfError> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid("a coordinate is not a finite number"))
    }
}

fn push_rect(out: &mut String, rect: [f64; 4]) -> Result<(), PdfError> {
    let rect = finite_all(&rect)?;
    out.push_str("/Rect [");
    push_numbers(out, &rect);
    out.push_str("] ");
    Ok(())
}

fn push_array(out: &mut String, key: &str, values: &[f64]) {
    write!(out, "/{key} [").expect("writing to a String");
    push_numbers(out, values);
    out.push_str("] ");
}

fn push_numbers(out: &mut String, values: &[f64]) {
    let mut first = true;
    for value in values {
        if !first {
            out.push(' ');
        }
        first = false;
        write!(out, "{value}").expect("writing to a String");
    }
}

fn push_colour(out: &mut String, color: Rgb) -> Result<(), PdfError> {
    let rgb = finite_all(&[color.r, color.g, color.b])?;
    let clamped = rgb.map(|c| c.clamp(0.0, 1.0));
    push_array(out, "C", &clamped);
    Ok(())
}

fn push_border(out: &mut String, width: f64) -> Result<(), PdfError> {
    if !(width.is_finite() && width >= 0.0) {
        return Err(invalid(
            "a border width must be a finite, non-negative number",
        ));
    }
    write!(out, "/BS << /W {width} >> ").expect("writing to a String");
    Ok(())
}

/// A PDF text string: a literal string for ASCII, or UTF-16BE with a byte order mark as hex.
fn text_string(text: &str) -> String {
    if text.is_ascii() {
        let mut out = String::from("(");
        for c in text.chars() {
            match c {
                '\\' | '(' | ')' => {
                    out.push('\\');
                    out.push(c);
                }
                '\r' => out.push_str("\\r"),
                '\n' => out.push_str("\\n"),
                _ => out.push(c),
            }
        }
        out.push(')');
        return out;
    }
    let mut out = String::from("<FEFF");
    for unit in text.encode_utf16() {
        write!(out, "{unit:04X}").expect("writing to a String");
    }
    out.push('>');
    out
}
