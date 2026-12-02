//! Helpers for the Stage D integration tests: small PDF files built in memory from object bodies.

#![allow(dead_code)]

/// A classic PDF whose object `i + 1` is `bodies[i]`. The xref table is correct, and the trailer's
/// `/Root` is object 1.
pub fn pdf(bodies: &[Vec<u8>]) -> Vec<u8> {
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

/// An object body from text.
pub fn obj(text: &str) -> Vec<u8> {
    text.as_bytes().to_vec()
}

/// A stream object body: its dictionary entries, `/Length`, and the data.
pub fn stream(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

/// A one-page PDF. Object 1 is the catalog with `catalog_extra` added, object 2 the page tree,
/// object 3 the page with `page_extra` added, object 4 the content stream, and `extra` continues
/// from object 5.
pub fn one_page(
    catalog_extra: &str,
    page_extra: &str,
    content: &[u8],
    extra: Vec<Vec<u8>>,
) -> Vec<u8> {
    let mut bodies = vec![
        obj(&format!(
            "<< /Type /Catalog /Pages 2 0 R {catalog_extra} >>"
        )),
        obj("<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
        obj(&format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R {page_extra} >>"
        )),
        stream("", content),
    ];
    bodies.extend(extra);
    pdf(&bodies)
}
