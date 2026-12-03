//! Optional content (layers): defaults from `/D`, visibility of marked content, membership
//! policies, and the display list and text that the visibility controls.

mod common;

use common::{obj, one_page, stream};
use penoos_ui_pdf_core::{
    DisplayItem, DisplayList, Document, Layer, Limits, display_list, display_list_with_layers,
    page_text,
};

/// One page with two layers. `Notes` is off by default. The page draws a blue rectangle in
/// `Background`, a red one in `Notes`, a green one in an `AllOn` membership of both, a black one in
/// an `AnyOn` membership, a magenta Form XObject that is in `Notes`, and the text "Secret" in
/// `Notes` next to the visible text "Public".
fn layered_pdf() -> Vec<u8> {
    let content = b"/OC /Bg BDC 0 0 1 rg 10 10 50 50 re f EMC\n\
        /OC /Notes BDC 1 0 0 rg 100 100 50 50 re f EMC\n\
        /OC /All BDC 0 1 0 rg 200 200 50 50 re f EMC\n\
        /OC /Any BDC 0 0 0 rg 300 300 50 50 re f EMC\n\
        /OC /Notes BDC BT /F1 12 Tf 100 300 Td (Secret) Tj ET EMC\n\
        BT /F1 12 Tf 20 700 Td (Public) Tj ET\n\
        q /Fm Do Q";
    one_page(
        "/OCProperties << /OCGs [5 0 R 6 0 R] /D << /OFF [6 0 R] >> >>",
        "/Resources << /Properties << /Bg 5 0 R /Notes 6 0 R /All 7 0 R /Any 8 0 R >> \
         /Font << /F1 9 0 R >> /XObject << /Fm 10 0 R >> >>",
        content,
        vec![
            obj("<< /Type /OCG /Name (Background) >>"),
            obj("<< /Type /OCG /Name (Notes) >>"),
            obj("<< /Type /OCMD /OCGs [5 0 R 6 0 R] /P /AllOn >>"),
            obj("<< /Type /OCMD /OCGs [5 0 R 6 0 R] >>"),
            obj("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"),
            stream(
                "/Type /XObject /Subtype /Form /BBox [0 0 612 792] /OC 6 0 R",
                b"1 0 1 rg 400 400 20 20 re f",
            ),
        ],
    )
}

/// The fill colours of the filled paths, in painting order, as `[r, g, b]`.
fn fills(list: &DisplayList) -> Vec<[f64; 3]> {
    list.items
        .iter()
        .filter_map(|item| match item {
            DisplayItem::Path {
                fill_color, paint, ..
            } if paint.fill => Some([fill_color.r, fill_color.g, fill_color.b]),
            _ => None,
        })
        .collect()
}

const BLUE: [f64; 3] = [0.0, 0.0, 1.0];
const RED: [f64; 3] = [1.0, 0.0, 0.0];
const GREEN: [f64; 3] = [0.0, 1.0, 0.0];
const BLACK: [f64; 3] = [0.0, 0.0, 0.0];
const MAGENTA: [f64; 3] = [1.0, 0.0, 1.0];

#[test]
fn layers_take_their_names_and_default_visibility_from_d() {
    let bytes = layered_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    assert_eq!(
        doc.layers(),
        vec![
            Layer {
                name: "Background".to_owned(),
                visible: true,
            },
            Layer {
                name: "Notes".to_owned(),
                visible: false,
            },
        ]
    );
}

#[test]
fn default_display_list_hides_the_groups_that_are_off() {
    let bytes = layered_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    // Notes is off, so its rectangle, the AllOn group, and the Form XObject are not drawn.
    assert_eq!(
        fills(&display_list(&doc, 0, &Limits::default()).unwrap()),
        vec![BLUE, BLACK]
    );
}

#[test]
fn layer_overrides_show_and_hide_content_in_the_display_list() {
    let bytes = layered_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let limits = Limits::default();
    let all_on = display_list_with_layers(&doc, 0, &limits, &[true, true]).unwrap();
    assert_eq!(fills(&all_on), vec![BLUE, RED, GREEN, BLACK, MAGENTA]);

    let background_off = display_list_with_layers(&doc, 0, &limits, &[false, true]).unwrap();
    assert_eq!(fills(&background_off), vec![RED, BLACK, MAGENTA]);
}

#[test]
fn hidden_layers_are_not_extracted_as_text() {
    let bytes = layered_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let text = page_text(&doc, 0, &Limits::default()).unwrap();
    assert!(text.text.contains("Public"));
    assert!(!text.text.contains("Secret"));
}

#[test]
fn turning_the_limit_off_draws_every_layer() {
    let bytes = layered_pdf();
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    let limits = Limits {
        honor_optional_content: false,
        ..Limits::default()
    };
    assert_eq!(
        fills(&display_list(&doc, 0, &limits).unwrap()),
        vec![BLUE, RED, GREEN, BLACK, MAGENTA]
    );
    let text = page_text(&doc, 0, &limits).unwrap();
    assert!(text.text.contains("Secret"));
}
