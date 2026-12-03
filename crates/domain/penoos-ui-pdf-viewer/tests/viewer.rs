//! PDF viewer state tests.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_pdf_core::{Limits, PdfDocument, PdfError};
use penoos_ui_pdf_viewer::{
    Destination, Direction, FieldKind, FlipDirection, FlipEffect, FlipFrame, FormField, Grab,
    LinkDest, LinkTarget, OutlineItem, PageEdge, PageKind, PageMode, PageSource, PdfViewer,
    Pointer, PrefetchWindow, TurnEvent,
};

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
    assert_eq!(viewer.zoom(), 8.0, "the zoom ceiling is 800%, see MAX_ZOOM");
    viewer.set_zoom(f64::NAN);
    assert_eq!(viewer.zoom(), 8.0);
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
fn export_page_images_follow_the_requested_order_and_match_the_visible_pixels() {
    let bytes = build_pdf(&SAMPLE, 0);
    let limits = Limits::default();
    let mut viewer = PdfViewer::open_bytes(bytes, limits).unwrap();
    viewer.set_mode(PageMode::Continuous);
    viewer.set_zoom(0.5);
    viewer.scroll_to(0.0, 500.0);
    let visible = viewer.render_visible(&limits).unwrap();

    let exported = viewer.export_page_images(&[1, 0], 0.5, &limits).unwrap();
    let sizes: Vec<(u32, u32)> = exported.iter().map(|i| (i.width, i.height)).collect();
    assert_eq!(sizes, [(150, 200), (306, 396)]);
    assert_eq!(exported[1], visible[0].1);

    assert!(viewer.export_page_images(&[99], 1.0, &limits).is_err());
    assert!(
        viewer
            .export_page_images(&[], 1.0, &limits)
            .unwrap()
            .is_empty()
    );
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

#[test]
fn horizontal_strip_places_pages_left_to_right_at_zoom() {
    let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    viewer.set_mode(PageMode::ContinuousHorizontal);
    viewer.set_zoom(0.5);
    let slots = viewer.layout();
    let lefts: Vec<f64> = slots.iter().map(|s| s.left).collect();
    assert_eq!(lefts, [0.0, 306.0, 456.0, 556.0]);
    assert!(slots.iter().all(|s| s.top == 0.0));
    // Page 2 is 500 x 200 points with /Rotate 90, so it stands 100 wide and 250 high at 50%.
    assert_eq!((slots[2].width, slots[2].height), (100.0, 250.0));
}

#[test]
fn single_and_presentation_layouts_hold_only_the_current_page() {
    let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    viewer.set_mode(PageMode::SingleVertical);
    viewer.go(1);
    let single = viewer.layout();
    assert_eq!(single.len(), 1);
    assert_eq!(
        (single[0].index, single[0].left, single[0].top),
        (1, 0.0, 0.0)
    );

    viewer.set_mode(PageMode::Presentation);
    viewer.set_viewport(800.0, 600.0);
    // Page 1 is 300 x 400 points, so the fit scale is min(800 / 300, 600 / 400) = 1.5.
    let fitted = viewer.layout();
    assert_eq!((fitted[0].width, fitted[0].height), (450.0, 600.0));
    viewer.set_viewport(0.0, 0.0);
    viewer.set_zoom(0.5);
    assert_eq!(
        viewer.layout()[0].height,
        200.0,
        "no viewport falls back to the zoom"
    );
    viewer.next();
    assert_eq!(viewer.layout()[0].index, 2);
}

#[test]
fn dual_layout_places_the_current_spread_side_by_side() {
    let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    viewer.set_mode(PageMode::Dual);
    viewer.set_zoom(0.5);
    viewer.go(0);
    let first = viewer.layout();
    assert_eq!(first.iter().map(|s| s.index).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(
        first.iter().map(|s| s.left).collect::<Vec<_>>(),
        [0.0, 306.0]
    );
    assert_eq!(
        first.iter().map(|s| s.height).collect::<Vec<_>>(),
        [396.0, 200.0]
    );
    viewer.go(3);
    let last = viewer.layout();
    assert_eq!(last.iter().map(|s| s.index).collect::<Vec<_>>(), [2, 3]);
    assert_eq!(
        last.iter().map(|s| s.left).collect::<Vec<_>>(),
        [0.0, 100.0]
    );
    assert_eq!(viewer.visible().len(), 2);
}

#[test]
fn spreads_pair_pages_for_dual_and_offset_them_for_book() {
    let mut pages = SAMPLE.to_vec();
    pages.push((200, 200, 0));
    let mut viewer = PdfViewer::open_bytes(build_pdf(&pages, 0), Limits::default()).unwrap();
    viewer.set_mode(PageMode::Dual);
    assert_eq!(viewer.spreads(), [vec![0, 1], vec![2, 3], vec![4]]);

    viewer.set_mode(PageMode::Book);
    viewer.set_zoom(0.5);
    assert_eq!(viewer.spreads(), [vec![0], vec![1, 2], vec![3, 4]]);
    // The cover is alone on the right, after an empty left half as wide as itself.
    viewer.go(0);
    let cover = viewer.layout();
    assert_eq!((cover.len(), cover[0].index, cover[0].left), (1, 0, 306.0));
    viewer.go(2);
    let spread = viewer.layout();
    assert_eq!(spread.iter().map(|s| s.index).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(
        spread.iter().map(|s| s.left).collect::<Vec<_>>(),
        [0.0, 150.0]
    );
}

/// A PDF from `(object number, body)` pairs, with an xref table and a trailer whose `/Root` is 1.
fn custom_pdf(objects: &[(u32, String)]) -> Vec<u8> {
    let max = objects.iter().map(|(num, _)| *num).max().unwrap_or(0);
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = vec![None; max as usize + 1];
    for (num, body) in objects {
        offsets[*num as usize] = Some(out.len());
        out.extend(format!("{num} 0 obj\n{body}\nendobj\n").as_bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", max + 1).as_bytes());
    for offset in &offsets[1..] {
        match offset {
            Some(offset) => out.extend(format!("{offset:010} 00000 n \n").as_bytes()),
            None => out.extend(b"0000000000 65535 f \n"),
        }
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            max + 1
        )
        .as_bytes(),
    );
    out
}

/// A stream object body with a correct `/Length`.
fn stream(body: &str) -> String {
    format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len())
}

/// Two 300 x 400 pages, an outline entry to page 2, a named destination, two link annotations on
/// page 1, and a text field and a read-only check box in the AcroForm.
fn navigable_pdf() -> Vec<u8> {
    custom_pdf(&[
        (1, "<< /Type /Catalog /Pages 2 0 R /Outlines 10 0 R /AcroForm 20 0 R /Dests << /intro [3 0 R /XYZ 0 200 0] >> >>".to_owned()),
        (2, "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>".to_owned()),
        (3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Contents 5 0 R /Annots [30 0 R 31 0 R 32 0 R] >>".to_owned()),
        (4, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Contents 6 0 R >>".to_owned()),
        (5, stream("0 0 1 rg 10 10 50 50 re f")),
        (6, stream("1 0 0 rg 10 10 50 50 re f")),
        (10, "<< /Type /Outlines /First 11 0 R /Count 1 >>".to_owned()),
        (11, "<< /Title (Start) /Dest [4 0 R /XYZ 0 300 0] >>".to_owned()),
        (20, "<< /Fields [21 0 R 22 0 R] >>".to_owned()),
        (21, "<< /FT /Tx /T (email) /V (a@b.c) /P 3 0 R >>".to_owned()),
        (22, "<< /FT /Btn /Ff 1 /T (agree) /V /Off /P 3 0 R >>".to_owned()),
        (30, "<< /Type /Annot /Subtype /Link /Rect [0 0 50 50] /Dest [4 0 R /XYZ 0 100 0] >>".to_owned()),
        (31, "<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] /A << /S /URI /URI (javascript:alert(1)) >> >>".to_owned()),
        (32, "<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] /A << /S /URI /URI (https://example.com) >> >>".to_owned()),
    ])
}

#[test]
fn outline_links_fields_and_destinations_come_from_the_file() {
    let mut viewer = PdfViewer::open_bytes(navigable_pdf(), Limits::default()).unwrap();
    assert_eq!(
        viewer.outline(),
        [OutlineItem {
            title: "Start".to_owned(),
            page: Some(1),
            depth: 0,
            children_open: false,
        }]
    );
    assert_eq!(
        viewer.page_links(0),
        [
            LinkTarget {
                rect: [0.0, 0.0, 50.0, 50.0],
                target: LinkDest::Page(1, Some(100.0)),
            },
            LinkTarget {
                rect: [0.0, 0.0, 10.0, 10.0],
                target: LinkDest::Rejected("javascript:alert(1)".to_owned()),
            },
            LinkTarget {
                rect: [0.0, 0.0, 10.0, 10.0],
                target: LinkDest::Uri("https://example.com".to_owned()),
            },
        ]
    );
    assert_eq!(
        viewer.fields(),
        [
            FormField {
                name: "email".to_owned(),
                kind: FieldKind::Text,
                value: "a@b.c".to_owned(),
                read_only: false,
                page: Some(0),
            },
            FormField {
                name: "agree".to_owned(),
                kind: FieldKind::Checkbox,
                value: "Off".to_owned(),
                read_only: true,
                page: Some(0),
            },
        ]
    );
    assert_eq!(
        viewer.resolve_destination("intro"),
        Some(Destination {
            page: 0,
            top: Some(200.0)
        })
    );

    assert_eq!(viewer.link_target("#1"), LinkDest::Page(1, None));
    assert_eq!(
        viewer.link_target("javascript:alert(1)"),
        LinkDest::Rejected("javascript:alert(1)".to_owned())
    );
    assert_eq!(
        viewer.link_target("https://example.com"),
        LinkDest::Uri("https://example.com".to_owned())
    );
    assert!(
        !viewer.follow_link("https://example.com"),
        "external links are not followed"
    );
    assert_eq!(viewer.current(), 0);
    assert!(viewer.follow_link("intro"));
    assert_eq!(viewer.current(), 0);
    assert!(viewer.follow_link("#1"));
    assert_eq!(viewer.current(), 1);
}

#[test]
fn thumbnails_fit_the_longest_side_and_hit_the_lru_cache() {
    let viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    // Page 0 is 612 x 792 points, so 100 pixels of height is 77 wide.
    let first = viewer.thumbnail(0, 100).unwrap();
    assert_eq!((first.width, first.height), (77, 100));
    let again = viewer.thumbnail(0, 100).unwrap();
    assert_eq!(first, again);
    assert_eq!(
        viewer.thumbnail_stats(),
        penoos_ui_pdf_viewer::ThumbnailStats {
            hits: 1,
            renders: 1
        }
    );

    // 32 more sizes evict the first thumbnail, so asking for it again renders it.
    for side in 10..42 {
        viewer.thumbnail(0, side).unwrap();
    }
    viewer.thumbnail(0, 100).unwrap();
    assert_eq!(viewer.thumbnail_stats().renders, 34);

    assert!(viewer.thumbnail(0, 0).is_err());
    assert!(viewer.thumbnail(0, 4096).is_err());
    assert!(viewer.thumbnail(99, 100).is_err());
    let no_bytes =
        PdfViewer::open(PdfDocument::parse(&build_pdf(&SAMPLE, 0), Limits::default()).unwrap());
    assert!(
        no_bytes.thumbnail(0, 100).is_err(),
        "no file bytes, so nothing to render"
    );
}

#[test]
fn a_page_turn_moves_only_when_it_is_finished_and_cancel_keeps_the_page() {
    let mut viewer = PdfViewer::open(doc());
    assert!(viewer.begin_flip(FlipDirection::Forward));
    viewer.set_flip_progress(0.5);
    assert_eq!(
        viewer.current(),
        0,
        "the page changes only at the end of the turn"
    );
    assert_eq!(viewer.flip_in_progress().map(|f| f.to), Some(1));
    viewer.cancel_flip();
    assert_eq!(viewer.current(), 0);
    assert!(viewer.begin_flip(FlipDirection::Forward));
    viewer.finish_flip();
    assert_eq!(viewer.current(), 1);
}

#[test]
fn a_turn_past_either_end_is_refused_and_reduced_motion_commits_at_once() {
    let mut viewer = PdfViewer::open(doc());
    assert!(
        !viewer.begin_flip(FlipDirection::Backward),
        "page 1 has no previous page"
    );
    viewer.go(3);
    assert!(
        !viewer.begin_flip(FlipDirection::Forward),
        "the last page has no next page"
    );
    viewer.set_reduced_motion(true);
    assert!(viewer.begin_flip(FlipDirection::Backward));
    assert_eq!(viewer.current(), 2);
    assert!(viewer.flip_in_progress().is_none());
}

#[test]
fn a_popup_is_anchored_with_ordered_corners_and_closes() {
    let mut viewer = PdfViewer::open(doc());
    viewer.open_popup(2, [300.0, 400.0, 100.0, 200.0], "Check this");
    let popup = viewer.popup().expect("a popup is open");
    assert_eq!(popup.anchor, [100.0, 200.0, 300.0, 400.0]);
    assert_eq!(
        (popup.page, popup.text.as_str(), popup.open),
        (2, "Check this", true)
    );
    viewer.close_popup();
    assert!(!viewer.popup().unwrap().open);
}

#[test]
fn highlight_strokes_are_collected_up_to_the_quad_limit() {
    let mut viewer = PdfViewer::open(doc());
    let quad = [0.0; 8];
    assert!(viewer.add_highlight(0, vec![quad]));
    assert!(
        !viewer.add_highlight(0, Vec::new()),
        "an empty stroke is refused"
    );
    assert!(
        !viewer.add_highlight(0, vec![quad; 1025]),
        "a stroke past the limit is refused"
    );
    assert_eq!(viewer.highlights().len(), 1);
}

#[test]
fn the_flip_frame_follows_the_effect_mode_and_reduced_motion() {
    let mut viewer = PdfViewer::open(doc());
    assert!(
        viewer.flip_frame(612.0).is_none(),
        "no frame without a turn"
    );
    viewer.set_flip(FlipEffect::Slide);
    viewer.begin_flip(FlipDirection::Forward);
    viewer.set_flip_progress(0.0);
    assert!(matches!(
        viewer.flip_frame(612.0),
        Some(penoos_ui_pdf_viewer::FlipFrame::Slide { .. })
    ));
    viewer.set_mode(PageMode::Card);
    assert!(matches!(
        viewer.flip_frame(612.0),
        Some(penoos_ui_pdf_viewer::FlipFrame::Card(_))
    ));
    viewer.set_mode(PageMode::Dual);
    viewer.set_flip(FlipEffect::Book);
    assert!(matches!(
        viewer.flip_frame(612.0),
        Some(penoos_ui_pdf_viewer::FlipFrame::Spread(_))
    ));
    viewer.set_reduced_motion(true);
    viewer.set_reduced_motion(false);
    viewer.begin_flip(FlipDirection::Forward);
    viewer.set_reduced_motion(true);
    assert!(
        viewer.flip_frame(612.0).is_none(),
        "reduced motion commits the turn at once"
    );
    viewer.set_flip(FlipEffect::None);
    viewer.set_reduced_motion(false);
    viewer.begin_flip(FlipDirection::Backward);
    assert!(matches!(
        viewer.flip_frame(612.0),
        Some(penoos_ui_pdf_viewer::FlipFrame::Crossfade { .. })
    ));
}

#[test]
fn pan_moves_the_page_by_the_pan_delta_in_every_mode() {
    let modes = [
        PageMode::SingleVertical,
        PageMode::SingleHorizontal,
        PageMode::Dual,
        PageMode::Book,
        PageMode::Presentation,
        PageMode::Notebook,
        PageMode::ContinuousVertical,
        PageMode::Continuous,
        PageMode::ContinuousHorizontal,
        PageMode::Slide,
        PageMode::Card,
    ];
    for mode in modes {
        let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
        viewer.set_mode(mode);
        viewer.set_viewport(100.0, 100.0);
        // Zoom 2 leaves the fit of Presentation and Notebook, and makes the page larger than the view.
        viewer.set_zoom(2.0);
        let page = viewer.layout()[0].index;
        let before = viewer.screen_origin_of(page).unwrap();
        assert!(viewer.pan_by(-10.0, -15.0), "{mode:?} moves");
        let after = viewer.screen_origin_of(page).unwrap();
        assert_eq!(
            (after.0 - before.0, after.1 - before.1),
            (-10.0, -15.0),
            "{mode:?}"
        );
    }
}

#[test]
fn fit_width_and_fit_page_size_the_current_page_and_centre_it() {
    let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    viewer.set_mode(PageMode::SingleVertical);
    assert!(!viewer.fit_width(), "no viewport width yet");
    viewer.set_viewport(306.0, 500.0);
    assert!(viewer.fit_width());
    assert_eq!(viewer.zoom(), 0.5, "612 points across 306 units");
    viewer.set_zoom(1.0);
    assert!(viewer.fit_page());
    // The page is 306 x 396 at 0.5: the width is the tighter fit, and the page is centred vertically.
    assert_eq!(viewer.zoom(), 0.5);
    assert_eq!(viewer.screen_origin_of(0), Some((0.0, 52.0)));
}

#[test]
fn presentation_fits_by_default_and_a_pinch_takes_over_until_reset() {
    let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    viewer.set_viewport(800.0, 600.0);
    viewer.set_mode(PageMode::Presentation);
    viewer.go(1);
    // Page 1 is 300 x 400 points: the fit is min(800 / 300, 600 / 400) = 1.5.
    assert_eq!(viewer.zoom(), 1.5);
    assert!(viewer.zoom_at(2.0, 400.0, 300.0));
    assert_eq!(viewer.zoom(), 3.0, "a pinch starts from the fitted scale");
    viewer.reset_view();
    assert_eq!(viewer.zoom(), 1.5, "reset fits the page again");
}

#[test]
fn double_tap_toggles_fit_width_and_a_slow_or_distant_pair_does_not() {
    let mut viewer = PdfViewer::open_bytes(build_pdf(&SAMPLE, 0), Limits::default()).unwrap();
    viewer.set_mode(PageMode::SingleVertical);
    viewer.set_viewport(306.0, 500.0);
    let tap = |viewer: &mut PdfViewer, x: f64, y: f64, time: f64| {
        viewer.pointer(Pointer::Down { id: 1, x, y }, time);
        viewer.pointer(Pointer::Up { id: 1 }, time + 20.0)
    };

    assert!(!tap(&mut viewer, 50.0, 50.0, 0.0));
    assert!(
        tap(&mut viewer, 52.0, 51.0, 200.0),
        "inside 300 ms and 24 px"
    );
    assert_eq!(viewer.zoom(), 0.5, "fit width of the 612 point page");

    assert!(!tap(&mut viewer, 50.0, 50.0, 1000.0));
    assert!(tap(&mut viewer, 50.0, 50.0, 1200.0));
    assert_eq!(viewer.zoom(), 1.0, "a second double tap goes to 100%");

    assert!(!tap(&mut viewer, 50.0, 50.0, 2000.0));
    assert!(
        !tap(&mut viewer, 50.0, 50.0, 2400.0),
        "400 ms apart is too slow"
    );
    assert!(!tap(&mut viewer, 50.0, 50.0, 3000.0));
    assert!(
        !tap(&mut viewer, 80.0, 50.0, 3100.0),
        "30 px apart is too far"
    );
    assert_eq!(viewer.zoom(), 1.0, "neither pair changed the view");
}

#[test]
fn single_mode_window_is_the_current_page_and_its_prefetch_neighbours() {
    let bytes = build_pdf(&[(100, 100, 0); 6], 0);
    let mut viewer = PdfViewer::open_bytes(bytes, Limits::default()).unwrap();
    viewer.set_mode(PageMode::SingleVertical);
    assert_eq!(
        viewer.window_pages(),
        0..3,
        "one page before is clamped, two after"
    );
    viewer.go(3);
    assert_eq!(viewer.window_pages(), 2..6);
    viewer.set_prefetch_window(PrefetchWindow {
        before: 0,
        after: 0,
    });
    assert_eq!(viewer.window_pages(), 3..4);
}

#[test]
fn continuous_window_is_the_scroll_range_expanded_by_the_prefetch_window() {
    let bytes = build_pdf(&[(612, 792, 0); 6], 0);
    let mut viewer = PdfViewer::open_bytes(bytes, Limits::default()).unwrap();
    viewer.set_mode(PageMode::Continuous);
    viewer.set_zoom(0.5);
    viewer.scroll_to(0.0, 500.0);
    assert_eq!(viewer.window_pages(), 0..4, "pages 0 and 1 are in view");
    viewer.scroll_to(1000.0, 500.0);
    assert_eq!(viewer.window_pages(), 1..6, "pages 2 and 3 are in view");
}

#[test]
fn dual_window_counts_spreads_around_the_current_spread() {
    let bytes = build_pdf(&[(100, 100, 0); 10], 0);
    let mut viewer = PdfViewer::open_bytes(bytes, Limits::default()).unwrap();
    viewer.set_mode(PageMode::Dual);
    assert_eq!(
        viewer.window_pages(),
        0..6,
        "spreads 0 to 2 are [0,1], [2,3], [4,5]"
    );
    viewer.go(4);
    assert_eq!(
        viewer.window_pages(),
        2..10,
        "spreads 1 to 4 around spread 2"
    );
}

#[test]
fn prefetch_plan_starts_at_the_current_page_and_skips_cached_pages() {
    let bytes = build_pdf(&[(100, 100, 0); 4], 0);
    let limits = Limits::default();
    let mut viewer = PdfViewer::open_bytes(bytes, limits).unwrap();
    viewer.set_mode(PageMode::SingleVertical);
    viewer.go(1);
    assert_eq!(viewer.prefetch_plan(&limits), [1, 2, 0, 3]);
    viewer.render_page_cached(1, &limits).unwrap();
    assert_eq!(viewer.prefetch_plan(&limits), [2, 0, 3]);
}

#[test]
fn prefetch_step_renders_each_planned_page_once_and_then_stops() {
    let bytes = build_pdf(&[(100, 100, 0); 4], 0);
    let limits = Limits::default();
    let mut viewer = PdfViewer::open_bytes(bytes, limits).unwrap();
    viewer.set_mode(PageMode::SingleVertical);
    viewer.go(1);
    let planned = viewer.prefetch_plan(&limits);
    let mut rendered = Vec::new();
    while let Some(page) = viewer.prefetch_step(&limits) {
        rendered.push(page);
    }
    assert_eq!(rendered, planned);
    assert_eq!(viewer.prefetch_step(&limits), None);
    assert!(viewer.prefetch_plan(&limits).is_empty());
    viewer.render_visible(&limits).unwrap();
    assert_eq!(
        viewer.cache_stats().hits,
        1,
        "the current page came from the prefetch"
    );
    assert_eq!(viewer.cache_stats().misses, 0);
}

#[test]
fn prefetch_plan_never_asks_for_more_pages_than_the_cache_holds() {
    let bytes = build_pdf(&[(100, 100, 0); 16], 0);
    let limits = Limits::default();
    let mut viewer = PdfViewer::open_bytes(bytes, limits).unwrap();
    viewer.set_mode(PageMode::Continuous);
    viewer.set_zoom(0.5);
    viewer.scroll_to(0.0, 1000.0);
    assert_eq!(viewer.window_pages(), 0..16);
    let mut count = 0;
    while viewer.prefetch_step(&limits).is_some() {
        count += 1;
    }
    assert_eq!(count, 12, "the default cache holds 12 pages");
    assert_eq!(
        viewer.cache_stats().evictions,
        0,
        "no page was pushed out of the plan"
    );
}

#[test]
fn leaving_the_window_evicts_the_cached_page() {
    let bytes = build_pdf(&[(100, 100, 0); 4], 0);
    let limits = Limits::default();
    let mut viewer = PdfViewer::open_bytes(bytes, limits).unwrap();
    viewer.set_mode(PageMode::SingleVertical);
    viewer.render_page_cached(0, &limits).unwrap();
    viewer.go(3);
    assert_eq!(
        viewer.cache_stats().evictions,
        1,
        "page 0 is before the window at page 3"
    );
    viewer.render_page_cached(3, &limits).unwrap();
    assert_eq!(viewer.cache_stats().hits, 0);
}

#[test]
fn a_second_render_visible_is_served_from_the_cache() {
    let bytes = build_pdf(&SAMPLE, 0);
    let limits = Limits::default();
    let mut viewer = PdfViewer::open_bytes(bytes, limits).unwrap();
    viewer.set_mode(PageMode::Continuous);
    viewer.set_zoom(0.5);
    viewer.scroll_to(0.0, 500.0);
    let first = viewer.render_visible(&limits).unwrap();
    assert_eq!(viewer.cache_stats().hits, 0);
    assert_eq!(viewer.cache_stats().misses, 2);
    let second = viewer.render_visible(&limits).unwrap();
    assert_eq!(second, first);
    assert_eq!(viewer.cache_stats().hits, 2);
    assert_eq!(viewer.cache_stats().misses, 2);
}

#[test]
fn streamed_range_stats_show_the_open_reads_and_the_pages_render_like_the_file() {
    let bytes = build_pdf(&[(612, 792, 0); 3], 2 * 1024 * 1024);
    let limits = Limits::default();
    let size = bytes.len() as u64;
    let plain = PdfViewer::open_bytes(bytes.clone(), limits).unwrap();
    let source = CountingSource {
        data: bytes,
        requests: Rc::new(Cell::new(0)),
        bytes: Rc::new(Cell::new(0)),
    };
    let streamed = PdfViewer::open_streamed(source, size, limits).unwrap();
    let opened = streamed.range_stats();
    assert_eq!(opened.total_bytes, size);
    assert!(
        opened.chunks > 0 && opened.bytes_read < size / 4,
        "{opened:?}"
    );

    let from_stream = streamed.render_page_cached(0, &limits).unwrap();
    let from_file = plain.render_page_cached(0, &limits).unwrap();
    assert_eq!(*from_stream, *from_file);
    // The render read its page's ranges, not the whole file.
    assert!(
        streamed.range_stats().bytes_read < size / 4,
        "{:?}",
        streamed.range_stats()
    );
}

/// A four-page book at 100%: in Dual, pages 0 and 1 share a spread, and page 1 is the right page
/// (x 612..1224, height 792). The grab zone is 120 device units.
fn book_viewer() -> PdfViewer {
    let mut viewer = PdfViewer::open(doc());
    viewer.set_mode(PageMode::Dual);
    viewer.set_flip(FlipEffect::Book);
    viewer
}

const RIGHT_BOTTOM: (f64, f64) = (1220.0, 780.0);

#[test]
fn a_forward_drag_from_the_bottom_right_corner_turns_the_right_page_over_the_spine() {
    let mut viewer = book_viewer();
    let drag = viewer
        .begin_drag(
            Grab::Corner(Direction::Down),
            RIGHT_BOTTOM.0,
            RIGHT_BOTTOM.1,
            0.0,
        )
        .expect("the corner is a grab zone");
    assert_eq!(drag.direction, FlipDirection::Forward);
    assert_eq!(drag.spine_x, 612.0);
    assert_eq!(drag.target, 2);
    assert_eq!((drag.faces.front, drag.faces.back), (Some(1), Some(2)));
    assert_eq!(
        (drag.faces.under_left, drag.faces.under_right),
        (Some(0), Some(3))
    );
    assert!(!drag.is_rigid(), "soft pages bend");
    assert!(drag.progress < 0.1, "the pointer is at the rest edge");
    assert!(matches!(drag.pose(), FlipFrame::Curl(_)));
    assert_eq!(viewer.flip_frame(612.0), Some(drag.pose()));
    assert!(
        viewer
            .begin_drag(Grab::Corner(Direction::Up), 1220.0, 10.0, 0.0)
            .is_none(),
        "one turn at a time"
    );
}

#[test]
fn release_past_half_completes_after_the_animation_and_below_half_cancels() {
    let mut viewer = book_viewer();
    viewer.begin_drag(
        Grab::Corner(Direction::Down),
        RIGHT_BOTTOM.0,
        RIGHT_BOTTOM.1,
        0.0,
    );
    assert!(viewer.update_drag(500.0, 780.0, 1000.0));
    assert_eq!(viewer.release(500.0, 780.0, 1000.0), Some(true));
    assert_eq!(
        viewer.current(),
        0,
        "the page changes when the animation ends"
    );
    assert!(!viewer.advance_turn(0.0));
    assert!(viewer.advance_turn(1000.0));
    assert_eq!(viewer.current(), 2);

    let mut viewer = book_viewer();
    viewer.begin_drag(
        Grab::Corner(Direction::Down),
        RIGHT_BOTTOM.0,
        RIGHT_BOTTOM.1,
        0.0,
    );
    viewer.update_drag(900.0, 780.0, 1000.0);
    assert_eq!(viewer.release(900.0, 780.0, 1000.0), Some(false));
    assert!(viewer.advance_turn(1000.0));
    assert_eq!(viewer.current(), 0, "a cancelled turn keeps the page");
    assert_eq!(
        viewer.release(900.0, 780.0, 1000.0),
        None,
        "no turn is left"
    );
}

#[test]
fn a_fast_flick_completes_a_turn_that_is_below_half() {
    let mut viewer = book_viewer();
    viewer.begin_drag(
        Grab::Corner(Direction::Down),
        RIGHT_BOTTOM.0,
        RIGHT_BOTTOM.1,
        0.0,
    );
    viewer.update_drag(1000.0, 780.0, 10.0);
    assert_eq!(viewer.release(900.0, 780.0, 20.0), Some(true));
    assert!(viewer.turn_drag().is_some_and(|drag| drag.progress < 0.5));
    assert!(viewer.advance_turn(1000.0));
    assert_eq!(viewer.current(), 2);
}

#[test]
fn a_backward_drag_starts_on_the_left_edge_and_turns_toward_the_previous_spread() {
    let mut viewer = book_viewer();
    viewer.go(2);
    let drag = viewer
        .begin_drag(Grab::Edge(PageEdge::Left), 5.0, 400.0, 0.0)
        .expect("the left edge is a grab zone");
    assert_eq!(drag.direction, FlipDirection::Backward);
    assert_eq!(drag.spine_x, 612.0);
    assert_eq!(drag.target, 0);
    assert_eq!((drag.faces.front, drag.faces.back), (Some(2), Some(1)));
    assert_eq!(
        (drag.faces.under_left, drag.faces.under_right),
        (Some(0), Some(3))
    );
    viewer.update_drag(900.0, 400.0, 1000.0);
    assert_eq!(viewer.release(900.0, 400.0, 1000.0), Some(true));
    assert!(viewer.advance_turn(1000.0));
    assert_eq!(viewer.current(), 0);
}

#[test]
fn hit_testing_follows_the_grab_zone_and_its_fraction() {
    assert!(
        book_viewer()
            .begin_drag(Grab::Corner(Direction::Down), 1224.0 - 110.0, 780.0, 0.0)
            .is_some(),
        "110 units from the edge is inside the 120-unit zone"
    );
    assert!(
        book_viewer()
            .begin_drag(Grab::Corner(Direction::Down), 1224.0 - 130.0, 780.0, 0.0)
            .is_none(),
        "130 units is outside the default zone"
    );
    assert!(
        book_viewer()
            .begin_drag(Grab::Edge(PageEdge::Right), 1220.0, 400.0, 0.0)
            .is_some()
    );
    assert!(
        book_viewer()
            .begin_drag(Grab::Edge(PageEdge::Right), 1220.0, 790.0, 0.0)
            .is_none(),
        "the bottom corner is not the edge"
    );
    assert!(
        book_viewer()
            .begin_drag(Grab::Corner(Direction::Down), 900.0, 780.0, 0.0)
            .is_none()
    );

    let mut viewer = book_viewer();
    assert!(!viewer.set_grab_fraction(0.0));
    assert!(!viewer.set_grab_fraction(0.6));
    assert_eq!(viewer.grab_fraction(), 0.12);
    assert!(viewer.set_grab_fraction(0.2));
    assert!(
        viewer
            .begin_drag(Grab::Corner(Direction::Down), 1224.0 - 150.0, 780.0, 0.0)
            .is_some()
    );
}

#[test]
fn a_second_pointer_hands_the_gesture_to_the_viewport_and_pinch_zooms() {
    let mut viewer = book_viewer();
    assert_eq!(
        viewer.turn_pointer(
            Pointer::Down {
                id: 1,
                x: RIGHT_BOTTOM.0,
                y: RIGHT_BOTTOM.1
            },
            0.0
        ),
        TurnEvent::Started
    );
    let second = Pointer::Down {
        id: 2,
        x: 300.0,
        y: 300.0,
    };
    assert_eq!(viewer.turn_pointer(second, 5.0), TurnEvent::NotHandled);
    assert!(viewer.turn_drag().is_none(), "the turn is abandoned");
    assert_eq!(
        viewer.turn_pointer(
            Pointer::Move {
                id: 1,
                x: 1000.0,
                y: 780.0
            },
            10.0
        ),
        TurnEvent::NotHandled
    );
    assert_eq!(
        viewer.turn_pointer(Pointer::Up { id: 1 }, 20.0),
        TurnEvent::NotHandled
    );

    viewer.pointer(second, 5.0);
    viewer.pointer(
        Pointer::Move {
            id: 2,
            x: 400.0,
            y: 300.0,
        },
        10.0,
    );
    assert_ne!(viewer.zoom(), 1.0, "the two pointers pinch the view");
}

#[test]
fn a_divider_turns_rigidly_and_its_faces_show_no_content() {
    let mut viewer = book_viewer();
    assert!(viewer.set_page_kind(1, PageKind::Divider));
    let drag = viewer
        .begin_drag(
            Grab::Corner(Direction::Down),
            RIGHT_BOTTOM.0,
            RIGHT_BOTTOM.1,
            0.0,
        )
        .unwrap();
    assert!(drag.is_rigid());
    assert!(matches!(drag.pose(), FlipFrame::Rigid(_)));
    assert_eq!(drag.faces.front, None, "the leaf's own face is a divider");
    assert_eq!(drag.faces.back, Some(2));

    let mut viewer = book_viewer();
    viewer.set_page_kind(3, PageKind::Divider);
    let drag = viewer
        .begin_drag(
            Grab::Corner(Direction::Down),
            RIGHT_BOTTOM.0,
            RIGHT_BOTTOM.1,
            0.0,
        )
        .unwrap();
    assert_eq!(drag.faces.under_right, None, "a revealed divider is blank");
}

#[test]
fn setting_a_page_kind_changes_the_pose_kind_and_covers_are_hard() {
    let soft = book_viewer()
        .begin_drag(
            Grab::Corner(Direction::Down),
            RIGHT_BOTTOM.0,
            RIGHT_BOTTOM.1,
            0.0,
        )
        .unwrap();
    assert!(matches!(soft.pose(), FlipFrame::Curl(_)));

    let mut viewer = book_viewer();
    assert_eq!(viewer.page_kind(1), PageKind::Soft, "soft by default");
    assert!(viewer.set_page_kind(1, PageKind::Hard));
    let hard = viewer
        .begin_drag(
            Grab::Corner(Direction::Down),
            RIGHT_BOTTOM.0,
            RIGHT_BOTTOM.1,
            0.0,
        )
        .unwrap();
    assert!(matches!(hard.pose(), FlipFrame::Rigid(_)));
    assert!(!viewer.set_page_kind(99, PageKind::Hard), "past the end");

    let mut viewer = PdfViewer::open(doc());
    viewer.set_mode(PageMode::Book);
    viewer.set_flip(FlipEffect::Book);
    viewer.set_book_covers(true, false);
    assert_eq!(viewer.page_kind(0), PageKind::Hard);
    assert_eq!(viewer.page_kind(3), PageKind::Soft);
    let cover = viewer
        .begin_drag(
            Grab::Corner(Direction::Down),
            RIGHT_BOTTOM.0,
            RIGHT_BOTTOM.1,
            0.0,
        )
        .expect("the lone cover sits on the right in Book mode");
    assert!(cover.is_rigid());
    assert_eq!((cover.faces.front, cover.faces.back), (Some(0), Some(1)));
    assert_eq!(cover.target, 1);
}

#[test]
fn a_single_page_turns_about_its_left_edge_when_it_goes_backward() {
    let mut viewer = PdfViewer::open(doc());
    viewer.set_mode(PageMode::SingleHorizontal);
    viewer.set_flip(FlipEffect::Book);
    viewer.go(1);
    let drag = viewer
        .begin_drag(Grab::Edge(PageEdge::Left), 5.0, 400.0, 0.0)
        .expect("the single page has a left edge");
    assert_eq!(drag.direction, FlipDirection::Backward);
    assert_eq!(
        drag.spine_x, 612.0,
        "the spine is the page's left edge, turned back"
    );
    assert_eq!(drag.target, 0);

    let mut first = PdfViewer::open(doc());
    first.set_mode(PageMode::SingleHorizontal);
    first.set_flip(FlipEffect::Book);
    assert!(
        first
            .begin_drag(Grab::Edge(PageEdge::Left), 5.0, 400.0, 0.0)
            .is_none(),
        "the first page has no previous page"
    );
    let forward = first
        .begin_drag(Grab::Corner(Direction::Up), 610.0, 5.0, 0.0)
        .expect("the top right corner turns forward");
    assert_eq!((forward.spine_x, forward.target), (0.0, 1));
}

#[test]
fn a_pointer_turn_needs_book_flip_and_a_book_layout() {
    let mut viewer = PdfViewer::open(doc());
    viewer.set_mode(PageMode::Dual);
    assert!(
        viewer
            .begin_drag(
                Grab::Corner(Direction::Down),
                RIGHT_BOTTOM.0,
                RIGHT_BOTTOM.1,
                0.0
            )
            .is_none(),
        "the default curl effect does not drag"
    );
    viewer.set_flip(FlipEffect::Book);
    viewer.set_mode(PageMode::Continuous);
    assert!(
        viewer
            .begin_drag(
                Grab::Corner(Direction::Down),
                RIGHT_BOTTOM.0,
                RIGHT_BOTTOM.1,
                0.0
            )
            .is_none()
    );
}

#[test]
fn reduced_motion_ends_a_released_turn_at_once() {
    let mut viewer = book_viewer();
    viewer.set_reduced_motion(true);
    viewer.begin_drag(
        Grab::Corner(Direction::Down),
        RIGHT_BOTTOM.0,
        RIGHT_BOTTOM.1,
        0.0,
    );
    viewer.update_drag(500.0, 780.0, 10.0);
    assert_eq!(viewer.release(500.0, 780.0, 10.0), Some(true));
    assert_eq!(viewer.current(), 2);
    assert!(viewer.turn_drag().is_none());
}

#[test]
fn a_notebook_drag_slides_the_pages_by_the_same_distance_and_tiles_them() {
    let mut viewer = PdfViewer::open(doc());
    viewer.set_mode(PageMode::Notebook);
    assert_eq!(
        viewer.turn_pointer(
            Pointer::Down {
                id: 1,
                x: 300.0,
                y: 400.0
            },
            0.0
        ),
        TurnEvent::NotHandled,
        "a down alone is not a turn"
    );
    assert_eq!(
        viewer.turn_pointer(
            Pointer::Move {
                id: 1,
                x: 300.0,
                y: 300.0
            },
            10.0
        ),
        TurnEvent::Started
    );
    let drag = viewer.notebook_drag().unwrap();
    assert_eq!((drag.direction, drag.target), (Direction::Up, 1));
    let Some(FlipFrame::Notebook {
        outgoing_y,
        incoming_y,
    }) = viewer.flip_frame(612.0)
    else {
        panic!("a notebook drag gives a notebook frame");
    };
    assert!(
        (outgoing_y + 100.0).abs() < 1e-9,
        "100 px of travel out of 792"
    );
    assert!((incoming_y - 692.0).abs() < 1e-9);
    assert!(
        (incoming_y - outgoing_y - 792.0).abs() < 1e-9,
        "the pages tile"
    );

    assert_eq!(
        viewer.turn_pointer(Pointer::Up { id: 1 }, 1000.0),
        TurnEvent::Released { completes: false },
        "a slow pull of 13% cancels"
    );
    assert!(viewer.advance_turn(1000.0));
    assert_eq!(viewer.current(), 0);

    viewer.turn_pointer(
        Pointer::Down {
            id: 2,
            x: 300.0,
            y: 400.0,
        },
        2000.0,
    );
    viewer.turn_pointer(
        Pointer::Move {
            id: 2,
            x: 300.0,
            y: 300.0,
        },
        2010.0,
    );
    viewer.turn_pointer(
        Pointer::Move {
            id: 2,
            x: 300.0,
            y: -200.0,
        },
        2020.0,
    );
    assert_eq!(
        viewer.turn_pointer(Pointer::Up { id: 2 }, 2020.0),
        TurnEvent::Released { completes: true }
    );
    assert!(viewer.advance_turn(3000.0));
    assert_eq!(viewer.current(), 1);
}

#[test]
fn a_divider_page_is_blank_in_the_view_and_in_its_render() {
    use penoos_ui_pdf_viewer::PageKind;
    let mut viewer = PdfViewer::open_bytes(
        build_pdf(&[(100, 100, 0), (100, 100, 0)], 0),
        Limits::default(),
    )
    .unwrap();
    assert!(viewer.set_page_kind(1, PageKind::Divider));
    viewer.set_mode(PageMode::SingleVertical);
    viewer.go(1);
    assert!(
        viewer.visible().iter().all(|page| page.blank),
        "a divider page is blank in the view"
    );
    let divider = viewer.render_visible(&Limits::default()).unwrap();
    let (_, image) = &divider[0];
    assert!(
        image
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .all(|px| *px == [255, 255, 255, 255]),
        "the divider renders white"
    );

    viewer.go(0);
    assert!(
        viewer.visible().iter().all(|page| !page.blank),
        "content pages are not blank"
    );
    let content = viewer.render_visible(&Limits::default()).unwrap();
    let (_, image) = &content[0];
    assert!(
        image
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px[2] > 200 && px[0] < 50),
        "the content page keeps its blue rectangle"
    );
}

#[test]
fn horizontal_visible_range_is_a_window_along_x() {
    let bytes = build_pdf(&[(100, 100, 0); 50], 0);
    let mut viewer = PdfViewer::open_bytes(bytes, Limits::default()).unwrap();
    viewer.set_mode(PageMode::ContinuousHorizontal);
    viewer.scroll_to_x(0.0, 300.0);
    assert_eq!(
        viewer.visible_range_x(0.0, 300.0),
        0..3,
        "pages 0 to 2 cross the 300 wide view, and the other 47 are skipped"
    );
    assert_eq!(viewer.visible_range_x(-50.0, 100.0), 0..1);
    assert_eq!(viewer.visible_range_x(0.0, 0.0), 0..0);
    assert_eq!(viewer.visible_range_x(0.0, f64::NAN), 0..0);
    let mut fresh =
        PdfViewer::open_bytes(build_pdf(&[(100, 100, 0); 50], 0), Limits::default()).unwrap();
    fresh.set_mode(PageMode::ContinuousHorizontal);
    assert_eq!(fresh.visible_range_x(1000.0, 300.0), 10..13);

    viewer.scroll_to_x(1000.0, 300.0);
    assert_eq!(
        viewer.visible_range_x(0.0, 300.0),
        10..13,
        "after the scroll, pages 10 to 12 are under the view"
    );
    viewer.scroll_to_x(f64::NAN, 300.0);
    assert_eq!(viewer.visible_range_x(0.0, 300.0), 10..13, "NaN is ignored");
}

#[test]
fn horizontal_render_and_window_follow_the_scroll_range() {
    let limits = Limits::default();
    let bytes = build_pdf(&[(100, 100, 0); 50], 0);
    let mut viewer = PdfViewer::open_bytes(bytes, limits).unwrap();
    viewer.set_mode(PageMode::ContinuousHorizontal);
    viewer.set_prefetch_window(PrefetchWindow {
        before: 1,
        after: 2,
    });
    viewer.scroll_to_x(0.0, 300.0);
    assert_eq!(viewer.window_pages(), 0..5, "view 0..3 plus 2 pages after");

    let images = viewer.render_visible(&limits).unwrap();
    let pages: Vec<usize> = images.iter().map(|(page, _)| *page).collect();
    assert_eq!(pages, [0, 1, 2], "only the pages in view are rasterized");

    viewer.scroll_to_x(1000.0, 300.0);
    assert_eq!(
        viewer.window_pages(),
        9..15,
        "view 10..13 plus 1 before and 2 after"
    );
    let images = viewer.render_visible(&limits).unwrap();
    let pages: Vec<usize> = images.iter().map(|(page, _)| *page).collect();
    assert_eq!(pages, [10, 11, 12]);
    assert!(viewer.window_pages().len() < 50, "the window stays bounded");
}
