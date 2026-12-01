//! Text extraction from the display list: runs of text with boxes in default user space, and
//! search over them.
//!
//! Glyphs are read in content order. A new line starts when the baseline moves by more than half
//! a font size. A space is inserted where the gap between glyphs is more than a fifth of a font
//! size (a word space, or a large `TJ` adjustment). Runs are separated by `\n` in
//! [`PageText::text`]. A search query matches within a run only: the `\n` between runs does not
//! match a space. Boxes of rotated or sheared text are axis-aligned bounds of the glyph quad.

use crate::display::{display_list, DisplayItem, DisplayList, Glyph};
use crate::graphics::Matrix;
use crate::{Document, Limits, PdfError};

/// An axis-aligned rectangle in default user space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x0: f64,
    /// Bottom edge.
    pub y0: f64,
    /// Right edge.
    pub x1: f64,
    /// Top edge.
    pub y1: f64,
}

impl Rect {
    /// The smallest rectangle containing both.
    pub fn union(self, other: Rect) -> Rect {
        Rect {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    fn bounds(points: &[(f64, f64)]) -> Rect {
        let mut rect = Rect {
            x0: f64::INFINITY,
            y0: f64::INFINITY,
            x1: f64::NEG_INFINITY,
            y1: f64::NEG_INFINITY,
        };
        for &(x, y) in points {
            rect.x0 = rect.x0.min(x);
            rect.y0 = rect.y0.min(y);
            rect.x1 = rect.x1.max(x);
            rect.y1 = rect.y1.max(y);
        }
        rect
    }
}

/// A line-like run of text on one baseline.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    /// The text of the run.
    pub text: String,
    /// The box of the run's glyphs.
    pub rect: Rect,
    /// Byte offset of the run in [`PageText::text`].
    pub start: usize,
    /// Byte offset just past the run in [`PageText::text`].
    pub end: usize,
}

/// One character of the page text and the box it was drawn in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CharBox {
    offset: usize,
    ch: char,
    rect: Rect,
}

/// The extracted text of one page.
#[derive(Clone, Debug, PartialEq)]
pub struct PageText {
    /// Zero-based page index.
    pub page: usize,
    /// All runs joined by `\n`.
    pub text: String,
    /// The runs in content order.
    pub runs: Vec<TextRun>,
    chars: Vec<CharBox>,
}

/// A search hit: a match in one page's text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Match {
    /// Zero-based page index.
    pub page: usize,
    /// The union of the boxes of the matched characters.
    pub rect: Rect,
    /// Byte offset of the match in [`PageText::text`].
    pub offset: usize,
}

/// Extracts the text of page `page` (zero-based) from its display list.
pub fn page_text(doc: &Document<'_>, page: usize, limits: &Limits) -> Result<PageText, PdfError> {
    let list = display_list(doc, page, limits)?;
    Ok(PageText::from_display(page, &list))
}

/// The state carried from one glyph to the next.
struct Previous {
    start: (f64, f64),
    end: (f64, f64),
    direction: (f64, f64),
    size: f64,
}

impl PageText {
    fn from_display(page: usize, list: &DisplayList) -> PageText {
        let mut out = Collector {
            text: String::new(),
            runs: Vec::new(),
            chars: Vec::new(),
            run_start: 0,
            run_rect: None,
            previous: None,
        };
        for item in &list.items {
            if let DisplayItem::Text { glyphs, ctm, .. } = item {
                for glyph in glyphs {
                    out.glyph(glyph, *ctm);
                }
            }
        }
        out.end_run();
        if out.text.ends_with('\n') {
            out.text.pop();
        }
        PageText {
            page,
            text: out.text,
            runs: out.runs,
            chars: out.chars,
        }
    }

    /// Finds `query` in the page text. Matching is case-insensitive unless `case_sensitive` is
    /// set. Overlapping occurrences are all reported.
    pub fn search(&self, query: &str, case_sensitive: bool) -> Vec<Match> {
        let fold = |c: char| {
            if case_sensitive {
                c
            } else {
                c.to_lowercase().next().unwrap_or(c)
            }
        };
        let needle: Vec<char> = query.chars().map(fold).collect();
        if needle.is_empty() || needle.len() > self.chars.len() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for start in 0..=self.chars.len() - needle.len() {
            let window = &self.chars[start..start + needle.len()];
            if window.iter().zip(&needle).all(|(c, q)| fold(c.ch) == *q) {
                let rect = window
                    .iter()
                    .map(|c| c.rect)
                    .reduce(Rect::union)
                    .unwrap_or(window[0].rect);
                out.push(Match {
                    page: self.page,
                    rect,
                    offset: window[0].offset,
                });
            }
        }
        out
    }
}

struct Collector {
    text: String,
    runs: Vec<TextRun>,
    chars: Vec<CharBox>,
    run_start: usize,
    run_rect: Option<Rect>,
    previous: Option<Previous>,
}

