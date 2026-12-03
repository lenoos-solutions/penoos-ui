//! A PNG encoder for rendered pages, with no external crates.
//!
//! The image is RGBA8 with no row filtering. Its zlib stream holds DEFLATE stored blocks, so it is
//! not compressed: a page costs about four bytes per pixel. A 1000 by 1400 page is about 5.6 MB.
//! Compression needs a DEFLATE encoder, which this crate does not have yet.

use penoos_ui_pdf_core::PdfError;

use crate::RasterImage;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
/// The largest payload of one DEFLATE stored block.
const MAX_STORED_BLOCK: usize = 65_535;

/// Encodes `image` as a PNG file (colour type 6, 8 bits per channel, no interlace).
///
/// Fails with `PdfError::Invalid` when the image is empty or its pixel buffer is not
/// `4 * width * height` bytes.
pub fn encode_png(image: &RasterImage) -> Result<Vec<u8>, PdfError> {
    if image.width == 0 || image.height == 0 {
        return Err(PdfError::Invalid(
            "a PNG needs a non-empty image".to_owned(),
        ));
    }
    let row = image.width as usize * 4;
    let height = image.height as usize;
    if image.pixels.len() != row * height {
        return Err(PdfError::Invalid(format!(
            "pixel buffer is {} bytes, expected {}",
            image.pixels.len(),
            row * height
        )));
    }

    let mut raw = Vec::with_capacity((row + 1) * height);
    for line in image.pixels.chunks_exact(row) {
        raw.push(0);
        raw.extend_from_slice(line);
    }

    let mut zlib = vec![0x78, 0x01];
    let blocks = raw.chunks(MAX_STORED_BLOCK);
    let count = blocks.len();
    for (i, block) in blocks.enumerate() {
        zlib.push(u8::from(i + 1 == count));
        let len = block.len() as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&image.width.to_be_bytes());
    header.extend_from_slice(&image.height.to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]);

    let mut out = SIGNATURE.to_vec();
    push_chunk(&mut out, b"IHDR", &header);
    push_chunk(&mut out, b"IDAT", &zlib);
    push_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

/// Appends a chunk: its length, its type, its data, and a CRC over the type and data.
fn push_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

const CRC_TABLE: [u32; 256] = build_crc_table();

const fn build_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
}

/// CRC-32 as PNG defines it (ISO 3309, reflected polynomial 0xEDB88320).
fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in data {
        c = CRC_TABLE[((c ^ u32::from(b)) & 0xFF) as usize] ^ (c >> 8);
    }
    !c
}

/// The zlib checksum of RFC 1950.
fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_pdf_core::flate_decode;

    fn image(width: u32, height: u32) -> RasterImage {
        let pixels = (0..(width * height * 4) as usize)
            .map(|i| (i * 31 % 251) as u8)
            .collect();
        RasterImage {
            width,
            height,
            pixels,
        }
    }

    /// The chunks after the signature, as (type, data, stored CRC).
    fn chunks(png: &[u8]) -> Vec<([u8; 4], &[u8], u32)> {
        assert_eq!(&png[..8], &SIGNATURE);
        let mut out = Vec::new();
        let mut at = 8;
        while at < png.len() {
            let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let kind: [u8; 4] = png[at + 4..at + 8].try_into().unwrap();
            let data = &png[at + 8..at + 8 + len];
            let crc = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().unwrap());
            out.push((kind, data, crc));
            at += 12 + len;
        }
        out
    }

    #[test]
    fn crc32_matches_the_known_value_of_the_iend_chunk() {
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn header_gives_the_image_size_and_rgba_format() {
        let png = encode_png(&image(3, 2)).unwrap();
        let parts = chunks(&png);
        assert_eq!(parts[0].0, *b"IHDR");
        let ihdr = parts[0].1;
        assert_eq!(u32::from_be_bytes(ihdr[0..4].try_into().unwrap()), 3);
        assert_eq!(u32::from_be_bytes(ihdr[4..8].try_into().unwrap()), 2);
        assert_eq!(&ihdr[8..13], &[8, 6, 0, 0, 0]);
        assert_eq!(parts.last().unwrap().0, *b"IEND");
    }

    #[test]
    fn every_chunk_has_a_correct_crc() {
        let png = encode_png(&image(40, 30)).unwrap();
        for (kind, data, crc) in chunks(&png) {
            let mut covered = kind.to_vec();
            covered.extend_from_slice(data);
            assert_eq!(
                crc32(&covered),
                crc,
                "chunk {}",
                String::from_utf8_lossy(&kind)
            );
        }
    }

    #[test]
    fn the_idat_stream_inflates_to_the_filtered_rows() {
        // 300 by 300 RGBA is more than one stored block, so the block chain is exercised.
        let source = image(300, 300);
        let png = encode_png(&source).unwrap();
        let idat = chunks(&png)
            .into_iter()
            .find(|(kind, _, _)| kind == b"IDAT")
            .unwrap()
            .1;
        let decoded = flate_decode(idat, 1 << 24).unwrap();
        let mut expected = Vec::new();
        let row = 300 * 4;
        for line in source.pixels.chunks_exact(row) {
            expected.push(0);
            expected.extend_from_slice(line);
        }
        assert_eq!(decoded, expected);
    }

    #[test]
    fn a_pixel_buffer_of_the_wrong_size_is_refused() {
        let mut bad = image(2, 2);
        bad.pixels.pop();
        assert!(matches!(encode_png(&bad), Err(PdfError::Invalid(_))));
        let empty = RasterImage {
            width: 0,
            height: 1,
            pixels: Vec::new(),
        };
        assert!(matches!(encode_png(&empty), Err(PdfError::Invalid(_))));
    }
}
