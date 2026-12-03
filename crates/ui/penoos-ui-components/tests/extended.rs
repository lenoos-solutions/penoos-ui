//! Behavior tests for the remaining P0 components.

use penoos_ui_components::{
    AvatarProps, AvatarSize, DialogProps, RadioOption, RadioProps, SelectOption, SelectProps,
    SheetProps, TableProps, TextareaProps, ToastProps, ToastTone, avatar, dialog, popover,
    radio_group, select, sheet, table, tabs, textarea, toast, tooltip,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
use penoos_ui_view::{Model, Slot, create_text, mount};

type R = RecordingRenderer;

fn text(r: &R, node: RecordedNode) -> String {
    let mut out = String::new();
    fn walk(r: &R, n: RecordedNode, out: &mut String) {
        if let Some(t) = r.text(n) {
            out.push_str(t)
        }
        for c in r.children(n) {
            walk(r, *c, out)
        }
    }
    walk(r, node, &mut out);
    out
}

fn find(r: &R, node: RecordedNode, tag: &str) -> Option<RecordedNode> {
    if r.tag(node) == Some(tag) {
        return Some(node);
    }
    r.children(node).iter().find_map(|c| find(r, *c, tag))
}

#[test]
fn textarea_is_labelled_and_two_way_bound() {
    let value = Signal::new("old".to_owned());
    let m = mount(
        |r| {
            textarea(
                r,
                TextareaProps::new("bio", "Bio", Model::new(value)).rows(5),
            )
        },
        RecordingRenderer::new(),
    );
    let r = m.renderer.borrow();
    let area = find(&r, m.root, "textarea").unwrap();
    assert_eq!(r.attr(area, "rows"), Some("5"));
    assert_eq!(r.attr(area, "value"), Some("old"));
    drop(r);
    value.set("new".to_owned());
    assert_eq!(
        m.renderer
            .borrow()
            .attr(m.renderer.borrow().children(m.root)[1], "value"),
        Some("new")
    );
}

#[test]
fn radio_group_marks_the_selected_option_and_click_updates_the_model() {
    let value = Signal::new("b".to_owned());
    let m = mount(
        |r| {
            radio_group(
                r,
                RadioProps {
                    name: "size".into(),
                    value: Model::new(value),
                    options: vec![
                        RadioOption {
                            value: "a".into(),
                            label: "Small".into(),
                            disabled: false,
                        },
                        RadioOption {
                            value: "b".into(),
                            label: "Big".into(),
                            disabled: false,
                        },
                    ],
                    disabled: false,
                },
            )
        },
        RecordingRenderer::new(),
    );
    let r = m.renderer.borrow();
    let buttons = r.children(m.root).to_vec();
    assert_eq!(r.attr(buttons[0], "aria-checked"), Some("false"));
    assert_eq!(r.attr(buttons[1], "aria-checked"), Some("true"));
    drop(r);
    penoos_ui_view::testing::RecordingRenderer::fire(&m.renderer, buttons[0], "click");
    assert_eq!(value.get(), "a");
}

#[test]
fn native_select_uses_the_model_and_lists_options() {
    let value = Signal::new("de".to_owned());
    let m = mount(
        |r| {
            select(
                r,
                SelectProps::new("lang", "Language", Model::new(value)).options(vec![
                    SelectOption::new("en", "English"),
                    SelectOption::new("de", "Deutsch"),
                ]),
            )
        },
        RecordingRenderer::new(),
    );
    let r = m.renderer.borrow();
    let select = find(&r, m.root, "select").unwrap();
    assert_eq!(r.attr(select, "id"), Some("lang"));
    assert_eq!(r.attr(select, "value"), Some("de"));
    let options = r.children(select).to_vec();
    assert_eq!(options.len(), 2);
    assert_eq!(text(&r, options[1]), "Deutsch");
}

#[test]
fn avatar_uses_initials_without_an_image_and_alt_with_an_image() {
    let initials = mount(
        |r| avatar(r, AvatarProps::new("Ada Lovelace")),
        RecordingRenderer::new(),
    );
    assert_eq!(text(&initials.renderer.borrow(), initials.root), "AL");
    let image = mount(
        |r| {
            avatar(
                r,
                AvatarProps::new("Ada Lovelace")
                    .src("/ada.png")
                    .size(AvatarSize::Lg),
            )
        },
        RecordingRenderer::new(),
    );
    let picture = image.renderer.borrow().children(image.root)[0];
    let img = image.renderer.borrow().children(picture)[0];
    assert_eq!(image.renderer.borrow().tag(img), Some("img"));
    assert_eq!(
        image.renderer.borrow().attr(picture, "aria-label"),
        Some("Ada Lovelace")
    );
}

#[test]
fn dialog_and_sheet_follow_open_state() {
    let open = Signal::new(false);
    let m = mount(
        |r| {
            let slot = Slot::new(|r| create_text(r, "body"));
            dialog(r, DialogProps::new("dlg", "Title", open), &slot)
        },
        RecordingRenderer::new(),
    );
    assert_eq!(
        m.renderer.borrow().attr(m.root, "aria-hidden"),
        Some("true")
    );
    open.set(true);
    assert_eq!(
        m.renderer.borrow().attr(m.root, "aria-hidden"),
        Some("false")
    );
    let sheet_open = Signal::new(true);
    let m = mount(
        |r| {
            let slot = Slot::new(|r| create_text(r, "side"));
            sheet(r, SheetProps::new("details", "Details", sheet_open), &slot)
        },
        RecordingRenderer::new(),
    );
    assert_eq!(m.renderer.borrow().attr(m.root, "aria-hidden"), None);
}

#[test]
fn tabs_change_the_active_panel() {
    let active = Model::new(Signal::new(0));
    let m = mount(
        |r| {
            let a = Slot::new(|r| create_text(r, "A"));
            let b = Slot::new(|r| create_text(r, "B"));
            tabs(r, active, &["A", "B"], &[a, b])
        },
        RecordingRenderer::new(),
    );
    let r = m.renderer.borrow();
    let list = r.children(m.root)[0];
    let tab = r.children(list)[1];
    drop(r);
    penoos_ui_view::testing::RecordingRenderer::fire(&m.renderer, tab, "click");
    let r = m.renderer.borrow();
    let panels = r.children(m.root)[1..].to_vec();
    assert_eq!(panels.len(), 2);
    assert_eq!(r.attr(panels[1], "aria-hidden"), None);
}

#[test]
fn tooltip_popover_and_toast_have_semantic_text() {
    let tip = mount(
        |r| {
            let trigger = Slot::new(|r| create_text(r, "Trigger"));
            tooltip(r, "Tip", &trigger)
        },
        RecordingRenderer::new(),
    );
    assert_eq!(
        tip.renderer.borrow().attr(tip.root, "class"),
        Some("penoos-tooltip")
    );
    assert!(text(&tip.renderer.borrow(), tip.root).contains("TriggerTip"));
    let open = Signal::new(true);
    let pop = mount(
        |r| {
            let t = Slot::new(|r| create_text(r, "Open"));
            let b = Slot::new(|r| create_text(r, "Menu"));
            popover(r, open, &t, &b)
        },
        RecordingRenderer::new(),
    );
    assert_eq!(
        pop.renderer
            .borrow()
            .attr(pop.renderer.borrow().children(pop.root)[1], "aria-hidden"),
        None
    );
    let toast = mount(
        |r| toast(r, ToastProps::new(ToastTone::Danger, "Failed")),
        RecordingRenderer::new(),
    );
    assert_eq!(
        toast.renderer.borrow().attr(toast.root, "role"),
        Some("alert")
    );
    assert_eq!(text(&toast.renderer.borrow(), toast.root), "Failed");
}

#[test]
fn table_has_column_headers_and_rows() {
    let m = mount(
        |r| {
            table(
                r,
                TableProps::new(vec!["Name", "Count"], vec![vec!["Ada", "2"]]),
            )
        },
        RecordingRenderer::new(),
    );
    let r = m.renderer.borrow();
    let thead = r.children(m.root)[0];
    let row = r.children(thead)[0];
    assert_eq!(text(&r, row), "NameCount");
    let tbody = r.children(m.root)[1];
    assert_eq!(text(&r, r.children(tbody)[0]), "Ada2");
}
