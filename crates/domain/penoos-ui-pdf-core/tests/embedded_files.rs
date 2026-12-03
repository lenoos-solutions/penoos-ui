//! Embedded files: the name tree and file attachment annotations, with bounded reads of their bytes.

mod common;

use common::{obj, one_page, stream};
use penoos_ui_pdf_core::{Attachment, Document, Limits, PdfError};

/// A page with one file in the name tree (`a.txt`, with a `/Size`) and one file attached by a
/// `FileAttachment` annotation whose stream is ASCIIHex-encoded.
fn attached_pdf() -> Vec<u8> {
    one_page(
        "/Names << /EmbeddedFiles << /Names [(a.txt) 5 0 R] >> >>",
        "/Annots [7 0 R]",
        b"",
        vec![
            obj("<< /Type /Filespec /F (a.txt) /UF (a.txt) /Desc (Notes) /EF << /F 6 0 R >> >>"),
            stream(
                "/Type /EmbeddedFile /Subtype /text#2Fplain /Params << /Size 11 >>",
                b"hello world",
            ),
            obj(
                "<< /Type /Annot /Subtype /FileAttachment /Rect [10 10 20 20] /FS 8 0 R /Contents (Pinned) >>",
            ),
            obj("<< /Type /Filespec /F (data.hex) /EF << /F 9 0 R >> >>"),
            stream("/Filter /ASCIIHexDecode", b"4849>"),
        ],
    )
}

fn attachment(
    name: &str,
    description: Option<&str>,
    size: Option<u64>,
    mime: Option<&str>,
) -> Attachment {
    Attachment {
        name: name.to_owned(),
        description: description.map(str::to_owned),
        size,
        mime: mime.map(str::to_owned),
    }
}

#[test]
fn name_tree_and_annotation_attachments_are_listed_with_their_metadata() {
    let bytes = attached_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    assert_eq!(
        doc.attachments(),
        vec![
            attachment("a.txt", Some("Notes"), Some(11), Some("text/plain")),
            attachment("data.hex", Some("Pinned"), None, None),
        ]
    );
}

#[test]
fn attachment_bytes_are_decoded_from_their_streams() {
    let bytes = attached_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    assert_eq!(doc.attachment_bytes(0).unwrap(), b"hello world");
    assert_eq!(doc.attachment_bytes(1).unwrap(), b"HI");
    assert!(matches!(doc.attachment_bytes(2), Err(PdfError::Invalid(_))));
}

#[test]
fn attachments_over_the_configured_limit_are_refused() {
    let bytes = attached_pdf();
    // The first file declares 11 bytes, which is over a 5-byte limit.
    let small = Limits {
        max_attachment_bytes: 5,
        ..Limits::default()
    };
    let doc = Document::open(&bytes, small).unwrap();
    assert!(matches!(doc.attachment_bytes(0), Err(PdfError::Limit(_))));
    // The second file is 5 bytes of encoded data, which fits, and decodes to 2 bytes.
    assert_eq!(doc.attachment_bytes(1).unwrap(), b"HI");

    let tighter = Limits {
        max_attachment_bytes: 4,
        ..Limits::default()
    };
    let doc = Document::open(&bytes, tighter).unwrap();
    assert!(matches!(doc.attachment_bytes(1), Err(PdfError::Limit(_))));
}
