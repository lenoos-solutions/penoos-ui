//! Image decoding through the public API: raw and filtered samples, colour spaces, `/Decode`,
//! soft and explicit masks, unsupported filters, and limits.

use penoos_ui_pdf_core::{
    DecodedImage, Dict, Document, ImageBytes, Limits, ObjRef, Object, PdfError, decode_image,
};

const RED_JPEG: &[u8] = include_bytes!("fixtures/red16.jpg");

fn name(s: &str) -> Object {
    Object::Name(s.as_bytes().to_vec())
}

fn dict(entries: Vec<(&str, Object)>) -> Dict {
    let mut d = Dict::new();
    for (key, value) in entries {
        d.insert(key.as_bytes().to_vec(), value);
    }
    d
}

fn stream_body(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

/// A classic PDF whose object `i + 1` is `bodies[i]`. Object 1 is the catalog.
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

fn empty_pdf() -> Vec<u8> {
    pdf(&[b"<< /Type /Catalog >>".to_vec()])
}

fn inline(
    doc: &Document<'_>,
    entries: Vec<(&str, Object)>,
    data: &[u8],
) -> Result<DecodedImage, PdfError> {
    decode_image(
        doc,
        ImageBytes::Inline(data),
        &dict(entries),
        &Limits::default(),
    )
}

fn image_entries(w: i64, h: i64, cs: &str, bpc: i64) -> Vec<(&'static str, Object)> {
    vec![
        ("Width", Object::Int(w)),
        ("Height", Object::Int(h)),
        ("ColorSpace", name(cs)),
        ("BitsPerComponent", Object::Int(bpc)),
    ]
}

fn pixels(img: &DecodedImage) -> Vec<Vec<u8>> {
    img.data
        .chunks_exact(usize::from(img.components))
        .map(<[u8]>::to_vec)
        .collect()
}

fn grays(values: &[u8]) -> Vec<Vec<u8>> {
    values.iter().map(|&v| vec![v, v, v]).collect()
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + u32::from(x)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// A zlib stream with one stored block, which `flate_decode` must accept.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let len = data.len() as u16;
    let mut out = vec![0x78, 0x01, 0x01];
    out.extend(len.to_le_bytes());
    out.extend((!len).to_le_bytes());
    out.extend_from_slice(data);
    out.extend(adler32(data).to_be_bytes());
    out
}

fn hex(data: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = data
        .iter()
        .flat_map(|b| format!("{b:02X}").into_bytes())
        .collect();
    out.push(b'>');
    out
}

#[test]
fn eight_bit_gray_and_rgb_round_trip_exactly() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let gray = inline(
        &doc,
        image_entries(3, 2, "DeviceGray", 8),
        &[0, 50, 100, 150, 200, 255],
    )
    .unwrap();
    assert_eq!(
        (gray.width, gray.height, gray.components, gray.bits),
        (3, 2, 3, 8)
    );
    assert!(!gray.is_mask);
    assert_eq!(pixels(&gray), grays(&[0, 50, 100, 150, 200, 255]));

    let rgb = inline(
        &doc,
        image_entries(2, 1, "DeviceRGB", 8),
        &[1, 2, 3, 250, 251, 252],
    )
    .unwrap();
    assert_eq!(pixels(&rgb), vec![vec![1, 2, 3], vec![250, 251, 252]]);
}

#[test]
fn one_two_and_four_bit_samples_unpack_most_significant_first() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let one = inline(
        &doc,
        image_entries(10, 1, "DeviceGray", 1),
        &[0b1010_0000, 0b0100_0000],
    )
    .unwrap();
    assert_eq!(
        pixels(&one).iter().map(|p| p[0]).collect::<Vec<_>>(),
        vec![255, 0, 255, 0, 0, 0, 0, 0, 0, 255]
    );
    let two = inline(&doc, image_entries(3, 1, "DeviceGray", 2), &[0b1101_0010]).unwrap();
    assert_eq!(pixels(&two), grays(&[255, 85, 0]));
    let four = inline(&doc, image_entries(3, 1, "DeviceGray", 4), &[0xF0, 0xA0]).unwrap();
    assert_eq!(pixels(&four), grays(&[255, 0, 170]));
}

#[test]
fn sixteen_bit_samples_keep_the_high_byte() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let img = inline(
        &doc,
        image_entries(2, 1, "DeviceGray", 16),
        &[0x80, 0x01, 0xFF, 0x00],
    )
    .unwrap();
    assert_eq!(pixels(&img), grays(&[0x80, 0xFF]));
}

#[test]
fn decode_array_inverts_the_samples() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let mut entries = image_entries(2, 1, "DeviceGray", 8);
    entries.push((
        "Decode",
        Object::Array(vec![Object::Int(1), Object::Int(0)]),
    ));
    let img = inline(&doc, entries, &[0, 255]).unwrap();
    assert_eq!(pixels(&img), grays(&[255, 0]));
}

