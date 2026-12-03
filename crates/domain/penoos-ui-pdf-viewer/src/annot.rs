//! Pop-up and highlight state for the viewer's annotation tools.
//!
//! The viewer keeps the state; the app draws the pop-up as a focused, anchored element and calls
//! [`crate::PdfViewer::close_popup`] on Escape. Anchors are in page points.

use penoos_ui_pdf_core::{AnnotationSpec, Rgb};

/// A pop-up anchored to an annotation rectangle on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct PopupState {
    /// The page the pop-up belongs to.
    pub page: usize,
    /// The annotation rectangle the pop-up points at, normalised so the lower-left corner comes
    /// first, in page points.
    pub anchor: [f64; 4],
    /// The text to show.
    pub text: String,
    /// Whether the pop-up is shown. A closed pop-up is kept until it is replaced.
    pub open: bool,
}

/// A highlight drawn with the highlight tool on one page: the quads of one drag.
#[derive(Clone, Debug, PartialEq)]
pub struct HighlightStroke {
    /// The zero-based page.
    pub page: usize,
    /// The quads, each `x1 y1 x2 y2 x3 y3 x4 y4` in page points.
    pub quads: Vec<[f64; 8]>,
}

impl HighlightStroke {
    /// The writer input for this highlight in `color`. Pass it to
    /// `penoos_ui_pdf_core::create_annotation_dict` to get the object text.
    pub fn to_spec(&self, color: Rgb) -> AnnotationSpec {
        AnnotationSpec::Highlight {
            quads: self.quads.clone(),
            color,
        }
    }
}
