//! PDF viewer state tests.

use penoos_pdf_core::{Limits, PdfDocument};
use penoos_pdf_viewer::{FlipEffect, PageMode, PdfViewer};

fn doc() -> PdfDocument {
    let mut data = b"%PDF-1.7\n".to_vec();
    for i in 1..=4 {
        data.extend(format!("{i} 0 obj\n<< /Type /Page /MediaBox [0 0 612 792] >>\nstream\nBT (page {i}) Tj ET\nendstream\nendobj\n").as_bytes());
    }
    PdfDocument::parse(&data, Limits::default()).unwrap()
}

#[test]
fn navigation_modes_zoom_and_search_follow_the_document() {
    let mut viewer = PdfViewer::open(doc());
    assert_eq!(viewer.current(), 0);
    viewer.next();
    assert_eq!(viewer.current(), 1);
    viewer.previous();
    assert_eq!(viewer.current(), 0);
    viewer.go(100);
    assert_eq!(viewer.current(), 3);
    viewer.go(1);
    viewer.set_zoom(10.0);
    assert_eq!(viewer.zoom(), 4.0);
    viewer.set_zoom(f64::NAN);
    assert_eq!(viewer.zoom(), 4.0);
    viewer.set_mode(PageMode::Dual);
    assert_eq!(viewer.visible().len(), 2);
}

#[test]
fn continuous_and_presentation_modes_expose_the_expected_pages() {
    let mut viewer = PdfViewer::open(doc());
    viewer.set_mode(PageMode::ContinuousVertical);
    assert_eq!(viewer.visible().len(), 4);
    viewer.set_mode(PageMode::Presentation);
    assert_eq!(viewer.visible().len(), 1);
}

#[test]
fn search_and_internal_links_move_the_current_page() {
    let mut viewer = PdfViewer::open(doc());
    viewer.search("page 3");
    assert_eq!(viewer.current(), 2);
    assert_eq!(viewer.hits().len(), 1);
    viewer.next_hit();
    assert_eq!(viewer.current(), 2);
    assert!(viewer.follow_link("#1"));
    assert_eq!(viewer.current(), 1);
    assert!(!viewer.follow_link("https://example.com"));
}

#[test]
fn flip_effect_and_read_only_fields_are_exposed() {
    let mut viewer = PdfViewer::open(doc());
    viewer.set_flip(FlipEffect::Curl);
    assert_eq!(viewer.flip(), FlipEffect::Curl);
    viewer.set_flip(FlipEffect::Slide);
    assert_eq!(viewer.flip(), FlipEffect::Slide);
    assert!(viewer.fields().is_empty(), "the test PDF has no widgets");
}
