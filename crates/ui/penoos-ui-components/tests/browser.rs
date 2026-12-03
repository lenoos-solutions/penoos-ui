//! The components in a real browser: the token stylesheet and the component stylesheet are
//! loaded, and computed styles are checked. This is the visual check for dark mode, right-to-left,
//! focus, and contrast that host tests cannot do.
#![cfg(target_arch = "wasm32")]

use penoos_ui_backend_web::WebRenderer;
use penoos_ui_components::{ButtonProps, ButtonVariant, CSS, ToggleProps, button, switch};
use penoos_ui_reactive::Signal;
use penoos_ui_tokens::{Theme, to_css};
use penoos_ui_view::{Model, mount};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

fn document() -> web_sys::Document {
    web_sys::window().unwrap().document().unwrap()
}

/// Loads the token and component stylesheets once per test page.
fn load_styles() {
    let document = document();
    if document.get_element_by_id("penoos-test-styles").is_some() {
        return;
    }
    let style = document.create_element("style").unwrap();
    style.set_id("penoos-test-styles");
    style.set_text_content(Some(&format!("{}\n{}", to_css(&Theme::builtin()), CSS)));
    document.body().unwrap().append_child(&style).unwrap();
}

fn computed(element: &Element, property: &str) -> String {
    web_sys::window()
        .unwrap()
        .get_computed_style(element)
        .unwrap()
        .unwrap()
        .get_property_value(property)
        .unwrap()
}

/// A host element for one test, with an explicit theme and direction.
fn host(theme: &str, dir: &str) -> Element {
    load_styles();
    let host = document().create_element("div").unwrap();
    host.set_attribute("data-theme", theme).unwrap();
    host.set_attribute("dir", dir).unwrap();
    // The token stylesheet sets variables on `[data-theme]`, so the host carries the mode.
    host.set_attribute(
        "style",
        "background: var(--penoos-color-surface); color: var(--penoos-color-text-primary);",
    )
    .unwrap();
    document().body().unwrap().append_child(&host).unwrap();
    host
}

/// Parses `rgb(r, g, b)` or `rgba(r, g, b, a)`.
fn rgb(text: &str) -> (f64, f64, f64) {
    let inner = text.split('(').nth(1).unwrap().trim_end_matches(')');
    let parts: Vec<f64> = inner
        .split(',')
        .map(|p| p.trim().parse().unwrap())
        .collect();
    (parts[0], parts[1], parts[2])
}