impl Collector {
    fn glyph(&mut self, glyph: &Glyph, ctm: Matrix) {
        let m = glyph.matrix;
        let along = m.a.hypot(m.b);
        let up = m.c.hypot(m.d);
        let unit = if along > 0.0 {
            (m.a / along, m.b / along)
        } else {
            (1.0, 0.0)
        };
        let vertical = if up > 0.0 {
            (m.c / up, m.d / up)
        } else {
            (0.0, 1.0)
        };
        let origin = (glyph.x, glyph.y);
        let end = (
            origin.0 + unit.0 * glyph.advance,
            origin.1 + unit.1 * glyph.advance,
        );
        let top = |p: (f64, f64)| {
            (
                p.0 + vertical.0 * glyph.font_size,
                p.1 + vertical.1 * glyph.font_size,
            )
        };
        let quad = [origin, end, top(end), top(origin)].map(|p| ctm.apply(p.0, p.1));
        let rect = Rect::bounds(&quad);

        let start_page = ctm.apply(origin.0, origin.1);
        let end_page = ctm.apply(end.0, end.1);
        let top_page = ctm.apply(top(origin).0, top(origin).1);
        let size = (top_page.0 - start_page.0).hypot(top_page.1 - start_page.1);

        if let Some(prev) = &self.previous {
            let (dx, dy) = (start_page.0 - prev.start.0, start_page.1 - prev.start.1);
            let across = dx * prev.direction.1 - dy * prev.direction.0;
            if across.abs() > 0.5 * prev.size {
                self.end_run();
            } else {
                let gap = (start_page.0 - prev.end.0) * prev.direction.0
                    + (start_page.1 - prev.end.1) * prev.direction.1;
                if gap > 0.2 * prev.size && self.text.len() > self.run_start {
                    let at = Rect {
                        x0: prev.end.0,
                        y0: prev.end.1,
                        x1: prev.end.0,
                        y1: prev.end.1,
                    };
                    self.push_char(' ', at);
                }
            }
        }

        for ch in glyph.unicode.chars() {
            self.push_char(ch, rect);
        }

        let span = (end_page.0 - start_page.0).hypot(end_page.1 - start_page.1);
        let direction = if span > 0.0 {
            (
                (end_page.0 - start_page.0) / span,
                (end_page.1 - start_page.1) / span,
            )
        } else {
            (1.0, 0.0)
        };
        self.previous = Some(Previous {
            start: start_page,
            end: end_page,
            direction,
            size,
        });
    }

    /// Appends one character with its box, and widens the current run's box.
    fn push_char(&mut self, ch: char, rect: Rect) {
        self.chars.push(CharBox {
            offset: self.text.len(),
            ch,
            rect,
        });
        self.text.push(ch);
        self.run_rect = Some(match self.run_rect {
            Some(run) => run.union(rect),
            None => rect,
        });
    }

    /// Closes the current run, if it has text, and starts a new line in the page text.
    fn end_run(&mut self) {
        if self.text.len() <= self.run_start {
            return;
        }
        let rect = self.run_rect.take().unwrap_or(Rect {
            x0: 0.0,
            y0: 0.0,
            x1: 0.0,
            y1: 0.0,
        });
        self.runs.push(TextRun {
            text: self.text[self.run_start..].to_owned(),
            rect,
            start: self.run_start,
            end: self.text.len(),
        });
        self.text.push('\n');
        self.run_start = self.text.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::page_pdf;

    fn text_of(content: &[u8], resources: &str, extra: &[Vec<u8>]) -> PageText {
        let pdf = page_pdf(content, resources, extra);
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        page_text(&doc, 0, &Limits::default()).unwrap()
    }

    fn courier() -> Vec<u8> {
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".to_vec()
    }

    #[test]
    fn a_word_split_by_kerning_in_a_tj_array_is_found() {
        let content = b"BT /F1 10 Tf 72 700 Td [(Hel) -20 (lo) -300 (world)] TJ ET";
        let page = text_of(content, "<< /Font << /F1 5 0 R >> >>", &[courier()]);
        assert_eq!(page.text, "Hello world");
        assert_eq!(page.runs.len(), 1);
        let hits = page.search("hello", false);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].offset, 0);
        assert!(hits[0].rect.x0 >= 72.0 - 1e-9 && hits[0].rect.x1 <= 72.0 + 60.0 + 1e-9);
        assert!(page.search("Hello", true).len() == 1 && page.search("HELLO", true).is_empty());
        assert_eq!(page.search("world", false)[0].offset, 6);
    }

    #[test]
    fn baseline_moves_start_new_lines_and_cm_maps_boxes() {
        let content = b"BT /F1 10 Tf 1 0 0 1 0 0 cm 0 500 Td (one) Tj 0 -20 Td (two) Tj ET";
        let page = text_of(content, "<< /Font << /F1 5 0 R >> >>", &[courier()]);
        assert_eq!(page.text, "one\ntwo");
        assert_eq!(page.runs[0].rect.y0, 500.0);
        assert_eq!(page.runs[1].start, 4);
        assert_eq!(page.search("two", true)[0].rect.y0, 480.0);
    }

    #[test]
    fn to_unicode_maps_glyph_codes_to_search_text() {
        let font =
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /ToUnicode 6 0 R >>".to_vec();
        let cmap = b"2 beginbfchar <01> <0058> <02> <0059> endbfchar";
        let cmap_stream = crate::test_support::stream_body("", cmap);
        let page = text_of(
            b"BT /F1 10 Tf 0 0 Td <0102> Tj ET",
            "<< /Font << /F1 5 0 R >> >>",
            &[font, cmap_stream],
        );
        assert_eq!(page.text, "XY");
    }

    #[test]
    fn a_match_on_an_empty_query_or_missing_text_is_empty() {
        let page = text_of(b"", "<< >>", &[]);
        assert!(page.search("", false).is_empty());
        assert!(page.search("a", false).is_empty());
    }
}