#[test]
fn indexed_lookup_is_converted_through_its_base_space() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let space = Object::Array(vec![
        name("Indexed"),
        name("DeviceRGB"),
        Object::Int(1),
        Object::Str(vec![255, 0, 0, 0, 255, 0]),
    ]);
    let entries = vec![
        ("Width", Object::Int(3)),
        ("Height", Object::Int(1)),
        ("ColorSpace", space),
        ("BitsPerComponent", Object::Int(8)),
    ];
    let img = inline(&doc, entries, &[0, 1, 1]).unwrap();
    assert_eq!(
        pixels(&img),
        vec![vec![255, 0, 0], vec![0, 255, 0], vec![0, 255, 0]]
    );
}

#[test]
fn device_cmyk_uses_the_polynomial_approximation() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let data = [0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 128];
    let img = inline(&doc, image_entries(4, 1, "DeviceCMYK", 8), &data).unwrap();
    // White, pure cyan, pure black, and half black. See `graphics::cmyk_to_rgb`.
    assert_eq!(
        pixels(&img),
        vec![
            vec![255, 255, 255],
            vec![0, 185, 242],
            vec![44, 46, 53],
            vec![154, 156, 159]
        ]
    );
}

#[test]
fn flate_and_ascii_hex_filters_run_before_the_samples() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let encoded = hex(&zlib_stored(&[10, 20, 30, 40]));
    let mut entries = image_entries(2, 2, "DeviceGray", 8);
    entries.push((
        "Filter",
        Object::Array(vec![name("ASCIIHexDecode"), name("FlateDecode")]),
    ));
    let img = inline(&doc, entries, &encoded).unwrap();
    assert_eq!(pixels(&img), grays(&[10, 20, 30, 40]));
}

#[test]
fn run_length_filter_expands_literals_and_repeats() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let mut entries = image_entries(3, 2, "DeviceGray", 8);
    entries.push(("Filter", name("RL")));
    let img = inline(&doc, entries, &[2, 7, 8, 9, 254, 9, 128]).unwrap();
    assert_eq!(pixels(&img), grays(&[7, 8, 9, 9, 9, 9]));
}

#[test]
fn dct_inline_fixture_decodes_to_its_colour() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let mut entries = image_entries(16, 16, "DeviceRGB", 8);
    entries.push(("Filter", name("DCTDecode")));
    let img = inline(&doc, entries, RED_JPEG).unwrap();
    assert_eq!((img.width, img.height, img.components), (16, 16, 3));
    for px in pixels(&img) {
        assert!(px[0] >= 249 && px[1] <= 6 && px[2] <= 6, "{px:?}");
    }
}

#[test]
fn stencil_mask_is_alpha_and_honours_decode() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let mut entries = vec![
        ("Width", Object::Int(8)),
        ("Height", Object::Int(1)),
        ("ImageMask", Object::Bool(true)),
    ];
    let img = inline(&doc, entries.clone(), &[0b1010_1010]).unwrap();
    assert!(img.is_mask);
    assert_eq!((img.components, img.data.len()), (1, 8));
    assert_eq!(img.data, [0, 255, 0, 255, 0, 255, 0, 255]);

    entries.push((
        "Decode",
        Object::Array(vec![Object::Int(1), Object::Int(0)]),
    ));
    let inverted = inline(&doc, entries, &[0b1010_1010]).unwrap();
    assert_eq!(inverted.data, [255, 0, 255, 0, 255, 0, 255, 0]);
}

#[test]
fn colour_key_mask_makes_matching_pixels_transparent() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let mut entries = image_entries(2, 1, "DeviceRGB", 8);
    entries.push((
        "Mask",
        Object::Array([255, 255, 0, 0, 0, 0].map(Object::Int).to_vec()),
    ));
    let img = inline(&doc, entries, &[255, 0, 0, 0, 0, 255]).unwrap();
    assert_eq!(img.components, 4);
    assert_eq!(img.data, [255, 0, 0, 0, 0, 0, 255, 255]);
}

