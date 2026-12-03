//! Notebook layout: a page's text lines in one column, with its sticky notes in a column beside them.
//!
//! This is a layout helper for a notebook-style view, not a view mode. It places regions and leaves
//! painting to the caller. Coordinates are in page points, with the origin at the top left and y
//! growing downwards.

use penoos_ui_pdf_core::{PageAnnotation, TextRun};

/// Share of the page width used by the text column.
const TEXT_SHARE: f64 = 0.66;
/// Share of the page width where the notes column starts.
const NOTES_SHARE: f64 = 0.70;
/// Height of a note box, in points.
const NOTE_HEIGHT: f64 = 14.0;
/// Height of a text line whose glyph box is thinner than this.
const MIN_LINE_HEIGHT: f64 = 8.0;
/// Page width used when the given width is not a positive number.
const DEFAULT_WIDTH: f64 = 612.0;

/// The column a notebook region is placed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteColumn {
    /// A line of the page's text.
    Text,
    /// A sticky note of the page.
    Notes,
}

/// A box in the notebook layout.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteRegion {
    /// The column the region is in.
    pub column: NoteColumn,
    /// `[x0, top, x1, bottom]` in layout points.
    pub rect: [f64; 4],
    /// The line's text, or the note's contents.
    pub text: String,
}

/// Lays out text lines and notes. Text lines come first, top to bottom, in the text column. Each
/// note goes in the notes column next to the line whose baseline is nearest the note's top, and is
/// pushed down so that notes do not overlap. Blank lines are dropped. Without lines, notes start at
/// the top.
pub fn notebook_layout(
    runs: &[TextRun],
    notes: &[PageAnnotation],
    page_width: f64,
) -> Vec<NoteRegion> {
    let width = if page_width.is_finite() && page_width > 0.0 {
        page_width
    } else {
        DEFAULT_WIDTH
    };
    let mut lines: Vec<&TextRun> = runs
        .iter()
        .filter(|run| !run.text.trim().is_empty())
        .collect();
    lines.sort_by(|a, b| {
        b.rect
            .y1
            .total_cmp(&a.rect.y1)
            .then(a.rect.x0.total_cmp(&b.rect.x0))
    });

    let mut out = Vec::with_capacity(lines.len() + notes.len());
    let mut top = 0.0;
    // Each line's page baseline, with its layout top.
    let mut anchors = Vec::with_capacity(lines.len());
    for line in lines {
        let height = (line.rect.y1 - line.rect.y0).max(MIN_LINE_HEIGHT);
        anchors.push((line.rect.y1, top));
        out.push(NoteRegion {
            column: NoteColumn::Text,
            rect: [0.0, top, width * TEXT_SHARE, top + height],
            text: line.text.clone(),
        });
        top += height;
    }

    let mut placed: Vec<(f64, &str)> = notes
        .iter()
        .filter_map(|note| match note {
            PageAnnotation::Note { rect, contents } => {
                Some((nearest_top(&anchors, rect[3]), contents.as_str()))
            }
            _ => None,
        })
        .collect();
    placed.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut next = 0.0;
    for (wanted, contents) in placed {
        let note_top = wanted.max(next);
        out.push(NoteRegion {
            column: NoteColumn::Notes,
            rect: [width * NOTES_SHARE, note_top, width, note_top + NOTE_HEIGHT],
            text: contents.to_owned(),
        });
        next = note_top + NOTE_HEIGHT;
    }
    out
}

/// The layout top of the line whose baseline is nearest `y`, or 0 with no lines.
fn nearest_top(anchors: &[(f64, f64)], y: f64) -> f64 {
    anchors
        .iter()
        .min_by(|a, b| (a.0 - y).abs().total_cmp(&(b.0 - y).abs()))
        .map_or(0.0, |&(_, top)| top)
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_pdf_core::Rect;

    fn line(text: &str, y0: f64, y1: f64) -> TextRun {
        TextRun {
            text: text.to_owned(),
            rect: Rect {
                x0: 72.0,
                y0,
                x1: 200.0,
                y1,
            },
            start: 0,
            end: 0,
        }
    }

    fn note(y0: f64, y1: f64, contents: &str) -> PageAnnotation {
        PageAnnotation::Note {
            rect: [72.0, y0, 86.0, y1],
            contents: contents.to_owned(),
        }
    }

    #[test]
    fn notes_are_stacked_beside_their_lines_without_overlap() {
        let runs = [
            line("first", 700.0, 712.0),
            line("second", 680.0, 692.0),
            line("   ", 660.0, 672.0),
        ];
        let notes = [note(690.0, 704.0, "a"), note(689.0, 703.0, "b")];
        let regions = notebook_layout(&runs, &notes, 612.0);

        assert_eq!(regions.len(), 4);
        assert_eq!(regions[0].text, "first");
        assert_eq!(regions[1].text, "second");
        assert_eq!(regions[0].column, NoteColumn::Text);
        assert_eq!(regions[2].column, NoteColumn::Notes);
        // Both notes sit by the first line, so the second is pushed below the first.
        assert_eq!(regions[2].rect[1], 0.0);
        assert_eq!(regions[3].rect[1], NOTE_HEIGHT);
    }

    #[test]
    fn a_page_without_lines_places_notes_from_the_top() {
        let regions = notebook_layout(&[], &[note(500.0, 514.0, "only")], 0.0);
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].rect[1], 0.0);
        assert_eq!(regions[0].rect[2], DEFAULT_WIDTH);
    }
}
