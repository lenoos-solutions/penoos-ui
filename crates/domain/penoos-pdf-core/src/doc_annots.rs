//! Markup annotations on a page: highlights, square, circle and line shapes, ink, sticky notes and
//! pop-ups. Link annotations are read by `doc_links`, and form widgets by `doc_forms`.
//!
//! Only the geometry and the text of an annotation are read. Appearance streams and actions are not
//! run, and a colour in a space other than gray or RGB is dropped. Every count is bounded: an
//! annotation with more items than the limit is skipped, not truncated.

use crate::doc_outline::text_string;
use crate::graphics::Rgb;
use crate::object::{Dict, Object};
use crate::Document;

/// Most annotations read from one page.
const MAX_PAGE_ANNOTATIONS: usize = 10_000;
/// Most numbers in one array, such as `/QuadPoints` or one ink path.
const MAX_ARRAY_NUMBERS: usize = 65_536;
/// Most quadrilaterals in one highlight.
const MAX_QUADS: usize = 1_024;
/// Most paths in one ink annotation.
const MAX_INK_PATHS: usize = 1_024;
/// Most points in one ink annotation, over all its paths.
const MAX_INK_POINTS: usize = 16_384;
/// Longest `/Contents` string that is decoded, in bytes.
const MAX_CONTENTS_BYTES: usize = 64 * 1024;

/// The geometry of a square, circle or line annotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    /// `/Square`: a rectangle.
    Square,
    /// `/Circle`: an ellipse inside the rectangle.
    Circle,
    /// `/Line`: a line. The rectangle bounds it.
    Line,
}

/// A markup annotation read from a page. Coordinates are in default user space, with each rectangle
/// normalised so its lower-left corner comes first.
#[derive(Clone, Debug, PartialEq)]
pub enum PageAnnotation {
    /// A text highlight, from `/QuadPoints`. Each quad is four corners, `x1 y1 x2 y2 x3 y3 x4 y4`.
    Highlight {
        /// The `/Rect`.
        rect: [f64; 4],
        /// The quads of the highlight.
        quads: Vec<[f64; 8]>,
        /// The `/C` colour, when it is gray or RGB.
        color: Option<Rgb>,
    },
    /// A square, circle or line.
    Shape {
        /// Which shape.
        kind: ShapeKind,
        /// The `/Rect`.
        rect: [f64; 4],
        /// The `/C` colour, when it is gray or RGB.
        color: Option<Rgb>,
    },
    /// Freehand ink, from `/InkList`. Each path is a list of `(x, y)` points.
    Ink {
        /// The paths.
        paths: Vec<Vec<(f64, f64)>>,
        /// The `/C` colour, when it is gray or RGB.
        color: Option<Rgb>,
    },
    /// A sticky note, from a `/Text` annotation.
    Note {
        /// The `/Rect`, which is the icon position.
        rect: [f64; 4],
        /// The `/Contents` text.
        contents: String,
    },
    /// A pop-up window that is attached to a markup annotation.
    Popup {
        /// The `/Rect`.
        rect: [f64; 4],
        /// Whether the pop-up is open (`/Open true`).
        open: bool,
    },
}

impl<'a> Document<'a> {
    /// The highlight, shape, ink, note and pop-up annotations of `page` (zero-based), in the order
    /// of `/Annots`. Other subtypes are skipped, including links, which [`Document::page_links`]
    /// reads. Returns an empty list for a page that does not exist.
    pub fn page_annotations(&self, page: usize) -> Vec<PageAnnotation> {
        let Ok(info) = self.page(page) else {
            return Vec::new();
        };
        let Some(annots) = info
            .dict
            .get("Annots")
            .and_then(|a| self.resolve_value(a).ok())
        else {
            return Vec::new();
        };
        annots
            .as_array()
            .unwrap_or(&[])
            .iter()
            .take(MAX_PAGE_ANNOTATIONS)
            .filter_map(|annot| {
                let annot = self.resolve_value(annot).ok()?;
                self.markup_at(annot.as_dict()?)
            })
            .collect()
    }

