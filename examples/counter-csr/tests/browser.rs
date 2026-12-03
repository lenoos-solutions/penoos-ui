//! Browser test for the counter. It clicks the real button and checks the text.
#![cfg(target_arch = "wasm32")]

use penoos_ui_counter_csr::mount_counter;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn clicking_the_button_increments_the_visible_count() {
    let document = web_sys::window().unwrap().document().unwrap();
    let host: Element = document.create_element("div").unwrap();
    document.body().unwrap().append_child(&host).unwrap();

    let mounted = mount_counter(&host);
    let button: HtmlElement = host
        .query_selector("button")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();
    assert_eq!(button.text_content().as_deref(), Some("0"));

    button.click();
    assert_eq!(button.text_content().as_deref(), Some("1"));

    button.click();
    button.click();
    assert_eq!(button.text_content().as_deref(), Some("3"));

    // The root node is the same button after every update. Only its text changed.
    let root: HtmlElement = mounted.root.clone().dyn_into().unwrap();
    assert!(root.is_same_node(Some(&button)));
}
