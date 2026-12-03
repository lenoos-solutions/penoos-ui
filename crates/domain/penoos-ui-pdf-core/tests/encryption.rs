//! Standard security handler tests against files written by pypdf 7.2.0 with
//! `PdfWriter.encrypt(user, owner, algorithm=...)`. Each file holds one page whose content stream
//! reads `(Penoos secret text) Tj` and whose `/Info` `/Title` is "Penoos title". The user password
//! is "user" and the owner password is "owner", except `enc_r6_empty_user.pdf`, whose user
//! password is empty. Algorithms: RC4-40 (R2), RC4-128 (R3), AES-128 (R4), AES-256-R5 (R5) and
//! AES-256 (R6).

mod common;

use penoos_ui_pdf_core::{
    Document, EncryptOptions, Limits, Object, PdfDocument, PdfError, RandomSource, encrypt_document,
};

const FIXTURES: [(&str, &[u8]); 6] = [
    (
        "enc_r2_rc4_40.pdf",
        include_bytes!("fixtures/enc_r2_rc4_40.pdf"),
    ),
    (
        "enc_r3_rc4_128.pdf",
        include_bytes!("fixtures/enc_r3_rc4_128.pdf"),
    ),
    (
        "enc_r4_aes128.pdf",
        include_bytes!("fixtures/enc_r4_aes128.pdf"),
    ),
    (
        "enc_r5_aes256.pdf",
        include_bytes!("fixtures/enc_r5_aes256.pdf"),
    ),
    (
        "enc_r6_aes256.pdf",
        include_bytes!("fixtures/enc_r6_aes256.pdf"),
    ),
    (
        "enc_r6_empty_user.pdf",
        include_bytes!("fixtures/enc_r6_empty_user.pdf"),
    ),
];

const CONTENT: &str = "Penoos secret text";

