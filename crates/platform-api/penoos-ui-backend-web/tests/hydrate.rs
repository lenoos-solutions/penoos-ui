//! Hydration in a real browser: server HTML in, interactive view out.
#![cfg(target_arch = "wasm32")]

use penoos_ui_backend_web::{Mode, View, hydrate, read_data};
use penoos_ui_macros::view;
use penoos_ui_reactive::Signal;
use penoos_ui_ssr::{Document, render_to_string};
use penoos_ui_view::{Renderer, Shared};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

/// Runs a `view!` closure with `r`. The signature tells the compiler which renderer it builds for.
fn apply<R: Renderer>(r: &Shared<R>, view: impl FnOnce(&Shared<R>) -> R::Node) -> R::Node {
    view(r)
}

/// A counter that shows its label from the server's data and counts clicks.
struct Counter {
    label: &'static str,
}

impl View for Counter {
    fn build<R: Renderer>(&self, r: &Shared<R>) -> R::Node {
        let count = Signal::new(0);
        let label = self.label;
        apply(
            r,
            view! {
                <button class="counter" on:click={move || count.update(|c| *c += 1)}>
                    {label} ": " {count.get()}
                </button>
            },
        )
    }
}

/// A container that holds `html`, as the server sent it.
fn container(html: &str) -> Element {
    let document = web_sys::window().unwrap().document().unwrap();
    let element = document.create_element("div").unwrap();
    element.set_id("app");
    element.set_inner_html(html);
    document.body().unwrap().append_child(&element).unwrap();
    element
}

#[wasm_bindgen_test]
fn matching_server_html_hydrates_and_becomes_interactive() {
    let server = render_to_string(|r| Counter { label: "Clicks" }.build(r)).html;
    let app = container(&server);
    assert_eq!(app.text_content().as_deref(), Some("Clicks: 0"));

    let hydrated = hydrate(&app, &Counter { label: "Clicks" }, Mode::Dev)
        .unwrap_or_else(|m| panic!("unexpected mismatch at {}", m.path));
    assert!(hydrated.mismatch.is_none());

    let button: HtmlElement = app.first_element_child().unwrap().dyn_into().unwrap();
    assert_eq!(button.class_name(), "counter");
    button.click();
    button.click();
    assert_eq!(app.text_content().as_deref(), Some("Clicks: 2"));
}

#[wasm_bindgen_test]
fn a_mismatch_is_reported_with_its_path_in_dev_and_leaves_the_page_alone() {
    let server = render_to_string(|r| Counter { label: "Old" }.build(r)).html;
    let app = container(&server);

    let error = match hydrate(&app, &Counter { label: "New" }, Mode::Dev) {
        Ok(_) => panic!("the labels differ, so hydration must fail"),
        Err(error) => error,
    };
    assert!(
        error.path.starts_with("div#app > BUTTON:nth-child(1)"),
        "{}",
        error.path
    );
    assert!(error.server.contains("Old") && error.client.contains("New"));
    assert_eq!(
        app.text_content().as_deref(),
        Some("Old: 0"),
        "dev mode touches nothing"
    );
}

#[wasm_bindgen_test]
fn a_mismatch_falls_back_to_the_client_view_in_production() {
    let server = render_to_string(|r| Counter { label: "Old" }.build(r)).html;
    let app = container(&server);

    let hydrated = hydrate(&app, &Counter { label: "New" }, Mode::Production)
        .ok()
        .unwrap();
    assert!(hydrated.mismatch.is_some());
    assert_eq!(app.text_content().as_deref(), Some("New: 0"));
    let button: HtmlElement = app.first_element_child().unwrap().dyn_into().unwrap();
    button.click();
    assert_eq!(app.text_content().as_deref(), Some("New: 1"));
}

#[wasm_bindgen_test]
fn an_extra_server_node_is_a_mismatch() {
    let app = container("<button class=\"counter\">Clicks: <!--s-->0</button><p>extra</p>");
    let result = hydrate(&app, &Counter { label: "Clicks" }, Mode::Dev);
    assert!(result.is_err());
}

#[wasm_bindgen_test]
fn loader_data_embedded_by_the_server_is_readable() {
    use penoos_ui_json::parse;
    let page = Document::new()
        .data("user", parse(r#"{"name":"</script><b>Ada"}"#).unwrap())
        .render("")
        .unwrap();
    // Parse the document the way the browser would, then read its data element.
    let document = web_sys::window().unwrap().document().unwrap();
    let holder = document.create_element("div").unwrap();
    let start = page.find("<script").unwrap();
    let end = page.find("</script>").unwrap() + "</script>".len();
    holder.set_inner_html(&page[start..end]);
    let script = holder.first_element_child().unwrap();
    // `innerHTML` never runs a script, so the data element only has to be in the page.
    document.body().unwrap().append_child(&script).unwrap();

    let user = read_data("user").expect("the data is there");
    assert_eq!(
        user.get("name").and_then(|v| v.as_str()),
        Some("</script><b>Ada")
    );
    assert!(read_data("missing").is_none());
}
