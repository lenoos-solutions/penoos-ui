//! PDF viewer state tests.

use std::cell::Cell;
use std::rc::Rc;

use penoos_pdf_core::{Limits, PdfDocument, PdfError};
use penoos_pdf_viewer::{FlipEffect, PageMode, PageSource, PdfViewer};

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

/// A valid PDF with an xref table: one content stream per page. `(width, height, rotate)` per page.
/// `pad` bytes of comment follow the header, so the objects sit at the end of the file.
fn build_pdf(pages: &[(u32, u32, i64)], pad: usize) -> Vec<u8> {
    let n = pages.len();
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 3 + i)).collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")),
    ];
    for (i, (width, height, rotate)) in pages.iter().enumerate() {
        let rotate = if *rotate == 0 {
            String::new()
        } else {
            format!(" /Rotate {rotate}")
        };
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}]{rotate} /Contents {} 0 R >>",
            3 + n + i
        ));
    }
    for i in 0..n {
        let body = format!("0 0 1 rg 10 10 50 50 re f % page {}", i + 1);
        objects.push(format!(
            "<< /Length {} >>\nstream\n{body}\nendstream",
            body.len()
        ));
    }

    let mut out = b"%PDF-1.7\n%".to_vec();
    out.extend(vec![b' '; pad]);
    out.push(b'\n');
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{body}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    let count = objects.len() + 1;
    let mut table = format!("xref\n0 {count}\n0000000000 65535 f \n");
    for offset in offsets {
        table.push_str(&format!("{offset:010} 00000 n \n"));
    }
    table.push_str(&format!(
        "trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    ));
    out.extend(table.as_bytes());
    out
}

/// Serves ranges of an in-memory file and counts the requests and the bytes it returns.
struct CountingSource {
    data: Vec<u8>,
    requests: Rc<Cell<usize>>,
    bytes: Rc<Cell<u64>>,
}

impl PageSource for CountingSource {
    fn read_range(&self, offset: u64, len: usize) -> Result<Vec<u8>, PdfError> {
        self.requests.set(self.requests.get() + 1);
        self.bytes.set(self.bytes.get() + len as u64);
        let start = offset as usize;
        self.data
            .get(start..start + len)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| PdfError::Invalid(format!("range {offset}+{len} is past the end")))
    }
}

const SAMPLE: [(u32, u32, i64); 4] = [(612, 792, 0), (300, 400, 0), (500, 200, 90), (100, 100, 0)];

#[test]
fn continuous_layout_stacks_pages_at_zoom_and_honours_rotate() {
    let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    viewer.set_mode(PageMode::Continuous);
    viewer.set_zoom(0.5);
    let slots = viewer.layout();
    let tops: Vec<f64> = slots.iter().map(|s| s.top).collect();
    let heights: Vec<f64> = slots.iter().map(|s| s.height).collect();
    assert_eq!(tops, [0.0, 396.0, 596.0, 846.0]);
    assert_eq!(heights, [396.0, 200.0, 250.0, 50.0]);
    // Page 2 is 500 x 200 points with /Rotate 90, so it stands 200 wide and 500 high.
    assert_eq!(slots[2].width, 100.0);
    assert_eq!(slots[2].index, 2);

    viewer.set_mode(PageMode::SingleVertical);
    viewer.go(1);
    let single = viewer.layout();
    assert_eq!(single.len(), 1);
    assert_eq!((single[0].index, single[0].top), (1, 0.0));
}

#[test]
fn visible_range_selects_pages_that_intersect_the_window() {
    let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    viewer.set_mode(PageMode::Continuous);
    viewer.set_zoom(0.5);
    // Columns: page 0 is 0..396, page 1 396..596, page 2 596..846, page 3 846..896.
    assert_eq!(viewer.visible_range(0.0, 100.0), 0..1);
    assert_eq!(
        viewer.visible_range(0.0, 396.0),
        0..1,
        "the window ends where page 1 starts"
    );
    assert_eq!(viewer.visible_range(396.0, 1.0), 1..2);
    assert_eq!(viewer.visible_range(500.0, 400.0), 1..4);
    assert_eq!(
        viewer.visible_range(-50.0, 10.0),
        0..1,
        "a negative scroll is clamped"
    );
    assert_eq!(viewer.visible_range(10_000.0, 100.0), 4..4);
    assert_eq!(viewer.visible_range(0.0, 0.0), 0..0);
    assert_eq!(viewer.visible_range(0.0, f64::NAN), 0..0);
}

