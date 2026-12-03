//! Range reads of streamed files. A render reads the byte ranges of its page. A range that a render
//! needs and does not have is an error, never a blank page.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_pdf_core::{Document, Limits, LoadedRanges, PdfError};
use penoos_ui_pdf_render::render_page;
use penoos_ui_pdf_viewer::{PageSource, PdfViewer};

const MIB: usize = 1024 * 1024;

/// Serves ranges of an in-memory file and counts the bytes it returns.
struct Source {
    data: Vec<u8>,
    bytes: Rc<Cell<u64>>,
}

impl PageSource for Source {
    fn read_range(&self, offset: u64, len: usize) -> Result<Vec<u8>, PdfError> {
        self.bytes.set(self.bytes.get() + len as u64);
        let start = offset as usize;
        self.data
            .get(start..start + len)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| PdfError::Invalid(format!("range {offset}+{len} is past the end")))
    }
}

fn source(data: Vec<u8>) -> (Source, Rc<Cell<u64>>) {
    let bytes = Rc::new(Cell::new(0));
    (
        Source {
            data,
            bytes: Rc::clone(&bytes),
        },
        bytes,
    )
}

fn stream_object(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|at| at + from)
}

/// A classic file. Object `i + 1` is `bodies[i]`, with a cross-reference table and a trailer.
fn classic_file(bodies: &[Vec<u8>]) -> Vec<u8> {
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

/// A one-page file of about two mebibytes. Megabyte padding streams sit before and after the page
/// tree, the page and its content, so a render reads a small part of the file.
fn padded_file() -> Vec<u8> {
    let padding = vec![b'.'; MIB];
    classic_file(&[
        b"<< /Type /Catalog /Pages 3 0 R >>".to_vec(),
        stream_object("", &padding),
        b"<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 3 0 R /MediaBox [0 0 612 792] /Contents 5 0 R >>".to_vec(),
        stream_object("", b"0 0 1 rg 10 10 200 200 re f"),
        stream_object("", &padding),
    ])
}

/// A one-page file whose catalog, page tree and page are packed in an object stream (object 4).
/// The object stream lies after a megabyte of padding. Object 7 is the cross-reference stream.
fn object_stream_file() -> Vec<u8> {
    let packed = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 5 0 R >>",
    ];
    let mut header = String::new();
    let mut values = String::new();
    for (i, text) in packed.iter().enumerate() {
        header.push_str(&format!("{} {} ", i + 1, values.len()));
        values.push_str(text);
        values.push('\n');
    }
    let objstm = format!("{header}{values}");
    let objstm_entries = format!("/Type /ObjStm /N 3 /First {}", header.len());

    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    let objects = [
        (6, stream_object("", &vec![b'.'; MIB])),
        (4, stream_object(&objstm_entries, objstm.as_bytes())),
        (5, stream_object("", b"0 0 1 rg 10 10 200 200 re f")),
    ];
    for (num, body) in &objects {
        offsets.push(out.len());
        out.extend(format!("{num} 0 obj\n").as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }

    // Rows of `/W [1 4 2]` for objects 0 to 7: type, second field, third field.
    let row = |kind: u8, field: u32, index: u16| {
        let mut bytes = [0u8; 7];
        bytes[0] = kind;
        bytes[1..5].copy_from_slice(&field.to_be_bytes());
        bytes[5..7].copy_from_slice(&index.to_be_bytes());
        bytes
    };
    let xref = out.len() as u32;
    let rows = [
        row(0, 0, u16::MAX),
        row(2, 4, 0),
        row(2, 4, 1),
        row(2, 4, 2),
        row(1, offsets[1] as u32, 0),
        row(1, offsets[2] as u32, 0),
        row(1, offsets[0] as u32, 0),
        row(1, xref, 0),
    ];
    let data = rows.concat();
    out.extend(
        format!(
            "7 0 obj\n<< /Type /XRef /Size 8 /W [1 4 2] /Root 1 0 R /Length {} >>\nstream\n",
            data.len()
        )
        .as_bytes(),
    );
    out.extend_from_slice(&data);
    out.extend_from_slice(b"\nendstream\nendobj\n");
    out.extend(format!("startxref\n{xref}\n%%EOF\n").as_bytes());
    out
}

/// A one-page file whose resources are an indirect dictionary (object 4) that names an image
/// XObject (object 7). The image lies after a megabyte of padding, and another megabyte follows it.
fn image_file() -> Vec<u8> {
    classic_file(&[
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources 4 0 R /Contents 5 0 R >>"
            .to_vec(),
        b"<< /XObject << /Im1 7 0 R >> >>".to_vec(),
        stream_object("", b"q 200 0 0 200 10 10 cm /Im1 Do Q"),
        stream_object("", &vec![b'.'; MIB]),
        stream_object(
            "/Type /XObject /Subtype /Image /Width 2 /Height 2 /BitsPerComponent 8 /ColorSpace /DeviceRGB",
            &[255, 0, 0].repeat(4),
        ),
        stream_object("", &vec![b'.'; MIB]),
    ])
}

#[test]
fn a_render_of_one_page_reads_under_a_quarter_of_a_padded_file() {
    let bytes = padded_file();
    let size = bytes.len() as u64;
    let limits = Limits::default();
    let (source, read) = source(bytes);
    let viewer = PdfViewer::open_streamed(source, size, limits).unwrap();
    viewer.render_page_cached(0, &limits).unwrap();
    let stats = viewer.range_stats();
    assert!(stats.bytes_read < size / 4, "{stats:?} of {size} bytes");
    assert_eq!(stats.bytes_read, read.get(), "every byte counted was read");
}

#[test]
fn a_render_without_its_content_stream_is_an_error_not_a_blank_page() {
    let bytes = padded_file();
    let limits = Limits::default();
    let start = find(&bytes, b"5 0 obj", 0).unwrap();
    let end = find(&bytes, b"endobj", start).unwrap() + b"endobj".len();
    let mut loaded = LoadedRanges::new();
    loaded.insert(0, start as u64);
    loaded.insert(end as u64, (bytes.len() - end) as u64);

    let doc = Document::open_sparse(&bytes, &loaded, limits).unwrap();
    let err = render_page(&doc, 0, 1.0, &limits).unwrap_err();
    assert!(
        matches!(&err, PdfError::Invalid(m) if m.starts_with("range not loaded")),
        "{err:?}"
    );
    assert!(
        doc.missing_ranges()
            .iter()
            .any(|range| range.contains(&(start as u64)))
    );

    loaded.insert(start as u64, (end - start) as u64);
    let doc = Document::open_sparse(&bytes, &loaded, limits).unwrap();
    assert!(render_page(&doc, 0, 1.0, &limits).is_ok());
    assert!(doc.missing_ranges().is_empty());
}

#[test]
fn a_page_in_an_object_stream_renders_like_the_whole_file() {
    let bytes = object_stream_file();
    let size = bytes.len() as u64;
    let limits = Limits::default();
    let plain = PdfViewer::open_bytes(bytes.clone(), limits).unwrap();
    let (source, _) = source(bytes);
    let streamed = PdfViewer::open_streamed(source, size, limits).unwrap();
    assert_eq!(streamed.document().pages.len(), 1);

    let from_stream = streamed.render_page_cached(0, &limits).unwrap();
    let from_file = plain.render_page_cached(0, &limits).unwrap();
    assert_eq!(*from_stream, *from_file);
    assert!(
        from_file.pixels.chunks(4).any(|px| px[..3] == [0, 0, 255]),
        "the blue rectangle is drawn"
    );
    assert!(streamed.range_stats().bytes_read < size / 4);
}

#[test]
fn an_image_named_by_indirect_resources_renders_like_the_whole_file() {
    let bytes = image_file();
    let size = bytes.len() as u64;
    let limits = Limits::default();
    let plain = PdfViewer::open_bytes(bytes.clone(), limits).unwrap();
    let (source, _) = source(bytes);
    let streamed = PdfViewer::open_streamed(source, size, limits).unwrap();

    let from_stream = streamed.render_page_cached(0, &limits).unwrap();
    let from_file = plain.render_page_cached(0, &limits).unwrap();
    assert_eq!(*from_stream, *from_file);
    assert!(
        from_file.pixels.chunks(4).any(|px| px[..3] == [255, 0, 0]),
        "the image is drawn"
    );
    assert!(streamed.range_stats().bytes_read < size / 4);
}
