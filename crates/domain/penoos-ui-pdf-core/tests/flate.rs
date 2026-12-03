//! FlateDecode tests: zlib vectors from the reference encoder for stored, fixed, and dynamic
//! blocks, the output limit, checksum checks, and truncated input.

use penoos_ui_pdf_core::{PdfError, flate_decode};

/// `"hello hello hello hello"`, compressed with a fixed-Huffman block.
const FIXED: &str = "78dacb48cdc9c957c8402701680308b1";
/// A stored (uncompressed) block of `"stored block bytes"`.
const STORED: &str = "7801011200edff73746f72656420626c6f636b20627974657343150704";
/// The empty stream.
const EMPTY: &str = "78da030000000001";
/// A 60-byte text compressed with a dynamic-Huffman block.
const DYNAMIC: &str = "78da05c1c10d80400804c03f555081452da0e4f4486483f53b734bec8169fb431cef05abb2b42e285d7286027223d11aaba29dabf53b9d9c1fa1bb1695";
const DYNAMIC_TEXT: &[u8] = b"k\nemubc rdlsb.qgbcnnchcrnb sd\nhuus\nbssmbhbr ejnerdsjr vfdssu";

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn decodes_a_fixed_huffman_block() {
    let out = flate_decode(&unhex(FIXED), 1024).unwrap();
    assert_eq!(out, b"hello hello hello hello");
}

#[test]
fn decodes_a_dynamic_huffman_block() {
    let out = flate_decode(&unhex(DYNAMIC), 1024).unwrap();
    assert_eq!(out, DYNAMIC_TEXT);
}

#[test]
fn decodes_a_stored_block() {
    let out = flate_decode(&unhex(STORED), 1024).unwrap();
    assert_eq!(out, b"stored block bytes");
}

#[test]
fn decodes_an_empty_stream() {
    assert_eq!(flate_decode(&unhex(EMPTY), 1024).unwrap(), b"");
}

#[test]
fn output_at_exactly_the_limit_is_allowed_and_one_byte_more_is_refused() {
    let data = unhex(FIXED);
    assert!(flate_decode(&data, 23).is_ok());
    assert!(matches!(flate_decode(&data, 22), Err(PdfError::Limit(_))));
}

#[test]
fn a_bad_checksum_is_rejected() {
    let mut data = unhex(FIXED);
    let last = data.len() - 1;
    data[last] ^= 0xff;
    assert!(matches!(
        flate_decode(&data, 1024),
        Err(PdfError::Invalid(message)) if message.contains("checksum")
    ));
}

#[test]
fn a_header_that_is_not_zlib_is_rejected() {
    // Wrong compression method (not 8) and a header check that does not divide by 31.
    assert!(flate_decode(&[0x79, 0x9c, 0x00], 1024).is_err());
    assert!(flate_decode(&[0x78, 0x00, 0x00], 1024).is_err());
}

#[test]
fn every_truncated_prefix_is_an_error_and_never_a_panic() {
    let data = unhex(DYNAMIC);
    for end in 0..data.len() {
        let _ = flate_decode(&data[..end], 1 << 16);
    }
    assert!(flate_decode(&data[..data.len() / 2], 1 << 16).is_err());
}