fn luminance((r, g, b): (f64, f64, f64)) -> f64 {
    let channel = |v: f64| {
        let c = v / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

fn contrast(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[wasm_bindgen_test]
fn the_button_takes_its_colors_from_the_tokens_in_light_and_dark() {
    for (theme, accent) in [
        ("light", (37.0, 99.0, 235.0)),
        ("dark", (96.0, 165.0, 250.0)),
    ] {
        let host = host(theme, "ltr");
        let m = mount(
            |r| button(r, ButtonProps::new("Save")),
            WebRenderer::new().unwrap(),
        );
        host.append_child(&m.root).unwrap();
        let button: Element = m.root.clone().dyn_into().unwrap();
        assert_eq!(
            rgb(&computed(&button, "background-color")),
            accent,
            "{theme}"
        );
    }
}

#[wasm_bindgen_test]
fn every_button_variant_meets_text_contrast_in_both_themes() {
    for theme in ["light", "dark"] {
        for variant in [
            ButtonVariant::Default,
            ButtonVariant::Outline,
            ButtonVariant::Ghost,
            ButtonVariant::Destructive,
        ] {
            let host = host(theme, "ltr");
            let m = mount(
                |r| button(r, ButtonProps::new("Label").variant(variant)),
                WebRenderer::new().unwrap(),
            );
            host.append_child(&m.root).unwrap();
            let element: Element = m.root.clone().dyn_into().unwrap();
            let text = rgb(&computed(&element, "color"));
            let mut background = computed(&element, "background-color");
            if background.contains("rgba(0, 0, 0, 0)") {
                // Transparent buttons sit on the host's surface.
                background = computed(&host, "background-color");
            }
            let ratio = contrast(text, rgb(&background));
            assert!(ratio >= 4.5, "{variant:?} on {theme}: contrast {ratio:.2}");
        }
    }
}

#[wasm_bindgen_test]
fn controls_are_at_least_as_large_as_the_target_minimum() {
    let host = host("light", "ltr");
    let m = mount(
        |r| button(r, ButtonProps::new("Go")),
        WebRenderer::new().unwrap(),
    );
    host.append_child(&m.root).unwrap();
    let element: HtmlElement = m.root.clone().dyn_into().unwrap();
    let rect = element.get_bounding_client_rect();
    assert!(
        rect.height() >= 24.0 && rect.width() >= 24.0,
        "{}x{}",
        rect.width(),
        rect.height()
    );
    assert_eq!(computed(&element, "min-height"), "44px");
}

#[wasm_bindgen_test]
fn a_focused_button_shows_the_focus_ring() {
    let host = host("light", "ltr");
    let m = mount(
        |r| button(r, ButtonProps::new("Go")),
        WebRenderer::new().unwrap(),
    );
    host.append_child(&m.root).unwrap();
    let element: HtmlElement = m.root.clone().dyn_into().unwrap();
    element.focus().unwrap();
    assert_eq!(computed(&element, "outline-style"), "solid");
    assert_eq!(computed(&element, "outline-width"), "2px");
    assert_eq!(
        rgb(&computed(&element, "outline-color")),
        (29.0, 78.0, 216.0)
    );
}

#[wasm_bindgen_test]
fn the_switch_thumb_moves_toward_the_end_in_both_directions() {
    for (dir, expected) in [
        ("ltr", "matrix(1, 0, 0, 1, 20, 0)"),
        ("rtl", "matrix(1, 0, 0, 1, -20, 0)"),
    ] {
        let host = host("light", dir);
        let on = Signal::new(true);
        let m = mount(
            |r| switch(r, ToggleProps::new("s", "Dark mode", Model::new(on))),
            WebRenderer::new().unwrap(),
        );
        host.append_child(&m.root).unwrap();
        let wrapper: Element = m.root.clone().dyn_into().unwrap();
        let thumb = wrapper
            .query_selector(".penoos-toggle__mark")
            .unwrap()
            .unwrap();
        assert_eq!(computed(&thumb, "transform"), expected, "{dir}");
        let control = wrapper.query_selector("button").unwrap().unwrap();
        assert_eq!(
            control.get_attribute("aria-checked").as_deref(),
            Some("true")
        );
    }
}

/// Removing a chip with Backspace in a real DOM disposes the handler that is running. It must
/// not panic, must shrink the list, and must move focus to the chip that takes its place.
#[wasm_bindgen_test]
fn backspace_removes_a_chip_in_a_real_dom_and_moves_focus() {
    use penoos_ui_components::{ChipsProps, chips};
    let items = Signal::new(vec!["Rust".to_owned(), "UI".to_owned(), "Wasm".to_owned()]);
    let host = host("light", "ltr");
    let m = mount(
        |r| chips(r, ChipsProps::new("Tags", Model::new(items))),
        WebRenderer::new().unwrap(),
    );
    host.append_child(&m.root).unwrap();
    let first = host.query_selector("li").unwrap().unwrap();
    let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
        "keydown",
        web_sys::KeyboardEventInit::new()
            .key("Backspace")
            .bubbles(true)
            .cancelable(true),
    )
    .unwrap();
    first.dispatch_event(&event).unwrap();
    assert_eq!(items.get().len(), 2);
    let focused = document().active_element().unwrap();
    assert_eq!(
        focused
            .text_content()
            .unwrap_or_default()
            .trim_end_matches('×')
            .trim(),
        "UI"
    );
    assert!(event.default_prevented());
}

#[wasm_bindgen_test]
fn tab_on_the_last_control_of_a_dialog_wraps_to_the_first_in_a_real_dom() {
    use penoos_ui_components::{DialogProps, dialog};
    use penoos_ui_view::{Slot, append_child, create_element};
    let open = Signal::new(true);
    let host = host("light", "ltr");
    let body = Slot::new(|r| {
        let inner = create_element(r, "div");
        for _ in 0..2 {
            let button = create_element(r, "button");
            append_child(r, &inner, &button);
        }
        inner
    });
    let m = mount(
        |r| dialog(r, DialogProps::new("dlg", "Title", open), &body),
        WebRenderer::new().unwrap(),
    );
    host.append_child(&m.root).unwrap();
    let buttons = host.query_selector_all("button").unwrap();
    let first: HtmlElement = buttons.item(0).unwrap().dyn_into().unwrap();
    let last: HtmlElement = buttons.item(1).unwrap().dyn_into().unwrap();
    last.focus().unwrap();
    let event = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(
        "keydown",
        web_sys::KeyboardEventInit::new()
            .key("Tab")
            .bubbles(true)
            .cancelable(true),
    )
    .unwrap();
    m.root.dispatch_event(&event).unwrap();
    assert!(event.default_prevented());
    assert!(
        document()
            .active_element()
            .unwrap()
            .is_same_node(Some(&first))
    );
}

#[wasm_bindgen_test]
fn a_real_press_outside_a_dialog_closes_it_through_the_pointer_port() {
    use penoos_ui_components::{DialogProps, dialog};
    use penoos_ui_platform::Pointer;
    use penoos_ui_view::{Slot, create_text};
    use penoos_ui_web_api::WebPointer;
    use std::rc::Rc;

    let open = Signal::new(true);
    let pointer = Rc::new(WebPointer::new());
    let props = DialogProps::new("dlg", "Title", open)
        .on_close(move || open.set(false))
        .close_on_outside_press(pointer.clone() as Rc<dyn Pointer<Target = web_sys::Node>>);
    let body = Slot::new(|r| create_text(r, "body"));
    let m = mount(|r| dialog(r, props, &body), WebRenderer::new().unwrap());
    let page = host("light", "ltr");
    page.append_child(&m.root).unwrap();
    let outside = document().create_element("div").unwrap();
    document().body().unwrap().append_child(&outside).unwrap();

    let press = |target: &web_sys::EventTarget| {
        let init = web_sys::PointerEventInit::new();
        init.set_bubbles(true);
        let event = web_sys::PointerEvent::new_with_event_init_dict("pointerdown", &init).unwrap();
        target.dispatch_event(&event).unwrap();
    };
    press(m.root.as_ref());
    assert!(open.get(), "a press inside the dialog keeps it open");
    press(outside.as_ref());
    assert!(!open.get());
}

#[wasm_bindgen_test]
fn arrow_down_past_the_rendered_rows_scrolls_and_focuses_the_next_row() {
    use penoos_ui_components::{DataColumn, DataGridProps, data_grid};

    let rows: Vec<String> = (0..100).map(|i| format!("Row {i}")).collect();
    let columns = vec![DataColumn::new("Name", |row: &String| row.clone())];
    let scroll = Signal::new(0.0);
    let scroll_for_grid = scroll.clone();
    let m = mount(
        move |r| {
            let props = DataGridProps::new(columns, rows)
                .page_size(100)
                .virtualized(20.0, 100.0, scroll_for_grid);
            data_grid(r, props)
        },
        WebRenderer::new().unwrap(),
    );
    let page = host("light", "ltr");
    page.append_child(&m.root).unwrap();

    let document = web_sys::window().unwrap().document().unwrap();
    let first: HtmlElement = page
        .query_selector("tbody td")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();
    first.focus().unwrap();

    let press = |name: &str| {
        let init = web_sys::KeyboardEventInit::new();
        init.set_key(name);
        init.set_bubbles(true);
        let event =
            web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
        document
            .active_element()
            .expect("a cell has focus")
            .dispatch_event(&event)
            .unwrap();
    };
    for _ in 0..8 {
        press("ArrowDown");
    }

    assert_eq!(
        scroll.get(),
        80.0,
        "row 8 is scrolled to the bottom of the viewport"
    );
    let focused = document.active_element().expect("a cell has focus");
    let row = focused
        .closest("tr")
        .unwrap()
        .expect("the cell is in a row");
    assert_eq!(row.get_attribute("aria-rowindex").as_deref(), Some("10"));
}

#[wasm_bindgen_test]
fn arrow_keys_move_real_focus_between_grid_cells() {
    use penoos_ui_components::{DataColumn, DataGridProps, data_grid};

    struct Row {
        name: &'static str,
        city: &'static str,
    }
    let rows = vec![
        Row {
            name: "Ann",
            city: "Paris",
        },
        Row {
            name: "Ben",
            city: "Tehran",
        },
    ];
    let columns = vec![
        DataColumn::new("Name", |row: &Row| row.name.to_owned()),
        DataColumn::new("City", |row: &Row| row.city.to_owned()),
    ];
    let m = mount(
        |r| data_grid(r, DataGridProps::new(columns, rows).caption("People")),
        WebRenderer::new().unwrap(),
    );
    let page = host("light", "ltr");
    page.append_child(&m.root).unwrap();

    let body_cell = |row: u32, column: u32| -> web_sys::Element {
        let cells = page.query_selector_all("tbody tr").unwrap();
        let tr: Element = cells.item(row).unwrap().dyn_into().unwrap();
        let tds = tr.query_selector_all("td").unwrap();
        tds.item(column).unwrap().dyn_into().unwrap()
    };
    let first = body_cell(0, 0);
    first.dyn_ref::<HtmlElement>().unwrap().focus().unwrap();

    let key = |name: &str| {
        let init = web_sys::KeyboardEventInit::new();
        init.set_key(name);
        init.set_bubbles(true);
        let event =
            web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
        first.dispatch_event(&event).unwrap();
    };
    key("ArrowRight");
    assert!(
        document()
            .active_element()
            .unwrap()
            .is_same_node(Some(&body_cell(0, 1)))
    );
    key("ArrowDown");
    assert!(
        document()
            .active_element()
            .unwrap()
            .is_same_node(Some(&body_cell(1, 1)))
    );
    assert_eq!(
        body_cell(1, 1).get_attribute("tabindex").as_deref(),
        Some("0")
    );
    assert_eq!(
        body_cell(0, 0).get_attribute("tabindex").as_deref(),
        Some("-1")
    );
}

#[wasm_bindgen_test]
fn enter_in_a_grid_editor_commits_once_and_does_not_reopen_the_editor() {
    use penoos_ui_components::{DataColumn, DataGridProps, data_grid};
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Note {
        text: String,
    }
    let edits = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&edits);
    let columns = vec![
        DataColumn::new("Text", |n: &Note| n.text.clone())
            .editable(|n: &mut Note, v: &str| n.text = v.to_owned()),
    ];
    let notes = vec![Note {
        text: "first".to_owned(),
    }];
    let m = mount(
        |r| {
            let props = DataGridProps::new(columns, notes).on_edit(move |row, col, text| {
                log.borrow_mut().push((row, col, text.to_owned()));
            });
            data_grid(r, props)
        },
        WebRenderer::new().unwrap(),
    );
    let page = host("light", "ltr");
    page.append_child(&m.root).unwrap();
    let cell: HtmlElement = page
        .query_selector("tbody td")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();
    cell.focus().unwrap();

    let key = |target: &web_sys::Element, name: &str| {
        let init = web_sys::KeyboardEventInit::new();
        init.set_key(name);
        init.set_bubbles(true);
        init.set_cancelable(true);
        let event =
            web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
        target.dispatch_event(&event).unwrap();
    };
    key(&cell, "Enter");
    let input: web_sys::HtmlInputElement = page
        .query_selector(".penoos-data-grid__editor")
        .unwrap()
        .expect("Enter opens the editor")
        .dyn_into()
        .unwrap();
    input.set_value("changed");
    key(&input, "Enter");

    assert_eq!(*edits.borrow(), [(0, 0, "changed".to_owned())]);
    assert!(
        page.query_selector(".penoos-data-grid__editor")
            .unwrap()
            .is_none(),
        "the Enter that committed the edit must not open a new editor"
    );
}
