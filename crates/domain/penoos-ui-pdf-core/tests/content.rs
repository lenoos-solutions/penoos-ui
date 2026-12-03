//! Content-stream safety and inline-image checks through the public API. Every PDF is inline.
//!
//! Truncation and fuzzing must never panic: a page may fail with a `PdfError`, or it may build a
//! display list with skipped operators, but it must never abort the process.

use penoos_ui_pdf_core::{DisplayItem, Document, ImageSource, Limits, display_list, page_text};

const RESOURCES: &str = "<< /Font << /F1 5 0 R >> /XObject << /Fm 6 0 R /Im 7 0 R >> \
                         /ExtGState << /GS 8 0 R >> >>";

/// A classic PDF whose object `i + 1` is `bodies[i]`, with an xref table and a trailer.
fn classic(bodies: &[Vec<u8>]) -> Vec<u8> {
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

/// A one-page document whose page content is `content`, with a font, a self-referencing form,
/// an image and an ExtGState in its resources.
fn page(content: &[u8]) -> Vec<u8> {
    let bodies = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 612 792] >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /Resources {RESOURCES} /Contents 4 0 R >>")
            .into_bytes(),
        stream("", content),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
        stream(
            "/Type /XObject /Subtype /Form /BBox [0 0 5 5] \
             /Resources << /XObject << /Fm 6 0 R >> /Font << /F1 5 0 R >> >>",
            b"/Fm Do 0 0 m 1 1 l S BT /F1 5 Tf (x) Tj ET",
        ),
        stream(
            "/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray \
             /BitsPerComponent 8",
            b"\x00",
        ),
        b"<< /Type /ExtGState /LW 2 /D [[3 1] 0] >>".to_vec(),
    ];
    classic(&bodies)
}

const SAMPLE: &[u8] = b"q 1 0 0 rg 10 10 100 50 re f Q BT /F1 12 Tf 72 700 Td \
    [(Hel) -20 (lo)] TJ ET 0 0 1 RG 2 w 5 5 m 300 300 l S /GS gs \
    BI /W 2 /H 1 /BPC 8 /CS /G ID \x01\x02 EI /Fm Do /Im Do";

/// Runs the whole pipeline on one page and returns whether it produced an error.
fn run(bytes: &[u8]) -> bool {
    let Ok(doc) = Document::open(bytes, Limits::default()) else {
        return true;
    };
    let display = display_list(&doc, 0, &Limits::default()).is_err();
    let text = page_text(&doc, 0, &Limits::default()).is_err();
    display || text
}

#[test]
fn every_truncation_of_the_content_stream_is_handled_without_a_panic() {
    for end in 0..=SAMPLE.len() {
        let _ = run(&page(&SAMPLE[..end]));
    }
    assert!(!run(&page(SAMPLE)), "the whole sample must build");
}

/// A small deterministic generator, so a failure can be reproduced from the seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const TOKENS: &[&[u8]] = &[
    b"q",
    b"Q",
    b"cm",
    b"re",
    b"m",
    b"l",
    b"c",
    b"v",
    b"y",
    b"h",
    b"f",
    b"f*",
    b"S",
    b"s",
    b"B",
    b"n",
    b"W",
    b"W*",
    b"BT",
    b"ET",
    b"Tf",
    b"Td",
    b"TD",
    b"Tm",
    b"Tj",
    b"TJ",
    b"'",
    b"\"",
    b"T*",
    b"Tc",
    b"Tw",
    b"Tz",
    b"TL",
    b"Tr",
    b"Ts",
    b"Do",
    b"BI",
    b"ID",
    b"EI",
    b"BDC",
    b"BMC",
    b"EMC",
    b"gs",
    b"sc",
    b"scn",
    b"SC",
    b"cs",
    b"CS",
    b"k",
    b"K",
    b"g",
    b"rg",
    b"RG",
    b"d",
    b"w",
    b"J",
    b"j",
    b"M",
    b"i",
    b"ri",
    b"sh",
    b"[",
    b"]",
    b"<<",
    b">>",
    b"(",
    b")",
    b"<",
    b">",
    b"<41>",
    b"(A)",
    b"(Hel)",
    b"/F1",
    b"/Fm",
    b"/Im",
    b"/GS",
    b"/DeviceRGB",
    b"/Pattern",
    b"/W",
    b"/H",
    b"/BPC",
    b"/CS",
    b"/F",
    b"/Missing",
    b"1",
    b"0",
    b"-3",
    b"0.5",
    b"1e9",
    b"99999999999999999999",
    b"%c\n",
    b"\x00",
    b"\xff",
    b"true",
    b"null",
    b"-1000",
    b"[1 0 0 1 0 0]",
    b"\r\n",
    b" ",
];

#[test]
fn seeded_random_content_never_panics() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..3000 {
        let mut content = Vec::new();
        for _ in 0..rng.below(60) {
            content.extend_from_slice(TOKENS[rng.below(TOKENS.len())]);
            content.push(b" \n\t"[rng.below(3)]);
        }
        let _ = run(&page(&content));
    }
}

#[test]
fn inline_image_data_containing_ei_is_read_by_its_length() {
    let content = b"BI /W 4 /H 1 /BPC 8 /CS /G ID EIxx EI Q";
    let doc_bytes = page(content);
    let doc = Document::open(&doc_bytes, Limits::default()).unwrap();
    let list = display_list(&doc, 0, &Limits::default()).unwrap();
    let data = list.items.iter().find_map(|item| match item {
        DisplayItem::Image {
            source: ImageSource::Inline { data, .. },
            ..
        } => Some(data.clone()),
        _ => None,
    });
    assert_eq!(data.as_deref(), Some(&b"EIxx"[..]));
    assert_eq!(list.operators, 2);
}
