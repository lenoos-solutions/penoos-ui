//! Browser test: the gallery builds in headless Chrome, and search and the category filter
//! change the list.
#![cfg(target_arch = "wasm32")]

use penoos_ui_component_gallery::catalog::ENTRIES;
use penoos_ui_component_gallery::page::mount_gallery;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

fn cards(document: &web_sys::Document) -> u32 {
    document
        .query_selector_all("[data-component]")
        .expect("the selector is valid")
        .length()
}

#[wasm_bindgen_test]
fn search_and_category_change_the_list() {
    let document = web_sys::window().unwrap().document().unwrap();
    let host = document.create_element("div").unwrap();
    document.body().unwrap().append_child(&host).unwrap();

    let gallery = mount_gallery(&host.clone().into());
    assert_eq!(cards(&document), ENTRIES.len() as u32);

    gallery.query.set("date".to_string());
    assert_eq!(cards(&document), 1);

    gallery.query.set("no such component".to_string());
    assert_eq!(cards(&document), 0);

    gallery.query.set(String::new());
    gallery.category.set("Loading".to_string());
    assert_eq!(cards(&document), 3);
}
