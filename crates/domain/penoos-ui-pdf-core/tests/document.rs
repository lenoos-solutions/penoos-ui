//! `Document` tests: cross-reference forms, object streams, repair mode, reference guards, stream
//! decoding, and no-panic checks over truncated and pseudo-random input. All PDFs are inline.

use penoos_ui_pdf_core::{Document, Limits, ObjRef, Object, PdfDocument, PdfError};

/// Builds a classic PDF whose object `i + 1` is `bodies[i]`, with an xref table and trailer.
fn classic(bodies: &[&str], root: u32) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in bodies.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{body}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", bodies.len() + 1).as_bytes());
    for offset in offsets {
        out.extend(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root {root} 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            bodies.len() + 1
        )
        .as_bytes(),
    );
    out
}

const CATALOG: &str = "<< /Type /Catalog /Pages 2 0 R >>";
const PAGES: &str = "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 300 400] /Rotate 90 /Resources << /ProcSet [/PDF] >> >>";
const PAGE: &str = "<< /Type /Page /Parent 2 0 R >>";

/// The offset written after the last `startxref` keyword.
fn last_startxref(pdf: &[u8]) -> usize {
    let at = pdf
        .windows(9)
        .rposition(|w| w == b"startxref")
        .expect("startxref");
    let digits: String = pdf[at + 9..]
        .iter()
        .skip_while(|b| b.is_ascii_whitespace())
        .take_while(|b| b.is_ascii_digit())
        .map(|&b| b as char)
        .collect();
    digits.parse().expect("offset")
}

/// A zlib stream made of one stored (uncompressed) DEFLATE block.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    assert!(data.len() <= 0xffff);
    let len = data.len() as u16;
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + u32::from(x)) % 65_521;
        b = (b + a) % 65_521;
    }
    let mut out = vec![0x78, 0x01, 0x01];
    out.extend(len.to_le_bytes());
    out.extend((!len).to_le_bytes());
    out.extend(data);
    out.extend(((b << 16) | a).to_be_bytes());
    out
}

/// PNG Up-filter encoding of rows of `row_len` bytes, as a PNG predictor 12 stream expects.
fn png_up(rows: &[u8], row_len: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut prev = vec![0u8; row_len];
    for row in rows.chunks(row_len) {
        out.push(2);
        for (i, &byte) in row.iter().enumerate() {
            out.push(byte.wrapping_sub(prev[i]));
        }
        prev = row.to_vec();
    }
    out
}

/// A cross-reference stream row: type, 4-byte field, 2-byte field.
fn xref_row(kind: u8, field: u32, generation: u16) -> [u8; 7] {
    let f = field.to_be_bytes();
    let g = generation.to_be_bytes();
    [kind, f[0], f[1], f[2], f[3], g[0], g[1]]
}

#[test]
fn classic_xref_document_reads_pages_and_inherited_attributes() {
    let pdf = classic(&[CATALOG, PAGES, PAGE], 1);
    let doc = Document::open(&pdf, Limits::default()).unwrap();
    assert_eq!(doc.version(), (1, 7));
    assert!(!doc.was_repaired());
    assert!(doc.trailer().name_is("Type", "Catalog") || doc.trailer().get("Root").is_some());
    assert_eq!(doc.page_count().unwrap(), 1);
    let page = doc.page(0).unwrap();
    assert_eq!(page.media_box, [0.0, 0.0, 300.0, 400.0]);
    assert_eq!((page.width(), page.height()), (300.0, 400.0));
    assert_eq!(page.rotate, 90);
    assert!(page.resources.is_some());
    assert!(doc.page(1).is_err());
}

