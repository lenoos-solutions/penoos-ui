//! Behavior smoke tests for P1/P2 catalogue components.

use penoos_ui_components::{
    CarouselProps, ChatBubbleProps, ComboboxProps, CommandItem, CommandPaletteProps, DropzoneProps,
    EmptyStateProps, MultiSelectProps, OtpInputProps, PhoneInputProps, SliderProps,
    ToggleGroupProps, accordion, breadcrumb, carousel, chat_bubble, combobox, command_palette,
    dropzone, empty_state, kbd, multi_select, otp_input, pagination, phone_input, slider, stepper,
    toggle_group,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::testing::RecordingRenderer;
use penoos_ui_view::{Slot, mount};

fn text(r: &RecordingRenderer, n: penoos_ui_view::testing::RecordedNode) -> String {
    let mut o = String::new();
    fn w(r: &RecordingRenderer, n: penoos_ui_view::testing::RecordedNode, o: &mut String) {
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
            let b = Slot::new(|r| penoos_ui_view::create_text(r, "body"));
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
    let p = mount(
        |r| pagination(r, penoos_ui_view::Model::new(Signal::new(2)), 4),
        RecordingRenderer::new(),
    );
    assert_eq!(p.renderer.borrow().children(p.root).len(), 7);
    let c = mount(
        |r| {
            command_palette(
                r,
                CommandPaletteProps::new(
                    "cmd",
                    vec![CommandItem::new("Save"), CommandItem::new("Open")],
                )
                .open(penoos_ui_view::Model::new(Signal::new(true))),
            )
        },
        RecordingRenderer::new(),
    );
    assert_eq!(c.renderer.borrow().attr(c.root, "role"), Some("dialog"));
}
#[test]
fn data_and_select_controls_are_native() {
    let s = mount(
        |r| {
            multi_select(
                r,
                MultiSelectProps::new(
                    "tags",
                    "Tags",
                    penoos_ui_view::Model::new(Signal::new(Vec::new())),
                )
                .options(&["one", "two"]),
            )
        },
        RecordingRenderer::new(),
    );
    let list = s.renderer.borrow().children(s.root)[3];
    assert_eq!(s.renderer.borrow().attr(list, "role"), Some("listbox"));
    assert_eq!(
        s.renderer.borrow().attr(list, "aria-multiselectable"),
        Some("true")
    );
    let d = mount(
        |r| {
            penoos_ui_components::date_picker(
                r,
                penoos_ui_components::DatePickerProps::new(
                    "date",
                    "Date",
                    penoos_ui_view::Model::new(Signal::new("2026-11-30".to_owned())),
                ),
            )
        },
        RecordingRenderer::new(),
    );
    let input = d.renderer.borrow().children(d.root)[1];
    assert_eq!(d.renderer.borrow().attr(input, "type"), Some("date"));
}
#[test]
fn slider_stepper_and_toggle_group_expose_state() {
    let sl = mount(
        |r| {
            slider(
                r,
                SliderProps::new(
                    "size",
                    "Size",
                    penoos_ui_view::Model::new(Signal::new(50.0)),
                ),
            )
        },
        RecordingRenderer::new(),
    );
    let range = sl.renderer.borrow().children(sl.root)[1];
    assert_eq!(sl.renderer.borrow().attr(range, "type"), Some("range"));
    let st = mount(
        |r| stepper(r, &["One", "Two", "Three"], 1),
        RecordingRenderer::new(),
    );
    assert_eq!(st.renderer.borrow().tag(st.root), Some("ol"));
    let tg = mount(
        |r| {
            toggle_group(
                r,
                ToggleGroupProps::single(
                    &["A", "B"],
                    penoos_ui_view::Model::new(Signal::new(String::new())),
                ),
            )
        },
        RecordingRenderer::new(),
    );
    assert_eq!(tg.renderer.borrow().children(tg.root).len(), 2);
}
#[test]
fn carousel_chat_empty_and_drop_components_render_text() {
    let c = mount(
        |r| carousel(r, CarouselProps::new(&["One", "Two"])),
        RecordingRenderer::new(),
    );
    assert_eq!(c.renderer.borrow().children(c.root).len(), 2);
    let chat = mount(
        |r| chat_bubble(r, ChatBubbleProps::new("Ada", "Hello")),
        RecordingRenderer::new(),
    );
    assert_eq!(text(&chat.renderer.borrow(), chat.root), "AdaHello");
    let e = mount(
        |r| empty_state(r, EmptyStateProps::new("Nothing", "Try again")),
        RecordingRenderer::new(),
    );
    assert_eq!(text(&e.renderer.borrow(), e.root), "NothingTry again");
    let d = mount(
        |r| dropzone(r, DropzoneProps::new("Drop files")),
        RecordingRenderer::new(),
    );
    assert_eq!(
        d.renderer.borrow().attr(d.root, "aria-label"),
        Some("Drop files")
    );
}
#[test]
fn combobox_phone_otp_and_kbd_are_native() {
    let co = mount(
        |r| {
            combobox(
                r,
                ComboboxProps::new(
                    "search",
                    "Search",
                    penoos_ui_view::Model::new(Signal::new(String::new())),
                )
                .options(&["Rust", "UI"]),
            )
        },
        RecordingRenderer::new(),
    );
    let input = co.renderer.borrow().children(co.root)[1];
    assert_eq!(co.renderer.borrow().attr(input, "role"), Some("combobox"));
    let ph = mount(
        |r| {
            phone_input(
                r,
                PhoneInputProps::new(
                    "phone",
                    "Phone",
                    penoos_ui_view::Model::new(Signal::new(String::new())),
                ),
            )
        },
        RecordingRenderer::new(),
    );
    let phone = {
        let r = ph.renderer.borrow();
        let row = r.children(ph.root)[1];
        r.children(row)[1]
    };
    assert_eq!(
        ph.renderer.borrow().attr(phone, "autocomplete"),
        Some("tel")
    );
    let otp = mount(
        |r| {
            otp_input(
                r,
                OtpInputProps::new(6, penoos_ui_view::Model::new(Signal::new(String::new()))),
            )
        },
        RecordingRenderer::new(),
    );
    assert_eq!(otp.renderer.borrow().children(otp.root).len(), 6);
    let k = mount(|r| kbd(r, &["Ctrl", "K"]), RecordingRenderer::new());
    assert_eq!(text(&k.renderer.borrow(), k.root), "Ctrl+K");
}