#[test]
fn soft_mask_stream_gives_alpha_resampled_to_the_image_size() {
    // Image 2 is 2 x 2 RGB with a 4 x 4 DeviceGray soft mask (object 3): the left half of the
    // mask is transparent and the right half opaque.
    let mask_rows = [0u8, 0, 255, 255].repeat(4);
    let bodies = vec![
        b"<< /Type /Catalog >>".to_vec(),
        stream_body(
            "/Width 2 /Height 2 /ColorSpace /DeviceRGB /BitsPerComponent 8 /SMask 3 0 R",
            &[10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120],
        ),
        stream_body(
            "/Type /XObject /Subtype /Image /Width 4 /Height 4 /ColorSpace /DeviceGray /BitsPerComponent 8",
            &mask_rows,
        ),
    ];
    let bytes = pdf(&bodies);
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let value = doc.object(ObjRef { num: 2, r#gen: 0 }).unwrap();
    let stream = value.as_stream().expect("image stream");
    let img = decode_image(
        &doc,
        ImageBytes::Stream(stream),
        &stream.dict,
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(img.components, 4);
    assert_eq!(
        img.data,
        [
            10, 20, 30, 0, 40, 50, 60, 255, 70, 80, 90, 0, 100, 110, 120, 255
        ]
    );
}

#[test]
fn explicit_mask_stream_is_a_stencil_over_the_image() {
    let bodies = vec![
        b"<< /Type /Catalog >>".to_vec(),
        stream_body(
            "/Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8 /Mask 3 0 R",
            &[0, 100, 200, 255],
        ),
        // Sample 0 paints and sample 1 is masked out, row by row.
        stream_body(
            "/Width 2 /Height 2 /ImageMask true /BitsPerComponent 1",
            &[0b0100_0000, 0b1000_0000],
        ),
    ];
    let bytes = pdf(&bodies);
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let value = doc.object(ObjRef { num: 2, r#gen: 0 }).unwrap();
    let stream = value.as_stream().expect("image stream");
    let img = decode_image(
        &doc,
        ImageBytes::Stream(stream),
        &stream.dict,
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(img.components, 4);
    let alpha: Vec<u8> = img.data.iter().skip(3).step_by(4).copied().collect();
    assert_eq!(alpha, [255, 0, 0, 255]);
    assert_eq!(&img.data[..3], &[0, 0, 0]);
}

#[test]
fn icc_based_colour_space_uses_its_component_count() {
    let bodies = vec![
        b"<< /Type /Catalog >>".to_vec(),
        stream_body(
            "/Width 1 /Height 1 /ColorSpace [/ICCBased 3 0 R] /BitsPerComponent 8",
            &[1, 2, 3],
        ),
        stream_body("/N 3", &[]),
    ];
    let bytes = pdf(&bodies);
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let value = doc.object(ObjRef { num: 2, r#gen: 0 }).unwrap();
    let stream = value.as_stream().expect("image stream");
    let img = decode_image(
        &doc,
        ImageBytes::Stream(stream),
        &stream.dict,
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(img.data, [1, 2, 3]);
}

#[test]
fn unsupported_filters_name_themselves_in_the_error() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    for filter in ["JPXDecode", "JBIG2Decode", "CCITTFaxDecode", "LZWDecode"] {
        let mut entries = image_entries(1, 1, "DeviceGray", 8);
        entries.push(("Filter", name(filter)));
        match inline(&doc, entries, &[0]) {
            Err(PdfError::Invalid(message)) => {
                assert!(message.contains(filter), "{message}");
            }
            other => panic!("{filter}: expected an error, got {other:?}"),
        }
    }
}

#[test]
fn short_data_and_unknown_colour_spaces_are_errors() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    assert!(matches!(
        inline(&doc, image_entries(2, 2, "DeviceGray", 8), &[1, 2, 3]),
        Err(PdfError::Invalid(_))
    ));
    assert!(matches!(
        inline(&doc, image_entries(1, 1, "Separation", 8), &[1]),
        Err(PdfError::Invalid(_))
    ));
}

#[test]
fn pixel_limit_refuses_a_large_image_before_decoding() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let limits = Limits {
        max_image_pixels: 3,
        ..Limits::default()
    };
    let entries = dict(image_entries(2, 2, "DeviceGray", 8));
    let result = decode_image(&doc, ImageBytes::Inline(&[0; 4]), &entries, &limits);
    assert!(matches!(result, Err(PdfError::Limit(_))), "{result:?}");
}

#[test]
fn output_over_256_megabytes_is_refused_without_samples() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let limits = Limits {
        max_image_pixels: 1 << 30,
        ..Limits::default()
    };
    // 20000 x 10000 RGB is 600 MB of output, and no data is supplied.
    let entries = dict(image_entries(20000, 10000, "DeviceRGB", 8));
    let result = decode_image(&doc, ImageBytes::Inline(&[]), &entries, &limits);
    assert!(matches!(result, Err(PdfError::Limit(_))), "{result:?}");
}

#[test]
fn truncated_encoded_images_never_panic() {
    let bytes = empty_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let encoded = zlib_stored(&[10, 20, 30, 40, 50, 60]);
    let mut entries = image_entries(3, 2, "DeviceRGB", 8);
    entries.push(("Filter", name("FlateDecode")));
    let entries = dict(entries);
    for len in 0..encoded.len() {
        let _ = decode_image(
            &doc,
            ImageBytes::Inline(&encoded[..len]),
            &entries,
            &Limits::default(),
        );
    }
    let jpeg_entries = dict(vec![
        ("Width", Object::Int(16)),
        ("Filter", name("DCTDecode")),
    ]);
    for len in (0..RED_JPEG.len()).step_by(7) {
        let _ = decode_image(
            &doc,
            ImageBytes::Inline(&RED_JPEG[..len]),
            &jpeg_entries,
            &Limits::default(),
        );
    }
}
