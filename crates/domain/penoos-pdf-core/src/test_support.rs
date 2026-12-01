//! Test-only helpers that build small PDF files in memory.

/// A stream object body: its dictionary entries, `/Length`, and the data.
pub(crate) fn stream_body(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

/// A classic PDF whose object `i + 1` is `bodies[i]`, with an xref table and a trailer whose
/// `/Root` is object 1.
pub(crate) fn pdf(bodies: &[Vec<u8>]) -> Vec<u8> {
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

/// A one-page PDF. Object 3 is the page, object 4 holds `content`, and `extra` continues from
/// object 5, so a font or XObject in `resources` can refer to `5 0 R` and up.
pub(crate) fn page_pdf(content: &[u8], resources: &str, extra: &[Vec<u8>]) -> Vec<u8> {
    let mut bodies = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 612 792] >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /Resources {resources} /Contents 4 0 R >>")
            .into_bytes(),
        stream_body("", content),
    ];
    bodies.extend(extra.iter().cloned());
    pdf(&bodies)
}