#[test]
fn render_visible_returns_one_image_per_page_in_view_and_matches_streamed_pixels() {
    let bytes = build_pdf(&SAMPLE, 0);
    let limits = Limits::default();
    let mut viewer = PdfViewer::open_bytes(bytes.clone(), limits).unwrap();
    viewer.set_mode(PageMode::Continuous);
    viewer.set_zoom(0.5);
    viewer.scroll_to(0.0, 500.0);
    let images = viewer.render_visible(&limits).unwrap();
    let sizes: Vec<(usize, u32, u32)> = images
        .iter()
        .map(|(index, image)| (*index, image.width, image.height))
        .collect();
    // Pages 0 and 1 are in view. Page 0 is 612 x 792 points, page 1 is 300 x 400.
    assert_eq!(sizes, [(0, 306, 396), (1, 150, 200)]);
    for (_, image) in &images {
        assert_eq!(
            image.pixels.len(),
            4 * image.width as usize * image.height as usize
        );
        assert!(image.pixels.chunks(4).any(|px| px[..3] != [255, 255, 255]));
    }

    let size = bytes.len() as u64;
    let source = CountingSource {
        data: bytes,
        requests: Rc::new(Cell::new(0)),
        bytes: Rc::new(Cell::new(0)),
    };
    let mut streamed = PdfViewer::open_streamed(source, size, limits).unwrap();
    streamed.set_mode(PageMode::Continuous);
    streamed.set_zoom(0.5);
    streamed.scroll_to(0.0, 500.0);
    assert_eq!(streamed.render_visible(&limits).unwrap(), images);

    let mut plain = PdfViewer::open(PdfDocument::parse(&build_pdf(&SAMPLE, 0), limits).unwrap());
    plain.set_mode(PageMode::Continuous);
    plain.scroll_to(0.0, 500.0);
    assert!(matches!(
        plain.render_visible(&limits),
        Err(PdfError::Invalid(_))
    ));
}

#[test]
fn streamed_open_matches_open_for_page_count_and_media_boxes() {
    let bytes = build_pdf(&SAMPLE, 0);
    let limits = Limits::default();
    let eager = PdfViewer::open(PdfDocument::parse(&bytes, limits).unwrap());
    let size = bytes.len() as u64;
    let source = CountingSource {
        data: bytes,
        requests: Rc::new(Cell::new(0)),
        bytes: Rc::new(Cell::new(0)),
    };
    let streamed = PdfViewer::open_streamed(source, size, limits).unwrap();
    let boxes = |v: &PdfViewer| {
        v.document()
            .pages
            .iter()
            .map(|p| (p.width, p.height))
            .collect::<Vec<_>>()
    };
    assert_eq!(boxes(&streamed), boxes(&eager));
    assert_eq!(boxes(&streamed).len(), SAMPLE.len());
}

#[test]
fn streamed_open_reads_only_the_tail_of_a_padded_file() {
    let bytes = build_pdf(&[(612, 792, 0); 3], 2 * 1024 * 1024);
    let size = bytes.len() as u64;
    let requests = Rc::new(Cell::new(0));
    let read = Rc::new(Cell::new(0));
    let source = CountingSource {
        data: bytes,
        requests: Rc::clone(&requests),
        bytes: Rc::clone(&read),
    };
    let viewer = PdfViewer::open_streamed(source, size, Limits::default()).unwrap();
    assert_eq!(viewer.document().pages.len(), 3);
    assert!(
        read.get() < size / 4,
        "read {} of {size} bytes in {} requests",
        read.get(),
        requests.get()
    );
}