#[test]
fn stream_objects_decode_through_the_filter_chain() {
    // ASCIIHex then nothing else; /Length is right.
    let hex = "<< /Length 11 /Filter /ASCIIHexDecode >>\nstream\n48656C6C6F>\nendstream";
    let pdf = classic(&[CATALOG, PAGES, PAGE, hex], 1);
    let doc = Document::open(&pdf, Limits::default()).unwrap();
    let obj = doc.object(ObjRef { num: 4, r#gen: 0 }).unwrap();
    let Object::Stream(stream) = &*obj else {
        panic!("object 4 should be a stream");
    };
    assert_eq!(stream.data, b"48656C6C6F>");
    assert_eq!(doc.stream_data(stream).unwrap(), b"Hello");
}

#[test]
fn xref_stream_with_png_up_predictor_is_decoded() {
    let mut pdf = b"%PDF-1.5\n".to_vec();
    let bodies = [CATALOG, PAGES, PAGE];
    let mut offsets = [0usize; 5];
    for (i, body) in bodies.iter().enumerate() {
        offsets[i + 1] = pdf.len();
        pdf.extend(format!("{} 0 obj\n{body}\nendobj\n", i + 1).as_bytes());
    }
    offsets[4] = pdf.len();

    let mut rows = Vec::new();
    rows.extend(xref_row(0, 0, 0xffff));
    for offset in &offsets[1..=4] {
        rows.extend(xref_row(1, *offset as u32, 0));
    }
    let encoded = zlib_stored(&png_up(&rows, 7));
    pdf.extend(
        format!(
            "4 0 obj\n<< /Type /XRef /Size 5 /W [1 4 2] /Root 1 0 R /Filter /FlateDecode \
             /DecodeParms << /Predictor 12 /Columns 7 >> /Length {} >>\nstream\n",
            encoded.len()
        )
        .as_bytes(),
    );
    pdf.extend(&encoded);
    pdf.extend(format!("\nendstream\nendobj\nstartxref\n{}\n%%EOF\n", offsets[4]).as_bytes());

    let doc = Document::open(&pdf, Limits::default()).unwrap();
    assert!(!doc.was_repaired());
    assert_eq!(
        doc.trailer().get("Root"),
        Some(&Object::Ref(ObjRef { num: 1, r#gen: 0 }))
    );
    assert_eq!(doc.page(0).unwrap().media_box, [0.0, 0.0, 300.0, 400.0]);
}

#[test]
fn object_stream_objects_are_indexed_and_resolved() {
    let pages = "<< /Type /Pages /Kids [4 0 R] /Count 1 /MediaBox [0 0 595 842] >>";
    let page = "<< /Type /Page /Parent 2 0 R >>";
    let header_len = format!("2 0 4 {} ", pages.len() + 1).len();
    let body = format!("{pages}\n{page}\n");
    let objstm_text = format!("2 0 4 {} {body}", pages.len() + 1);
    assert_eq!(objstm_text.len(), header_len + body.len());

    let mut pdf = b"%PDF-1.5\n".to_vec();
    let catalog_at = pdf.len();
    pdf.extend(format!("1 0 obj\n{CATALOG}\nendobj\n").as_bytes());
    let objstm_at = pdf.len();
    pdf.extend(
        format!(
            "3 0 obj\n<< /Type /ObjStm /N 2 /First {header_len} /Length {} >>\nstream\n",
            objstm_text.len()
        )
        .as_bytes(),
    );
    pdf.extend(objstm_text.as_bytes());
    pdf.extend(b"\nendstream\nendobj\n");

    let xref_at = pdf.len();
    let mut rows = Vec::new();
    rows.extend(xref_row(0, 0, 0xffff));
    rows.extend(xref_row(1, catalog_at as u32, 0));
    rows.extend(xref_row(2, 3, 0));
    rows.extend(xref_row(1, objstm_at as u32, 0));
    rows.extend(xref_row(2, 3, 1));
    rows.extend(xref_row(1, xref_at as u32, 0));
    pdf.extend(
        format!(
            "5 0 obj\n<< /Type /XRef /Size 6 /W [1 4 2] /Root 1 0 R /Length {} >>\nstream\n",
            rows.len()
        )
        .as_bytes(),
    );
    pdf.extend(&rows);
    pdf.extend(format!("\nendstream\nendobj\nstartxref\n{xref_at}\n%%EOF\n").as_bytes());

    let doc = Document::open(&pdf, Limits::default()).unwrap();
    assert!(!doc.was_repaired());
    assert_eq!(doc.page_count().unwrap(), 1);
    let page = doc.page(0).unwrap();
    assert_eq!(page.media_box, [0.0, 0.0, 595.0, 842.0]);
    let compressed_page = doc.object(ObjRef { num: 4, r#gen: 0 }).unwrap();
    assert_eq!(type_of(&compressed_page), Some(&b"Page"[..]));
}

#[test]
fn wrong_startxref_forces_repair_mode() {
    let mut pdf = classic(&[CATALOG, PAGES, PAGE], 1);
    let at = pdf.windows(9).rposition(|w| w == b"startxref").unwrap();
    pdf.truncate(at);
    pdf.extend(b"startxref\n999999\n%%EOF\n");
    let doc = Document::open(&pdf, Limits::default()).unwrap();
    assert!(doc.was_repaired());
    assert_eq!(doc.page_count().unwrap(), 1);
    assert_eq!(doc.page(0).unwrap().media_box, [0.0, 0.0, 300.0, 400.0]);
}

#[test]
fn repair_builds_the_table_from_a_file_without_xref() {
    let pdf = format!(
        "%PDF-1.4\n1 0 obj\n{CATALOG}\nendobj\n2 0 obj\n{PAGES}\nendobj\n3 0 obj\n{PAGE}\nendobj\n\
         1 0 obj\n{CATALOG}\nendobj\n"
    );
    let doc = Document::open(pdf.as_bytes(), Limits::default()).unwrap();
    assert!(doc.was_repaired());
    assert_eq!(doc.page(0).unwrap().media_box, [0.0, 0.0, 300.0, 400.0]);
}

#[test]
fn prev_chain_lets_newer_sections_override_older_objects() {
    let mut pdf = classic(&[CATALOG, PAGES, PAGE], 1);
    let old_xref = last_startxref(&pdf);
    let object_at = pdf.len();
    pdf.extend(b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 50] >>\nendobj\n");
    let xref_at = pdf.len();
    pdf.extend(
        format!(
            "xref\n3 1\n{object_at:010} 00000 n \n\
             trailer\n<< /Size 4 /Root 1 0 R /Prev {old_xref} >>\nstartxref\n{xref_at}\n%%EOF\n"
        )
        .as_bytes(),
    );
    let doc = Document::open(&pdf, Limits::default()).unwrap();
    assert!(!doc.was_repaired());
    assert_eq!(doc.page_count().unwrap(), 1);
    assert_eq!(doc.page(0).unwrap().media_box, [0.0, 0.0, 100.0, 50.0]);
    // Object 2 exists only in the older section, so it is reached through /Prev.
    assert_eq!(
        type_of(&doc.object(ObjRef { num: 2, r#gen: 0 }).unwrap()),
        Some(&b"Pages"[..])
    );
}

#[test]
fn a_prev_loop_terminates_and_still_opens() {
    let mut pdf = classic(&[CATALOG, PAGES, PAGE], 1);
    let own = pdf.len();
    pdf.extend(
        format!(
            "xref\n0 1\n0000000000 65535 f \ntrailer\n<< /Size 4 /Root 1 0 R /Prev {own} >>\n\
             startxref\n{own}\n%%EOF\n"
        )
        .as_bytes(),
    );
    let doc = Document::open(&pdf, Limits::default()).unwrap();
    assert_eq!(doc.page_count().unwrap(), 1);
}

#[test]
fn a_length_that_refers_to_its_own_object_is_a_cycle_not_a_recursion() {
    let looped = "<< /Length 4 0 R >>\nstream\nHELLO\nendstream";
    let pdf = classic(&[CATALOG, PAGES, PAGE, looped], 1);
    let doc = Document::open(&pdf, Limits::default()).unwrap();
    let obj = doc.object(ObjRef { num: 4, r#gen: 0 }).unwrap();
    assert_eq!(obj.as_stream().unwrap().data, b"HELLO");
}

#[test]
fn a_page_tree_cycle_is_an_error() {
    let pages = "<< /Type /Pages /Kids [2 0 R] /Count 1 >>";
    let pdf = classic(&[CATALOG, pages], 1);
    let doc = Document::open(&pdf, Limits::default()).unwrap();
    assert!(matches!(doc.page_count(), Err(PdfError::Invalid(_))));
}

#[test]
fn a_stream_with_a_wrong_length_is_found_by_scanning_for_endstream() {
    for length in ["3", "500"] {
        let body = format!(
            "<< /Length {length} /Filter /ASCIIHexDecode >>\nstream\n48656C6C6F>\nendstream"
        );
        let pdf = classic(&[CATALOG, PAGES, PAGE, &body], 1);
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let obj = doc.object(ObjRef { num: 4, r#gen: 0 }).unwrap();
        let stream = obj.as_stream().unwrap();
        assert_eq!(stream.data, b"48656C6C6F>", "length {length}");
        assert_eq!(doc.stream_data(stream).unwrap(), b"Hello");
    }
}

#[test]
fn unsupported_filters_and_limits_are_errors() {
    let lzw = "<< /Length 2 /Filter /LZWDecode >>\nstream\nab\nendstream";
    let pdf = classic(&[CATALOG, PAGES, PAGE, lzw], 1);
    let doc = Document::open(&pdf, Limits::default()).unwrap();
    let obj = doc.object(ObjRef { num: 4, r#gen: 0 }).unwrap();
    assert!(matches!(
        doc.stream_data(obj.as_stream().unwrap()),
        Err(PdfError::Invalid(_))
    ));

    let two = classic(&[CATALOG, PAGES, PAGE], 1);
    let small = Limits {
        max_pages: 0,
        ..Limits::default()
    };
    let doc = Document::open(&two, small).unwrap();
    assert!(matches!(doc.page_count(), Err(PdfError::Limit(_))));

    let hex = "<< /Length 10 /Filter /ASCII85Decode >>\nstream\nzzzzzzzz~>\nendstream";
    let pdf = classic(&[CATALOG, PAGES, PAGE, hex], 1);
    let tight = Limits {
        max_stream_bytes: 16,
        ..Limits::default()
    };
    let doc = Document::open(&pdf, tight).unwrap();
    let obj = doc.object(ObjRef { num: 4, r#gen: 0 }).unwrap();
    assert!(matches!(
        doc.stream_data(obj.as_stream().unwrap()),
        Err(PdfError::Limit(_))
    ));
}

/// The `/Type` name of a dictionary or stream object.
fn type_of(obj: &Object) -> Option<&[u8]> {
    obj.get("Type").and_then(Object::as_name)
}

/// Opens and inspects a file the way the viewer would, ignoring every error.
fn exercise(bytes: &[u8]) {
    let _ = PdfDocument::parse(bytes, Limits::default());
    if let Ok(doc) = Document::open(bytes, Limits::default()) {
        let _ = doc.page_count();
        for i in 0..3 {
            let _ = doc.page(i);
        }
        for num in 0..12 {
            if let Ok(obj) = doc.object(ObjRef { num, r#gen: 0 })
                && let Object::Stream(stream) = &*obj
            {
                let _ = doc.stream_data(stream);
            }
        }
        let _ = doc.catalog();
    }
}

#[test]
fn truncation_at_every_byte_offset_never_panics() {
    let hex = "<< /Length 11 /Filter /ASCIIHexDecode >>\nstream\n48656C6C6F>\nendstream";
    let mut samples = vec![classic(&[CATALOG, PAGES, PAGE, hex], 1)];
    let base = samples[0].clone();
    let mut repaired = base.clone();
    repaired.truncate(base.len() - 40);
    samples.push(repaired);
    for pdf in &samples {
        for len in 0..=pdf.len() {
            exercise(&pdf[..len]);
        }
    }
}

/// A small deterministic generator, so the fuzz inputs are the same on every run.
struct Lcg(u64);

impl Lcg {
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

#[test]
fn pseudo_random_and_mutated_input_never_panics() {
    const TOKENS: &[&str] = &[
        "1 0 obj",
        "endobj",
        "<<",
        ">>",
        "[",
        "]",
        "/Length",
        "stream",
        "endstream",
        "R",
        "/Kids",
        "(",
        ")",
        "<",
        ">",
        "0 0 R",
        "xref",
        "0 1",
        "trailer",
        "startxref",
        "/Type",
        "/Pages",
        "/Page",
        "/Count 3",
        "/Filter /FlateDecode",
        "/Filter /ASCII85Decode",
        "/Index [0 2]",
        "/W [1 2 1]",
        "/Prev 0",
        "/Root 1 0 R",
        "/ObjStm",
        "/N 1",
        "/First 3",
        "%comment\n",
        "12",
        "-3.",
        ".5",
        "\\",
        "#4",
        "/",
        "1 0 R",
        "\n",
    ];
    let mut rng = Lcg(0x5eed_c0de);
    let valid = classic(&[CATALOG, PAGES, PAGE], 1);

    for _ in 0..400 {
        let mut soup = b"%PDF-1.7\n".to_vec();
        for _ in 0..rng.below(120) {
            soup.extend(TOKENS[rng.below(TOKENS.len())].as_bytes());
            soup.push(b' ');
        }
        exercise(&soup);

        let mut mutated = valid.clone();
        for _ in 0..1 + rng.below(8) {
            let at = rng.below(mutated.len());
            mutated[at] = rng.next_u64() as u8;
        }
        exercise(&mutated);

        let noise: Vec<u8> = (0..rng.below(512)).map(|_| rng.next_u64() as u8).collect();
        exercise(&noise);
    }
}
