//! Browser tests for the DOM renderer. They run in headless Chrome through
//! `wasm-bindgen-test-runner`.
#![cfg(target_arch = "wasm32")]

use penoos_ui_backend_web::WebRenderer;
use penoos_ui_reactive::{Scope, Signal};
use penoos_ui_view::{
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
            penoos_ui_view::add_listener(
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
            penoos_ui_view::add_listener(
                r,
                &inner,
                "click",
                Box::new(move || c.update(|n| *n += 1)),
            );
            append_child(r, &root, &inner);
            let kept = create_element(r, "button");
            penoos_ui_view::add_listener(r, &kept, "click", Box::new(|| {}));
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

#[wasm_bindgen_test]
fn disposing_the_scope_removes_listeners_from_the_page() {
    let host = host();
    let clicks = Signal::new(0);
    let scope = Scope::new();
    let m = scope.run(|| {
        mount(
            |r| {
                let button = create_element(r, "button");
                penoos_ui_view::add_listener(
                    r,
                    &button,
                    "click",
                    Box::new(move || clicks.update(|n| *n += 1)),
                );
                button
            },
            renderer(),
        )
    });
    host.append_child(&m.root).unwrap();
    let button: web_sys::HtmlElement = m.root.clone().dyn_into().unwrap();
    button.click();
    assert_eq!(clicks.get(), 1);
    assert_eq!(m.renderer.borrow().listener_count(), 1);

    scope.dispose();
    button.click();

    assert_eq!(clicks.get(), 1, "the listener is gone");
    assert_eq!(m.renderer.borrow().listener_count(), 0);
}

#[wasm_bindgen_test]
fn model_binding_reads_and_writes_a_real_input() {
    let host = host();
    let text = Signal::new(String::from("one"));
    let model = penoos_ui_view::Model::new(text);
    let m = mount(
        |r| {
            let input = create_element(r, "input");
            penoos_ui_view::bind_model(r, &input, model);
            input
        },
        renderer(),
    );
    host.append_child(&m.root).unwrap();
    let input: web_sys::HtmlInputElement = m.root.clone().dyn_into().unwrap();
    assert_eq!(input.value(), "one");

    model.set(String::from("two"));
    assert_eq!(input.value(), "two");

    input.set_value("typed");
    let event = web_sys::Event::new("input").unwrap();
    input.dispatch_event(&event).unwrap();
    assert_eq!(text.get(), "typed");
}

#[wasm_bindgen_test]
fn style_property_is_set_and_removed() {
    let host = host();
    let m = mount(
        |r| {
            let div = create_element(r, "div");
            penoos_ui_view::set_style(r, &div, "display", "none");
            div
        },
        renderer(),
    );
    host.append_child(&m.root).unwrap();
    let div: web_sys::HtmlElement = m.root.clone().dyn_into().unwrap();
    assert_eq!(div.style().get_property_value("display").unwrap(), "none");

    penoos_ui_view::set_style(&m.renderer, &m.root, "display", "");
    assert_eq!(div.style().get_property_value("display").unwrap(), "");
}

/// The 1000-row list benchmark against the real DOM. The budget is loose because it runs an
/// unoptimized wasm build; it catches complexity regressions, not small slowdowns.
#[wasm_bindgen_test]
fn one_thousand_rows_build_and_clear_within_budget() {
    let host = host();
    let scope = Scope::new();
    let items = Signal::new(Vec::<u32>::new());
    scope.run(|| {
        let m = mount(
            |r| {
                let table = create_element(r, "tbody");
                for_each(
                    r,
                    &table,
                    move || items.get(),
                    |id| *id,
                    |r, id| {
                        let tr = create_element(r, "tr");
                        let td = create_element(r, "td");
                        append_child(r, &td, &create_text(r, &format!("row {id}")));
                        append_child(r, &tr, &td);
                        penoos_ui_view::add_listener(r, &tr, "click", Box::new(|| {}));
                        tr
                    },
                );
                table
            },
            renderer(),
        );
        host.append_child(&m.root).unwrap();

        let start = js_sys::Date::now();
        items.set((0..1000).collect());
        let create_ms = js_sys::Date::now() - start;
        assert_eq!(m.root.child_nodes().length(), 1001);

        let start = js_sys::Date::now();
        items.set(Vec::new());
        let clear_ms = js_sys::Date::now() - start;
        assert_eq!(m.renderer.borrow().listener_count(), 0);

        web_sys::console::log_1(
            &format!("create 1000 rows {create_ms} ms, clear {clear_ms} ms").into(),
        );
        assert!(create_ms < 1000.0, "create took {create_ms} ms");
        assert!(clear_ms < 1000.0, "clear took {clear_ms} ms");
    });
    scope.dispose();
}

#[wasm_bindgen_test]
fn browser_history_pushes_replaces_and_follows_popstate() {
    use penoos_ui_backend_web::{BrowserHistory, follow_popstate};
    use penoos_ui_router::{Outcome, RouteSpec, RouteTable, Router};

    let window = web_sys::window().unwrap();
    let start = window.location().pathname().unwrap();
    let mut table = RouteTable::<()>::new();
    for path in ["/", "/a", "/b", "/c", &start] {
        let _ = table.add(RouteSpec::new(path));
    }
    let router = Router::new(table, BrowserHistory::new().unwrap());
    let _listener = follow_popstate(&router).expect("a window");

    assert_eq!(router.navigate("/a?x=1"), Outcome::Navigated);
    assert_eq!(window.location().pathname().unwrap(), "/a");
    assert_eq!(window.location().search().unwrap(), "?x=1");

    router.replace("/b");
    assert_eq!(window.location().pathname().unwrap(), "/b");

    // Move the URL behind the router's back, then raise the event the browser would.
    window
        .history()
        .unwrap()
        .replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some("/c"))
        .unwrap();
    let event = web_sys::PopStateEvent::new("popstate").unwrap();
    window.dispatch_event(&event).unwrap();
    assert_eq!(router.current().location.path(), "/c");

    // Put the test page's own URL back for the other tests.
    router.replace(&start);
}

#[wasm_bindgen_test]
fn media_queries_become_signals_and_clean_up() {
    use penoos_ui_backend_web::WebMedia;
    use penoos_ui_providers::{MediaSource, use_media_query};
    use std::rc::Rc;

    let media: Rc<dyn MediaSource> = Rc::new(WebMedia);
    let scope = Scope::new();
    let (wide, never) = scope.run(|| {
        (
            use_media_query(&media, "(min-width: 1px)"),
            use_media_query(&media, "(min-width: 100000px)"),
        )
    });
    assert!(wide.get());
    assert!(!never.get());
    assert!(!media.matches("(min-width: 100000px)"));
    scope.dispose();
}
