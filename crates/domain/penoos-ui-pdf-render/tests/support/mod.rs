//! Builds one-page PDF files in memory for the render tests.

use penoos_ui_pdf_core::{DisplayList, Document, Limits, display_list};

/// A stream object body: its dictionary entries, `/Length`, and the data.
fn stream_body(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

/// A classic PDF whose object `i + 1` is `bodies[i]`, with an xref table and a trailer whose
/// `/Root` is object 1.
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

/// Bytes of a one-page PDF with `content`, a `/MediaBox` given as `media_box` (for example
/// `"[0 0 20 10]"`) and `/Rotate` `rotate`, with no resources.
#[allow(dead_code)]
pub fn one_page_pdf(content: &str, media_box: &str, rotate: i64) -> Vec<u8> {
    let bodies = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox {media_box} >>").into_bytes(),
        format!(
            "<< /Type /Page /Parent 2 0 R /Rotate {rotate} /Resources << >> /Contents 4 0 R >>"
        )
        .into_bytes(),
        stream_body("", content.as_bytes()),
    ];
    pdf(&bodies)
}

/// Bytes of a one-page PDF, 100 by 100 points, with `content` and `font` as resource `/F1`. An
/// embedded `program` is object 7 and its descriptor object 6, so `font` can refer to `6 0 R`.
#[allow(dead_code)]
pub fn one_page_pdf_with_font(content: &str, font: &str, program: Option<&[u8]>) -> Vec<u8> {
    let mut bodies = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 100 100] >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>"
            .to_vec(),
        stream_body("", content.as_bytes()),
        font.as_bytes().to_vec(),
    ];
    if let Some(program) = program {
        bodies.push(
            b"<< /Type /FontDescriptor /FontName /Square /Flags 32 /FontFile2 7 0 R >>".to_vec(),
        );
        bodies.push(stream_body("", program));
    }
    pdf(&bodies)
}

/// Bytes of a one-page PDF, 20 by 20 points, with `content` and an image XObject `/Im1` (object
/// 5). `image` is the stream dictionary entries and `data` the stream data.
#[allow(dead_code)]
pub fn one_page_pdf_with_image(content: &str, image: &str, data: &[u8]) -> Vec<u8> {
    let bodies = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 20 20] >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /Resources << /XObject << /Im1 5 0 R >> >> /Contents 4 0 R >>"
            .to_vec(),
        stream_body("", content.as_bytes()),
        stream_body(image, data),
    ];
    pdf(&bodies)
}

/// The display list of a one-page PDF whose content is `content`.
#[allow(dead_code)]
///
/// Resources: `/F1` is Helvetica (object 5) and `/Im0` is a 1 x 1 grey image (object 6).
pub fn display_list_of(content: &str) -> DisplayList {
    let bodies = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 612 792] >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 5 0 R >> /XObject << /Im0 6 0 R >> >> /Contents 4 0 R >>".to_vec(),
        stream_body("", content.as_bytes()),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
        stream_body(
            "/Type /XObject /Subtype /Image /Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceGray",
            &[0],
        ),
    ];
    let bytes = pdf(&bodies);
    let limits = Limits::default();
    let doc = Document::open(&bytes, limits).expect("test PDF opens");
    display_list(&doc, 0, &limits).expect("test PDF has a display list")
}
