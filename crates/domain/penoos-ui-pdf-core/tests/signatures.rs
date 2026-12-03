//! Signature status: byte ranges, the SHA-256 of the signed bytes, and the checks that are not run.

mod common;

use std::cell::RefCell;

use common::{obj, pdf};
use penoos_ui_pdf_core::{
    Document, Limits, PdfError, Pkcs11Signer, Signer, SigningRequest, Unverified, sign_document,
};

/// SHA-256 of the signed bytes of [`signed_pdf`] (the file without its trailing bytes, minus the
/// signature gap), computed with Python's `hashlib` from the same file.
const SIGNED_DIGEST: &str = "505053881ab5f56144143d168d9b07a44dcc9680d62cb863278462098d0a7d49";

/// A PDF with one signature field whose dictionary has a `/ByteRange` that brackets the 32-byte
/// `/Contents` string. `trailing` is appended after `%%EOF`, as an incremental update would.
fn signed_pdf(trailing: &[u8]) -> Vec<u8> {
    let build = |range: [String; 4]| {
        let sig = format!(
            "<< /Type /Sig /Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached \
             /ByteRange [{} {} {} {}] /Contents <{}> /M (D:20260101120000Z) \
             /Name (Alice) /Reason (Approve) /Location (Tehran) >>",
            range[0],
            range[1],
            range[2],
            range[3],
            "00".repeat(32)
        );
        pdf(&[
            obj("<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R] /SigFlags 3 >> >>"),
            obj("<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
            obj("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>"),
            obj("<< /FT /Sig /T (Approval) /V 5 0 R >>"),
            obj(&sig),
        ])
    };
    // The numbers have a fixed width, so a first pass finds the gap and the second pass has the
    // same length.
    let placeholder = [
        "0000000000".to_owned(),
        "0000000000".to_owned(),
        "0000000000".to_owned(),
        "0000000000".to_owned(),
    ];
    let first = build(placeholder);
    let contents = b"/Contents <";
    let gap_start = first
        .windows(contents.len())
        .position(|w| w == contents)
        .expect("contents key")
        + contents.len()
        - 1;
    let gap_end = gap_start
        + first[gap_start..]
            .iter()
            .position(|&b| b == b'>')
            .expect("gap end")
        + 1;
    let total = first.len();
    let range = [
        "0000000000".to_owned(),
        format!("{gap_start:010}"),
        format!("{gap_end:010}"),
        format!("{:010}", total - gap_end),
    ];
    let mut out = build(range);
    out.extend_from_slice(trailing);
    out
}

#[test]
fn a_signature_whose_ranges_cover_the_file_reports_its_metadata_and_digest() {
    let bytes = signed_pdf(b"");
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let signatures = doc.signatures();
    assert_eq!(signatures.len(), 1);
    let sig = &signatures[0];
    assert_eq!(sig.field, "Approval");
    assert_eq!(sig.signer.as_deref(), Some("Alice"));
    assert_eq!(sig.reason.as_deref(), Some("Approve"));
    assert_eq!(sig.location.as_deref(), Some("Tehran"));
    assert_eq!(sig.signed_at.as_deref(), Some("D:20260101120000Z"));
    assert_eq!(sig.subfilter.as_deref(), Some("adbe.pkcs7.detached"));
    assert!(sig.byte_range_ok);
    let digest: String = sig
        .digest
        .expect("well-formed ranges have a digest")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(digest, SIGNED_DIGEST);
}

#[test]
fn a_status_never_claims_validity_and_names_the_checks_not_run() {
    let bytes = signed_pdf(b"");
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let sig = doc.signatures().remove(0);
    assert_eq!(
        sig.unverified,
        vec![
            Unverified::SignatureNotVerified,
            Unverified::ChainNotVerified
        ]
    );
}

#[test]
fn bytes_after_the_signed_range_mean_the_ranges_do_not_cover_the_file() {
    let bytes = signed_pdf(b"\n% a later edit\n");
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let sig = doc.signatures().remove(0);
    assert!(!sig.byte_range_ok);
    // The digest still covers the ranges as written, so it can be compared with an external one.
    assert!(sig.digest.is_some());
}

#[test]
fn a_range_that_does_not_bracket_the_contents_is_not_ok() {
    // The first range now starts at 1, so the ranges are malformed.
    let mut bytes = signed_pdf(b"");
    let at = bytes
        .windows(12)
        .position(|w| w == b"/ByteRange [")
        .expect("byte range")
        + 12;
    bytes[at..at + 10].copy_from_slice(b"0000000001");
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let sig = doc.signatures().remove(0);
    assert!(!sig.byte_range_ok);
    assert!(sig.digest.is_none());
}

/// SHA-256 of the bytes covered by the `/ByteRange` that [`signing_puts_the_signer_digest_and_blob_into_the_placeholder`]
/// writes, computed with Python's `hashlib` over the output file.
const SIGNING_RANGE_DIGEST: &str =
    "3607e4e98c496f85c5c42d418d295c828188bdf213e296196afb656cfea2d15d";

/// Records the digest it is given and returns a fixed blob.
struct RecordingSigner {
    blob: Vec<u8>,
    seen: RefCell<Vec<Vec<u8>>>,
}

impl Signer for RecordingSigner {
    fn sign(&self, digest_input: &[u8]) -> Result<Vec<u8>, PdfError> {
        self.seen.borrow_mut().push(digest_input.to_vec());
        Ok(self.blob.clone())
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// The `/ByteRange` numbers and the `(lt, gt)` offsets of the `/Contents` brackets.
fn byte_range_and_brackets(bytes: &[u8]) -> ([usize; 4], usize, usize) {
    let key = b"/ByteRange [";
    let at = bytes
        .windows(key.len())
        .rposition(|w| w == key)
        .expect("byte range")
        + key.len();
    let text = String::from_utf8_lossy(&bytes[at..at + 43]).into_owned();
    let mut numbers = [0usize; 4];
    for (slot, part) in numbers.iter_mut().zip(text.split(' ')) {
        *slot = part.parse().expect("ten-digit number");
    }
    let [_, lt, gt_plus_one, _] = numbers;
    (numbers, lt, gt_plus_one - 1)
}

#[test]
fn signing_puts_the_signer_digest_and_blob_into_the_placeholder() {
    let base = pdf(&[
        obj("<< /Type /Catalog /Pages 2 0 R >>"),
        obj("<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
        obj("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>"),
    ]);
    let blob: Vec<u8> = (0..300u32).map(|i| (i * 7 % 251) as u8).collect();
    let signer = RecordingSigner {
        blob: blob.clone(),
        seen: RefCell::new(Vec::new()),
    };
    let mut request = SigningRequest::new("Approval", "I approve");
    request.placeholder_bytes = 1024;
    let out = sign_document(&base, &request, &signer).unwrap();

    assert!(out.starts_with(&base), "the original bytes are kept");
    let seen = signer.seen.borrow();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].len(), 32, "the signer receives a SHA-256 digest");
    let digest_hex: String = seen[0].iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest_hex, SIGNING_RANGE_DIGEST);

    let (range, lt, gt) = byte_range_and_brackets(&out);
    assert_eq!(range[0], 0);
    assert_eq!(out[lt], b'<');
    assert_eq!(out[gt], b'>');
    assert_eq!(range[1], lt);
    assert_eq!(
        gt - lt - 1,
        2 * 1024,
        "the placeholder is 1024 bytes of hex"
    );
    assert_eq!(range[3], out.len() - (gt + 1));
    let contents = std::str::from_utf8(&out[lt + 1..gt]).unwrap();
    let expected = format!("{}{}", hex(&blob), "0".repeat(2 * (1024 - blob.len())));
    assert_eq!(contents, expected);

    // The verification path hashes the same ranges, so it must reproduce the digest.
    let doc = Document::open(&out, Limits::default()).unwrap();
    let status = doc.signatures().remove(0);
    assert_eq!(status.field, "Approval");
    assert_eq!(status.reason.as_deref(), Some("I approve"));
    assert!(status.byte_range_ok);
    assert_eq!(status.digest.unwrap().to_vec(), seen[0]);
}

#[test]
fn a_blob_larger_than_the_placeholder_is_refused() {
    let base = pdf(&[
        obj("<< /Type /Catalog /Pages 2 0 R >>"),
        obj("<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
        obj("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>"),
    ]);
    let signer = RecordingSigner {
        blob: vec![1; 2000],
        seen: RefCell::new(Vec::new()),
    };
    let mut request = SigningRequest::new("Approval", "");
    request.placeholder_bytes = 1024;
    assert!(matches!(
        sign_document(&base, &request, &signer),
        Err(PdfError::Invalid(_))
    ));
}

#[test]
fn signing_refuses_a_duplicate_field_and_an_unimplemented_pkcs11_signer() {
    let base = pdf(&[
        obj("<< /Type /Catalog /Pages 2 0 R >>"),
        obj("<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
        obj("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>"),
    ]);
    let signer = RecordingSigner {
        blob: vec![2; 64],
        seen: RefCell::new(Vec::new()),
    };
    let request = SigningRequest::new("Approval", "");
    let once = sign_document(&base, &request, &signer).unwrap();
    assert!(matches!(
        sign_document(&once, &request, &signer),
        Err(PdfError::Invalid(_))
    ));

    let token = Pkcs11Signer {
        module_path: "/usr/lib/pkcs11.so".to_owned(),
        key_label: "signing".to_owned(),
    };
    assert!(matches!(
        sign_document(&base, &request, &token),
        Err(PdfError::Invalid(_))
    ));
}