    fn markup_at(&self, dict: &Dict) -> Option<PageAnnotation> {
        let subtype = dict.get("Subtype").and_then(Object::as_name)?;
        let rect = dict.get("Rect").and_then(|r| self.rect(r).ok().flatten())?;
        let color = dict.get("C").and_then(|c| self.colour(c));
        match subtype {
            b"Highlight" => {
                let quads = self.quads(dict)?;
                Some(PageAnnotation::Highlight { rect, quads, color })
            }
            b"Square" => Some(PageAnnotation::Shape {
                kind: ShapeKind::Square,
                rect,
                color,
            }),
            b"Circle" => Some(PageAnnotation::Shape {
                kind: ShapeKind::Circle,
                rect,
                color,
            }),
            b"Line" => Some(PageAnnotation::Shape {
                kind: ShapeKind::Line,
                rect,
                color,
            }),
            b"Ink" => {
                let paths = self.ink_paths(dict)?;
                Some(PageAnnotation::Ink { paths, color })
            }
            b"Text" => {
                let contents = dict
                    .get("Contents")
                    .and_then(|c| self.resolve_value(c).ok())
                    .and_then(|c| c.as_str().map(text_string_bounded))
                    .unwrap_or_default();
                Some(PageAnnotation::Note { rect, contents })
            }
            b"Popup" => {
                let open = dict
                    .get("Open")
                    .and_then(|o| self.resolve_value(o).ok())
                    .and_then(|o| o.as_bool())
                    .unwrap_or(false);
                Some(PageAnnotation::Popup { rect, open })
            }
            _ => None,
        }
    }

    /// The quads of `/QuadPoints`, at most [`MAX_QUADS`]. A trailing partial quad is dropped. A
    /// highlight with no quads is skipped.
    fn quads(&self, dict: &Dict) -> Option<Vec<[f64; 8]>> {
        let numbers = self.numbers(dict.get("QuadPoints")?)?;
        let quads: Vec<[f64; 8]> = numbers
            .as_chunks::<8>()
            .0
            .iter()
            .take(MAX_QUADS)
            .copied()
            .collect();
        (!quads.is_empty()).then_some(quads)
    }

    /// The paths of `/InkList`. Each path is flat `x y` pairs, and an odd trailing number is
    /// dropped. Paths past [`MAX_INK_PATHS`] or [`MAX_INK_POINTS`] make the annotation skipped.
    fn ink_paths(&self, dict: &Dict) -> Option<Vec<Vec<(f64, f64)>>> {
        let list = self.resolve_value(dict.get("InkList")?).ok()?;
        let list = list.as_array()?;
        if list.len() > MAX_INK_PATHS {
            return None;
        }
        let mut points = 0usize;
        let mut paths = Vec::with_capacity(list.len());
        for path in list {
            let numbers = self.numbers(path)?;
            points += numbers.len() / 2;
            if points > MAX_INK_POINTS {
                return None;
            }
            paths.push(
                numbers
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|p| (p[0], p[1]))
                    .collect(),
            );
        }
        (!paths.is_empty()).then_some(paths)
    }

    /// Reads an array of numbers, resolving the array and each item. Fails for a non-array, an
    /// array over [`MAX_ARRAY_NUMBERS`], or an item that is not a number.
    fn numbers(&self, value: &Object) -> Option<Vec<f64>> {
        let value = self.resolve_value(value).ok()?;
        let items = value.as_array()?;
        if items.len() > MAX_ARRAY_NUMBERS {
            return None;
        }
        items
            .iter()
            .map(|item| self.resolve_value(item).ok()?.as_number())
            .collect()
    }

    /// A `/C` colour with 1 component (gray) or 3 (RGB). Any other length is `None`.
    fn colour(&self, value: &Object) -> Option<Rgb> {
        let numbers = self.numbers(value)?;
        match numbers.as_slice() {
            [gray] => Some(Rgb {
                r: *gray,
                g: *gray,
                b: *gray,
            }),
            [r, g, b] => Some(Rgb {
                r: *r,
                g: *g,
                b: *b,
            }),
            _ => None,
        }
    }
}

/// Decodes a `/Contents` string after cutting it to [`MAX_CONTENTS_BYTES`].
fn text_string_bounded(bytes: &[u8]) -> String {
    text_string(&bytes[..bytes.len().min(MAX_CONTENTS_BYTES)])
}
