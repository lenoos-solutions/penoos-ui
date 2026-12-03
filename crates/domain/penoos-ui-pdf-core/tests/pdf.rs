//! PDF parser tests: limits, object counts, text extraction, search, links, attachments and signatures.

use penoos_ui_pdf_core::{Limits, PdfDocument, PdfError};

fn pdf(pages: &str) -> Vec<u8> {
    format!("%PDF-1.7\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n2 0 obj\n<< /Type /Pages /Kids [] /Count 1 >>\nendobj\n{pages}\n%%EOF\n").into_bytes()
}

#[test]
fn parses_a_header_and_pages_with_text() {
    let page = "3 0 obj\n<< /Type /Page /MediaBox [0 0 612 792] /Contents 4 0 R >>\nstream\nBT (Hello) Tj (world) Tj ET\nendstream\nendobj\n";
    let doc = PdfDocument::parse(&pdf(page), Limits::default()).unwrap();
    assert_eq!(doc.version, (1, 7));
    assert_eq!(doc.pages.len(), 1);
    assert_eq!(
        (doc.pages[0].width as i32, doc.pages[0].height as i32),
        (612, 792)
    );
    assert_eq!(doc.pages[0].text, "Hello world");
}

#[test]
fn text_search_reports_page_and_byte_offsets() {
    let page = "3 0 obj\n<< /Type /Page /Contents 4 0 R >>\nstream\nBT (Hello PDF search PDF) Tj ET\nendstream\nendobj\n";
    let doc = PdfDocument::parse(&pdf(page), Limits::default()).unwrap();
    let hits = doc.search("PDF");
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].page, 0);
    assert!(hits[0].start < hits[1].start);
    assert!(doc.search("not present").is_empty());
    assert!(doc.search("").is_empty());
}

#[test]
fn links_annotations_attachments_signatures_and_outline_are_read() {
    let data = "%PDF-1.6\n1 0 obj\n<< /Type /Catalog /Outlines 2 0 R >>\nendobj\n2 0 obj\n<< /Title (Chapter One) /Subtype /Link /URI (https://example.com) /EmbeddedFile /Contents (Review) /Subtype /Text /FT /Sig /T (Signer) /ByteRange [0 1 2 3] >>\nendobj\n%%EOF\n".to_string();
    let doc = PdfDocument::parse(data.as_bytes(), Limits::default()).unwrap();
    assert_eq!(doc.outline, ["Chapter One"]);
    assert_eq!(doc.links.len(), 1);
    assert_eq!(doc.links[0].target, "https://example.com");
    assert!(doc.annotations.iter().any(|a| a.subtype == "Text"));
    assert!(
        doc.attachments
            .iter()
            .any(|a| a.name == "attachment" || a.name == "Chapter One")
    );
    assert!(
        doc.signatures
            .iter()
            .any(|s| s.name == "Signer" && s.has_byte_range)
    );
}

#[test]
fn rejects_short_files_wrong_headers_and_oversized_files() {
    assert!(matches!(
        PdfDocument::parse(b"x", Limits::default()),
        Err(PdfError::Invalid(_))
    ));
    assert!(matches!(
        PdfDocument::parse(b"not a pdf\n", Limits::default()),
        Err(PdfError::Invalid(_))
    ));
    let bytes = vec![b'x'; 100];
    assert!(matches!(
        PdfDocument::parse(
            &bytes,
            Limits {
                max_bytes: 10,
                ..Limits::default()
            }
        ),
        Err(PdfError::Limit(_))
    ));
}

#[test]
fn rejects_an_object_over_the_stream_limit() {
    let mut pdf = b"%PDF-1.7\n1 0 obj\n<< ".to_vec();
    pdf.extend(std::iter::repeat_n(b'x', 200));
    pdf.extend(b" >>\nendobj\n");
    let limits = Limits {
        max_stream_bytes: 100,
        ..Limits::default()
    };
    assert!(matches!(
        PdfDocument::parse(&pdf, limits),
        Err(PdfError::Limit(_))
    ));
}

#[test]
fn malformed_input_never_panics_and_page_limit_is_enforced() {
    for bytes in [
        b"%PDF-1.7\n<< /Type /Page".as_slice(),
        b"%PDF-1.7\n1 0 obj\n<< /MediaBox [x y z] >>\nendobj".as_slice(),
        b"%PDF-1.7\n".as_slice(),
    ] {
        let _ = PdfDocument::parse(bytes, Limits::default());
    }
    let mut data = b"%PDF-1.7\n".to_vec();
    for i in 1..=20 {
        data.extend(format!("{i} 0 obj\n<< /Type /Page >>\nendobj\n").as_bytes());
    }
    assert!(matches!(
        PdfDocument::parse(
            &data,
            Limits {
                max_pages: 5,
                ..Limits::default()
            }
        ),
        Err(PdfError::Limit(_))
    ));
}

#[test]
fn search_is_case_insensitive_and_utf8_offsets_are_roughly_bounded() {
    let page = "3 0 obj\n<< /Type /Page >>\nstream\nBT (CAFÉ cafÉ) Tj ET\nendstream\nendobj\n";
    let doc = PdfDocument::parse(&pdf(page), Limits::default()).unwrap();
    let hits = doc.search("caf");
    assert_eq!(hits.len(), 2);
    assert!(doc.text_len() <= 4096);
}

#[test]
fn signing_requests_reserve_byte_ranges_and_reject_empty_documents() {
    use penoos_ui_pdf_core::{SigningPlan, SigningRequest};
    let request = SigningRequest::new("signature-1", "I reviewed this PDF");
    let plan = SigningPlan::reserve(1000, request.clone()).unwrap();
    assert_eq!(plan.request, request);
    assert_eq!(plan.ranges, [(0, 1000), (1000, 1000)]);
    assert!(SigningPlan::reserve(0, request).is_err());
}
