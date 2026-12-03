//! Stage D viewer state: layer visibility in rendering, attachments, field writes, and notebook
//! pages, on inline-built PDF files.

use penoos_ui_pdf_core::{Limits, PdfError};
use penoos_ui_pdf_render::RasterImage;
use penoos_ui_pdf_viewer::{Attachment, Layer, NoteColumn, PageMode, PdfViewer};

/// A classic PDF whose object `i + 1` is `bodies[i]`, with the trailer's `/Root` at object 1.
fn pdf(bodies: &[Vec<u8>]) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in bodies.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", bodies.len() + 1).as_bytes());
    for offset in offsets {
        out.extend(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            bodies.len() + 1
        )
        .as_bytes(),
    );
    out
}

fn stream(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

/// A one-page PDF (US Letter) with `catalog_extra` in the catalog, `page_extra` in the page, and
/// `content` as the page's stream. Objects from 5 on are `extra`.
fn one_page(catalog_extra: &str, page_extra: &str, content: &[u8], extra: Vec<Vec<u8>>) -> Vec<u8> {
    let mut bodies = vec![
        format!("<< /Type /Catalog /Pages 2 0 R {catalog_extra} >>").into_bytes(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R {page_extra} >>"
        )
        .into_bytes(),
        stream("", content),
    ];
    bodies.extend(extra);
    pdf(&bodies)
}

/// The RGBA value at device pixel `(x, y)` of a rendered page.
fn pixel(image: &RasterImage, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * image.width + x) * 4) as usize;
    [
        image.pixels[at],
        image.pixels[at + 1],
        image.pixels[at + 2],
        image.pixels[at + 3],
    ]
}

#[test]
fn a_hidden_layer_is_not_rendered_until_it_is_shown() {
    let content = b"/OC /Hidden BDC 1 0 0 rg 100 100 200 200 re f EMC\n0 0 1 rg 0 0 50 50 re f";
    let bytes = one_page(
        "/OCProperties << /OCGs [5 0 R] /D << /OFF [5 0 R] >> >>",
        "/Resources << /Properties << /Hidden 5 0 R >> >>",
        content,
        vec![b"<< /Type /OCG /Name (Hidden) >>".to_vec()],
    );
    let mut viewer = PdfViewer::open_bytes(bytes, Limits::default()).unwrap();
    viewer.set_mode(PageMode::SingleVertical);
    assert_eq!(
        viewer.layers(),
        vec![Layer {
            name: "Hidden".to_owned(),
            visible: false,
        }]
    );

    // Device y is the page height minus the user y: the red square is at y 492..692.
    let hidden = viewer.render_visible(&Limits::default()).unwrap();
    assert_eq!(pixel(&hidden[0].1, 200, 592), [255, 255, 255, 255]);
    assert_eq!(pixel(&hidden[0].1, 25, 767), [0, 0, 255, 255]);

    viewer.set_layer_visible(0, true).unwrap();
    assert!(viewer.layers()[0].visible);
    let shown = viewer.render_visible(&Limits::default()).unwrap();
    assert_eq!(pixel(&shown[0].1, 200, 592), [255, 0, 0, 255]);

    assert!(matches!(
        viewer.set_layer_visible(1, true),
        Err(PdfError::Invalid(_))
    ));
}

#[test]
fn attachments_are_listed_and_their_bytes_come_from_the_file() {
    let bytes = one_page(
        "/Names << /EmbeddedFiles << /Names [(note.txt) 5 0 R] >> >>",
        "",
        b"",
        vec![
            b"<< /Type /Filespec /F (note.txt) /Desc (Meeting) /EF << /F 6 0 R >> >>".to_vec(),
            stream("/Subtype /text#2Fplain /Params << /Size 5 >>", b"hello"),
        ],
    );
    let viewer = PdfViewer::open_bytes(bytes, Limits::default()).unwrap();
    assert_eq!(
        viewer.attachments(),
        vec![Attachment {
            name: "note.txt".to_owned(),
            description: Some("Meeting".to_owned()),
            size: Some(5),
            mime: Some("text/plain".to_owned()),
        }]
    );
    assert_eq!(viewer.attachment_bytes(0).unwrap(), b"hello");
    assert!(matches!(
        viewer.attachment_bytes(1),
        Err(PdfError::Invalid(_))
    ));
}

#[test]
fn a_field_value_is_saved_as_an_incremental_update_and_the_viewer_keeps_its_bytes() {
    let bytes = one_page(
        "/AcroForm << /Fields [5 0 R] >>",
        "",
        b"",
        vec![b"<< /FT /Tx /T (name) /V (old) >>".to_vec()],
    );
    let viewer = PdfViewer::open_bytes(bytes.clone(), Limits::default()).unwrap();
    let saved = viewer.set_field_value("name", "Ana").unwrap();
    assert!(saved.starts_with(&bytes));
    let reopened = PdfViewer::open_bytes(saved, Limits::default()).unwrap();
    assert_eq!(reopened.fields()[0].value, "Ana");
    assert_eq!(viewer.fields()[0].value, "old");
}

#[test]
fn notebook_pages_place_text_lines_and_notes_in_two_columns() {
    let content =
        b"BT /F1 12 Tf 72 700 Td (First line) Tj ET\nBT /F1 12 Tf 72 680 Td (Second line) Tj ET";
    let bytes = one_page(
        "",
        "/Resources << /Font << /F1 5 0 R >> >> /Annots [6 0 R]",
        content,
        vec![
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
            b"<< /Type /Annot /Subtype /Text /Rect [300 695 314 709] /Contents (Remember this) >>"
                .to_vec(),
        ],
    );
    let viewer = PdfViewer::open_bytes(bytes, Limits::default()).unwrap();
    let regions = viewer.notebook_pages(0);
    assert_eq!(regions.len(), 3);
    assert_eq!(regions[0].text, "First line");
    assert_eq!(regions[1].text, "Second line");
    assert_eq!(regions[2].column, NoteColumn::Notes);
    assert_eq!(regions[2].text, "Remember this");
    assert!(viewer.notebook_pages(5).is_empty());
}