/// The decoded content stream of page 0.
fn page_content(doc: &Document<'_>) -> String {
    let page = doc.page(0).expect("page 0 exists");
    let Some(Object::Ref(r)) = page.dict.get("Contents") else {
        panic!("page has no content reference");
    };
    let object = doc.object(*r).expect("content object resolves");
    let stream = object.as_stream().expect("content is a stream");
    let bytes = doc.stream_data(stream).expect("content decodes");
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn files_need_a_password_unless_the_user_password_is_empty() {
    for (name, bytes) in FIXTURES {
        let result = Document::open(bytes, Limits::default());
        if name == "enc_r6_empty_user.pdf" {
            let doc = result.unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(doc.is_encrypted());
            assert!(page_content(&doc).contains(CONTENT), "{name}");
        } else {
            assert_eq!(result.err(), Some(PdfError::PasswordRequired), "{name}");
        }
    }
}

#[test]
fn user_and_owner_passwords_both_decrypt_every_revision() {
    for (name, bytes) in FIXTURES {
        let (user, owner): (&[u8], &[u8]) = if name == "enc_r6_empty_user.pdf" {
            (b"", b"owner")
        } else {
            (b"user", b"owner")
        };
        for password in [user, owner] {
            let doc = Document::open_with_password(bytes, Limits::default(), password)
                .unwrap_or_else(|e| panic!("{name} with {password:?}: {e}"));
            assert!(page_content(&doc).contains(CONTENT), "{name}");
        }
    }
}

#[test]
fn a_wrong_password_is_refused() {
    for (name, bytes) in FIXTURES {
        let result = Document::open_with_password(bytes, Limits::default(), b"not-the-password");
        assert_eq!(result.err(), Some(PdfError::PasswordRequired), "{name}");
    }
}

#[test]
fn info_strings_are_decrypted() {
    let (_, bytes) = FIXTURES[4];
    let doc = Document::open_with_password(bytes, Limits::default(), b"user").unwrap();
    let info = doc
        .trailer()
        .get("Info")
        .cloned()
        .expect("trailer has /Info");
    let Object::Ref(r) = info else {
        panic!("/Info is not a reference");
    };
    let object = doc.object(r).expect("/Info resolves");
    let dict = object.as_dict().expect("/Info is a dictionary");
    assert_eq!(
        dict.get("Title").and_then(Object::as_str),
        Some(&b"Penoos title"[..])
    );
}

/// Truncated and byte-flipped files must return an error or a document, never panic. Offsets are
/// strided because each R5 and R6 open runs the password hash, which is slow in unoptimised builds.
#[test]
fn truncated_and_mutated_files_never_panic() {
    let limits = Limits::default();
    for (_, bytes) in FIXTURES {
        for len in (0..bytes.len()).step_by(23) {
            if let Ok(doc) = Document::open_with_password(&bytes[..len], limits, b"user") {
                let _ = doc.page_count();
                let _ = doc.page(0).map(|p| p.dict.len());
            }
        }
        for i in (0..bytes.len()).step_by(23) {
            let mut mutated = bytes.to_vec();
            mutated[i] ^= 0xFF;
            if let Ok(doc) = Document::open_with_password(&mutated, limits, b"user") {
                let _ = doc.page_count();
                let _ = doc.page(0).map(|p| p.dict.len());
            }
        }
    }
}

#[test]
fn the_flat_text_path_refuses_an_encrypted_file_instead_of_returning_an_empty_layer() {
    let bytes = include_bytes!("fixtures/enc_r4_aes128.pdf");
    let result = PdfDocument::parse(bytes, penoos_ui_pdf_core::Limits::default());
    assert!(matches!(result, Err(PdfError::PasswordRequired)));
}

/// A xorshift generator. It is enough for distinct IVs in a test, and it is not a secure source.
struct TestRng(u64);

impl RandomSource for TestRng {
    fn fill(&mut self, buf: &mut [u8]) {
        for byte in buf {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            *byte = self.0 as u8;
        }
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn options<'a>(source_password: &'a [u8], rng: &'a mut TestRng) -> EncryptOptions<'a> {
    EncryptOptions {
        user_password: b"user",
        owner_password: b"owner",
        source_password,
        permissions: -4,
        rng,
    }
}

#[test]
fn encrypted_output_opens_with_the_user_password_and_keeps_strings_and_streams() {
    let plain = common::one_page(
        "",
        "/Title (Penoos title)",
        b"BT (Penoos secret text) Tj ET",
        vec![],
    );
    let mut rng = TestRng(0x9E37_79B9_7F4A_7C15);
    let out = encrypt_document(&plain, options(b"", &mut rng)).unwrap();

    assert!(
        !contains(&out, b"Penoos secret text"),
        "content is stored encrypted"
    );
    assert!(
        !contains(&out, b"Penoos title"),
        "strings are stored encrypted"
    );
    assert_eq!(
        Document::open(&out, Limits::default()).err(),
        Some(PdfError::PasswordRequired)
    );
    assert_eq!(
        Document::open_with_password(&out, Limits::default(), b"wrong").err(),
        Some(PdfError::PasswordRequired)
    );

    let doc = Document::open_with_password(&out, Limits::default(), b"user").unwrap();
    assert!(doc.is_encrypted());
    assert!(page_content(&doc).contains(CONTENT));
    let page = doc.page(0).unwrap();
    assert_eq!(
        page.dict.get("Title"),
        Some(&Object::Str(b"Penoos title".to_vec()))
    );
    Document::open_with_password(&out, Limits::default(), b"owner").unwrap();
}

#[test]
fn an_encrypted_source_is_reencrypted_with_a_new_password() {
    let source = FIXTURES[2].1;
    let mut rng = TestRng(0x1234_5678_9ABC_DEF1);
    let out = encrypt_document(source, options(b"user", &mut rng)).unwrap();
    let doc = Document::open_with_password(&out, Limits::default(), b"user").unwrap();
    assert!(page_content(&doc).contains(CONTENT));

    let mut rng = TestRng(0x1234_5678_9ABC_DEF1);
    assert_eq!(
        encrypt_document(source, options(b"", &mut rng)).err(),
        Some(PdfError::PasswordRequired)
    );
}
