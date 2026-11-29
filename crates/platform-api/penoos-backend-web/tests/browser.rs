//! Browser tests for the DOM renderer. They run in headless Chrome through
//! `wasm-bindgen-test-runner`.
#![cfg(target_arch = "wasm32")]

use penoos_backend_web::WebRenderer;
use penoos_reactive::{Scope, Signal};
use penoos_view::{
    append_child, create_element, create_text, for_each, insert_before, mount, remove_child,
    set_attribute, set_class, set_text, show,
};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Element, Node};

wasm_bindgen_test_configure!(run_in_browser);

/// Creates a host element in the document body. The test attaches the built nodes to it.
fn host() -> Element {
    let document = web_sys::window().unwrap().document().unwrap();
    let host = document.create_element("div").unwrap();
    document.body().unwrap().append_child(&host).unwrap();
    host
}

fn renderer() -> WebRenderer {
    WebRenderer::new().expect("a browser document is available")
}

#[wasm_bindgen_test]
fn creates_elements_text_attributes_and_classes() {
    let host = host();
    let m = mount(
        |r| {
            let root = create_element(r, "p");
            set_attribute(r, &root, "data-id", "7");
            set_class(r, &root, "lead", true);
            set_class(r, &root, "lead", false);
            set_class(r, &root, "wide", true);
            let text = create_text(r, "hello");
            append_child(r, &root, &text);
            set_text(r, &text, "bye");
            root
        },
        renderer(),
    );
    host.append_child(&m.root).unwrap();

    let p: Element = m.root.clone().dyn_into().unwrap();
    assert_eq!(p.tag_name(), "P");
    assert_eq!(p.get_attribute("data-id").as_deref(), Some("7"));
    assert!(!p.class_list().contains("lead"));
    assert!(p.class_list().contains("wide"));
    assert_eq!(p.text_content().as_deref(), Some("bye"));
}

#[wasm_bindgen_test]
fn event_listener_runs_the_handler_on_click() {
    let host = host();
    let clicks = Signal::new(0);
    let m = mount(
        |r| {
            let button = create_element(r, "button");
            penoos_view::add_listener(
                r,
                &button,
                "click",
                Box::new(move || clicks.update(|c| *c += 1)),
            );
            button
        },
        renderer(),
    );
    host.append_child(&m.root).unwrap();
    let button: web_sys::HtmlElement = m.root.clone().dyn_into().unwrap();
    button.click();
    button.click();
    assert_eq!(clicks.get(), 2);
    assert_eq!(m.renderer.borrow().listener_count(), 1);
}

#[wasm_bindgen_test]
fn removing_a_subtree_releases_its_listeners() {
    let host = host();
    let clicks = Signal::new(0u32);
    let m = mount(
        |r| {
            let root = create_element(r, "div");
            let inner = create_element(r, "button");
            let c = clicks;
            penoos_view::add_listener(r, &inner, "click", Box::new(move || c.update(|n| *n += 1)));
            append_child(r, &root, &inner);
            let kept = create_element(r, "button");
            penoos_view::add_listener(r, &kept, "click", Box::new(|| {}));
            append_child(r, &root, &kept);
            root
        },
        renderer(),
    );
    host.append_child(&m.root).unwrap();
    assert_eq!(m.renderer.borrow().listener_count(), 2);

    let inner = m.root.first_child().unwrap();
    remove_child(&m.renderer, &m.root, &inner);
    assert_eq!(m.renderer.borrow().listener_count(), 1);

    let removed: web_sys::HtmlElement = inner.dyn_into().unwrap();
    removed.click();
    assert_eq!(clicks.get(), 0);
}

#[wasm_bindgen_test]
fn insert_before_and_remove_child_order_the_dom() {
    let host = host();
    let m = mount(
        |r| {
            let root = create_element(r, "div");
            let a = create_text(r, "a");
            let c = create_text(r, "c");
            append_child(r, &root, &a);
            append_child(r, &root, &c);
            let b = create_text(r, "b");
            insert_before(r, &root, &b, Some(&c));
            remove_child(r, &root, &a);
            insert_before(r, &root, &a, None);
            root
        },
        renderer(),
    );
    host.append_child(&m.root).unwrap();
    assert_eq!(m.root.text_content().as_deref(), Some("bca"));
}

#[wasm_bindgen_test]
fn show_adds_and_removes_nodes_in_the_dom() {
    let host = host();
    let scope = Scope::new();
    let flag = Signal::new(false);
    scope.run(|| {
        let m = mount(
            |r| {
                let root = create_element(r, "div");
                show(r, &root, move || flag.get(), |r| create_text(r, "shown"));
                root
            },
            renderer(),
        );
        host.append_child(&m.root).unwrap();
        let root: &Node = &m.root;
        assert_eq!(root.text_content().as_deref(), Some(""));

        flag.set(true);
        assert_eq!(root.text_content().as_deref(), Some("shown"));
        flag.set(false);
        assert_eq!(root.text_content().as_deref(), Some(""));
    });
    scope.dispose();
}

#[wasm_bindgen_test]
fn keyed_list_reorders_real_nodes() {
    let host = host();
    let scope = Scope::new();
    let items = Signal::new(vec!["a", "b", "c"]);
    scope.run(|| {
        let m = mount(
            |r| {
                let root = create_element(r, "ul");
                for_each(
                    r,
                    &root,
                    move || items.get(),
                    |item| *item,
                    |r, item| {
                        let li = create_element(r, "li");
                        let text = create_text(r, item);
                        append_child(r, &li, &text);
                        li
                    },
                );
                root
            },
            renderer(),
        );
        host.append_child(&m.root).unwrap();
        assert_eq!(m.root.text_content().as_deref(), Some("abc"));

        items.set(vec!["c", "a", "d"]);
        assert_eq!(m.root.text_content().as_deref(), Some("cad"));
    });
    scope.dispose();
}
