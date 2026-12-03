//! Form field values written as incremental updates, and the file they produce.

mod common;

use common::{obj, one_page};
use penoos_ui_pdf_core::{Document, Limits, ObjectUpdate, PdfError, write_incremental_update};

/// A one-page form with a text field `name` (value `old`) and a read-only field `locked`.
fn form_pdf() -> Vec<u8> {
    one_page(
        "/AcroForm << /Fields [5 0 R 6 0 R] >>",
        "",
        b"",
        vec![
            obj("<< /FT /Tx /T (name) /V (old) >>"),
            obj("<< /FT /Tx /T (locked) /Ff 1 /V (x) >>"),
        ],
    )
}

fn value_of(bytes: &[u8], name: &str) -> String {
    Document::open(bytes, Limits::default())
        .unwrap()
        .form_fields()
        .into_iter()
        .find(|field| field.name == name)
        .unwrap()
        .value
}

#[test]
fn a_new_value_is_appended_and_the_original_bytes_are_kept() {
    let original = form_pdf();
    let doc = Document::open(&original, Limits::default()).unwrap();
    let update = doc.set_field_value("name", "Saeed").unwrap();
    assert_eq!((update.num, update.r#gen), (5, 0));

    let updated = write_incremental_update(&original, &[update]).unwrap();
    assert!(updated.starts_with(&original));
    assert_eq!(value_of(&updated, "name"), "Saeed");
    assert_eq!(value_of(&updated, "locked"), "x");
    assert_eq!(
        Document::open(&updated, Limits::default())
            .unwrap()
            .page_count()
            .unwrap(),
        1
    );
    // The original file still reads its old value.
    assert_eq!(value_of(&original, "name"), "old");
}

#[test]
fn a_second_update_chains_to_the_first_and_non_ascii_text_round_trips() {
    let original = form_pdf();
    let first = {
        let update = Document::open(&original, Limits::default())
            .unwrap()
            .set_field_value("name", "سعید")
            .unwrap();
        write_incremental_update(&original, &[update]).unwrap()
    };
    assert_eq!(value_of(&first, "name"), "سعید");

    let second = {
        let update = Document::open(&first, Limits::default())
            .unwrap()
            .set_field_value("name", "Ana")
            .unwrap();
        write_incremental_update(&first, &[update]).unwrap()
    };
    assert!(second.starts_with(&first));
    assert_eq!(value_of(&second, "name"), "Ana");
}

#[test]
fn fields_that_cannot_take_a_value_are_refused() {
    let bytes = form_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    assert!(matches!(
        doc.set_field_value("locked", "y"),
        Err(PdfError::Invalid(_))
    ));
    assert!(matches!(
        doc.set_field_value("missing", "y"),
        Err(PdfError::Invalid(_))
    ));
}

#[test]
fn encrypted_files_and_empty_updates_are_refused() {
    let encrypted = include_bytes!("fixtures/enc_r4_aes128.pdf");
    let update = ObjectUpdate {
        num: 1,
        r#gen: 0,
        body: "<< >>".to_owned(),
    };
    assert!(write_incremental_update(encrypted, &[update]).is_err());

    let original = form_pdf();
    assert!(matches!(
        write_incremental_update(&original, &[]),
        Err(PdfError::Invalid(_))
    ));
}
