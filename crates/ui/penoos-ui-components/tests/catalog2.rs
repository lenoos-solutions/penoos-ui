//! Behavior smoke tests for P1/P2 catalogue components.

use penoos_ui_components::{
    accordion, breadcrumb, carousel, chat_bubble, combobox, command_palette, dropzone, empty_state,
    kbd, multi_select, otp_input, pagination, phone_input, slider, stepper, toggle_group,
};
use penoos_view::testing::RecordingRenderer;
use penoos_view::{mount, Slot};

fn text(r: &RecordingRenderer, n: penoos_view::testing::RecordedNode) -> String {
    let mut o = String::new();
    fn w(r: &RecordingRenderer, n: penoos_view::testing::RecordedNode, o: &mut String) {
        if let Some(t) = r.text(n) {
            o.push_str(t)
        }
        for c in r.children(n) {
            w(r, *c, o)
        }
    }
    w(r, n, &mut o);
    o
}

#[test]
fn accordion_and_breadcrumb_are_semantic() {
    let a = mount(
        |r| {
            let b = Slot::new(|r| penoos_view::create_text(r, "body"));
            accordion(r, "Details", &b)
        },
        RecordingRenderer::new(),
    );
    assert_eq!(a.renderer.borrow().tag(a.root), Some("details"));
    let b = mount(
        |r| breadcrumb(r, &["Home", "Docs", "Page"]),
        RecordingRenderer::new(),
    );
    assert_eq!(b.renderer.borrow().tag(b.root), Some("nav"));
}
#[test]
fn pagination_command_palette_and_dropdowns_are_accessible() {
    let p = mount(|r| pagination(r, 2, 4), RecordingRenderer::new());
    assert_eq!(p.renderer.borrow().children(p.root).len(), 4);
    let c = mount(
        |r| command_palette(r, true, &["Save", "Open"]),
        RecordingRenderer::new(),
    );
    assert_eq!(c.renderer.borrow().attr(c.root, "role"), Some("dialog"));
}
#[test]
fn data_and_select_controls_are_native() {
    let s = mount(
        |r| multi_select(r, "tags", &["one", "two"]),
        RecordingRenderer::new(),
    );
    assert_eq!(s.renderer.borrow().tag(s.root), Some("select"));
    assert_eq!(s.renderer.borrow().attr(s.root, "multiple"), Some(""));
    let d = mount(
        |r| penoos_ui_components::date_picker(r, "date", "2026-11-30"),
        RecordingRenderer::new(),
    );
    assert_eq!(d.renderer.borrow().attr(d.root, "type"), Some("date"));
}
#[test]
fn slider_stepper_and_toggle_group_expose_state() {
    let sl = mount(
        |r| slider(r, "size", 0.0, 100.0, 50.0),
        RecordingRenderer::new(),
    );
    assert_eq!(
        sl.renderer.borrow().attr(sl.root, "aria-valuenow"),
        Some("50")
    );
    let st = mount(
        |r| stepper(r, &["One", "Two", "Three"], 1),
        RecordingRenderer::new(),
    );
    assert_eq!(st.renderer.borrow().tag(st.root), Some("ol"));
    let tg = mount(|r| toggle_group(r, &["A", "B"]), RecordingRenderer::new());
    assert_eq!(tg.renderer.borrow().children(tg.root).len(), 2);
}
#[test]
fn carousel_chat_empty_and_drop_components_render_text() {
    let c = mount(|r| carousel(r, &["One", "Two"]), RecordingRenderer::new());
    assert_eq!(c.renderer.borrow().children(c.root).len(), 2);
    let chat = mount(|r| chat_bubble(r, "Ada", "Hello"), RecordingRenderer::new());
    assert_eq!(text(&chat.renderer.borrow(), chat.root), "AdaHello");
    let e = mount(
        |r| empty_state(r, "Nothing", "Try again"),
        RecordingRenderer::new(),
    );
    assert_eq!(text(&e.renderer.borrow(), e.root), "NothingTry again");
    let d = mount(|r| dropzone(r, "Drop files"), RecordingRenderer::new());
    assert_eq!(
        d.renderer.borrow().attr(d.root, "aria-label"),
        Some("Drop files")
    );
}
#[test]
fn combobox_phone_otp_and_kbd_are_native() {
    let co = mount(
        |r| combobox(r, "search", &["Rust", "UI"]),
        RecordingRenderer::new(),
    );
    assert_eq!(co.renderer.borrow().attr(co.root, "role"), Some("combobox"));
    let ph = mount(|r| phone_input(r, "phone"), RecordingRenderer::new());
    assert_eq!(
        ph.renderer.borrow().attr(ph.root, "autocomplete"),
        Some("tel")
    );
    let otp = mount(|r| otp_input(r, 6), RecordingRenderer::new());
    assert_eq!(otp.renderer.borrow().children(otp.root).len(), 6);
    let k = mount(|r| kbd(r, "Ctrl+K"), RecordingRenderer::new());
    assert_eq!(text(&k.renderer.borrow(), k.root), "Ctrl+K");
}
