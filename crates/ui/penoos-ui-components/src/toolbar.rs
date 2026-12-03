//! Toolbar: a row of controls that share one tab stop, which the arrow keys move.
//!
//! | Param | Notes |
//! |-------|-------|
//! | `items` | One button per label. |
//!
//! Behavior: roving tabindex. Only one item is in the tab order. ArrowRight and ArrowLeft move the
//! tab stop to the next or previous item and wrap at the ends. Home and End move it to the first
//! or last item. Each of these keys moves keyboard focus to the new tab stop and cancels the
//! default action of the key. A click makes the clicked item the tab stop. Modified keys are
//! ignored.
//!
//! Accessibility: a `toolbar` role, named by `.label(text)` when set. Each item is a button whose
//! label is its name. `.pressed(signal)` sets `aria-pressed` on an item. A separator is a
//! `role="separator"` that the arrow keys skip, and a group is a `role="group"` named by its label.
//!
//! [`ToolbarProps`] holds the items, separators, and groups. `.vertical()` lays the toolbar out
//! in a column, where ArrowUp and ArrowDown move between items. `.rtl(true)` mirrors the
//! horizontal arrows, so ArrowLeft moves to the next item. An item's `on_activate` runs on a
//! click, and on Enter or Space when the item is focused. Those keys are default-prevented, so a
//! native button does not activate twice.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    KeyEvent, Prop, Renderer, Shared, add_key_listener, add_listener, append_child, set_attribute,
};

use crate::tabs::{Axis, add_roving_keys, roving_stop, roving_tabindex};
use crate::util::{bind_attr, el, text_in};

/// One button in a toolbar.
pub struct ToolbarItem {
    label: String,
    on_activate: Option<Box<dyn FnMut()>>,
    pressed: Option<Prop<bool>>,
}

impl ToolbarItem {
    /// An item whose visible label and name are `label`.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            on_activate: None,
            pressed: None,
        }
    }

    /// Runs `action` when the item is clicked, or when Enter or Space activates it.
    #[must_use]
    pub fn on_activate(mut self, action: impl FnMut() + 'static) -> Self {
        self.on_activate = Some(Box::new(action));
        self
    }

    /// Binds the item's pressed state to `pressed`, so it reads `aria-pressed`.
    #[must_use]
    pub fn pressed(mut self, pressed: Signal<bool>) -> Self {
        self.pressed = Some(Prop::new(pressed));
        self
    }
}

enum Entry {
    Item(ToolbarItem),
    Separator,
    Group {
        label: String,
        items: Vec<ToolbarItem>,
    },
}

impl Entry {
    fn item_count(&self) -> usize {
        match self {
            Self::Item(_) => 1,
            Self::Separator => 0,
            Self::Group { items, .. } => items.len(),
        }
    }
}

/// The props of [`toolbar_with`]. Items, separators, and groups appear in the order added.
pub struct ToolbarProps {
    entries: Vec<Entry>,
    label: Option<String>,
    vertical: bool,
    rtl: bool,
}

impl ToolbarProps {
    /// Props for a toolbar that starts with `items`.
    pub fn new(items: Vec<ToolbarItem>) -> Self {
        Self {
            entries: items.into_iter().map(Entry::Item).collect(),
            label: None,
            vertical: false,
            rtl: false,
        }
    }

    /// Adds an item at the end.
    #[must_use]
    pub fn item(mut self, item: ToolbarItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// Adds a separator at the end. The arrow keys skip it.
    #[must_use]
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// Adds a `role="group"` at the end, named `label`, that holds `items`.
    #[must_use]
    pub fn group(mut self, label: &str, items: Vec<ToolbarItem>) -> Self {
        self.entries.push(Entry::Group {
            label: label.to_owned(),
            items,
        });
        self
    }

    /// Sets the toolbar's accessible name (`aria-label`).
    #[must_use]
    pub fn label(mut self, text: &str) -> Self {
        self.label = Some(text.to_owned());
        self
    }

    /// Stacks the toolbar in a column. ArrowUp and ArrowDown then move between items.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Mirrors the horizontal arrow keys for a right-to-left page, so ArrowLeft moves to the
    /// next item.
    #[must_use]
    pub fn rtl(mut self, on: bool) -> Self {
        self.rtl = on;
        self
    }
}

/// Builds a toolbar with one button per label.
pub fn toolbar<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    toolbar_with(
        r,
        ToolbarProps::new(items.iter().map(|label| ToolbarItem::new(label)).collect()),
    )
}

/// Builds a toolbar from `props`.
pub fn toolbar_with<R: Renderer>(r: &Shared<R>, props: ToolbarProps) -> R::Node {
    let ToolbarProps {
        entries,
        label,
        vertical,
        rtl,
    } = props;
    let root = el(
        r,
        "div",
        &[
            ("role", "toolbar"),
            (
                "class",
                if vertical {
                    "penoos-toolbar penoos-toolbar--vertical"
                } else {
                    "penoos-toolbar"
                },
            ),
        ],
    );
    if vertical {
        set_attribute(r, &root, "aria-orientation", "vertical");
    }
    if let Some(text) = &label {
        set_attribute(r, &root, "aria-label", text);
    }
    let count: usize = entries.iter().map(Entry::item_count).sum();
    let stop = Signal::new(0usize);
    let mut nodes = Vec::with_capacity(count);
    for entry in entries {
        match entry {
            Entry::Item(item) => {
                let index = nodes.len();
                let node = toolbar_item(r, item, index, count, stop, &mut nodes);
                append_child(r, &root, &node);
            }
            Entry::Separator => {
                let separator = el(
                    r,
                    "div",
                    &[
                        ("role", "separator"),
                        ("class", "penoos-toolbar__separator"),
                    ],
                );
                append_child(r, &root, &separator);
            }
            Entry::Group { label, items } => {
                let group = el(
                    r,
                    "div",
                    &[
                        ("role", "group"),
                        ("aria-label", &label),
                        ("class", "penoos-toolbar__group"),
                    ],
                );
                for item in items {
                    let index = nodes.len();
                    let node = toolbar_item(r, item, index, count, stop, &mut nodes);
                    append_child(r, &group, &node);
                }
                append_child(r, &root, &group);
            }
        }
    }
    let axis = Axis { vertical, rtl };
    add_roving_keys(
        r,
        &Rc::new(nodes),
        move |next| stop.set(next),
        |_| true,
        axis,
    );
    root
}

/// Builds one item at flat position `index` of `count`, and records it in `nodes`.
fn toolbar_item<R: Renderer>(
    r: &Shared<R>,
    item: ToolbarItem,
    index: usize,
    count: usize,
    stop: Signal<usize>,
    nodes: &mut Vec<R::Node>,
) -> R::Node {
    let ToolbarItem {
        label,
        on_activate,
        pressed,
    } = item;
    let node = el(r, "button", &[("type", "button"), ("class", "penoos-tool")]);
    text_in(r, &node, &label);
    bind_attr(r, &node, "tabindex", move || {
        Some(roving_tabindex(roving_stop(stop.get(), count) == index))
    });
    if let Some(pressed) = pressed {
        bind_attr(r, &node, "aria-pressed", move || {
            Some(if pressed.get() { "true" } else { "false" }.to_owned())
        });
    }

    let action = on_activate.map(|f| Rc::new(RefCell::new(f)));
    let click_action = action.clone();
    add_listener(
        r,
        &node,
        "click",
        Box::new(move || {
            stop.set(index);
            if let Some(action) = &click_action {
                (action.borrow_mut())();
            }
        }),
    );
    if let Some(action) = action {
        add_key_listener(r, &node, move |event: &KeyEvent| {
            if event.alt || event.ctrl || event.meta {
                return;
            }
            if matches!(event.key.as_str(), "Enter" | " " | "Spacebar") {
                event.prevent_default();
                (action.borrow_mut())();
            }
        });
    }
    nodes.push(node.clone());
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{KeyEvent, Mounted, mount};

    type R = RecordingRenderer;

    fn fixture() -> Mounted<R> {
        mount(
            |r| toolbar(r, &["Bold", "Italic", "Underline"]),
            RecordingRenderer::new(),
        )
    }

    fn item(m: &Mounted<R>, i: usize) -> RecordedNode {
        m.renderer.borrow().children(m.root)[i]
    }

    fn tabindex(m: &Mounted<R>, i: usize) -> Option<String> {
        m.renderer
            .borrow()
            .attr(item(m, i), "tabindex")
            .map(str::to_owned)
    }

    fn press(m: &Mounted<R>, i: usize, key: &str) -> KeyEvent {
        let event = KeyEvent::new(key);
        RecordingRenderer::fire_key_event(&m.renderer, item(m, i), &event);
        event
    }

    #[test]
    fn first_item_is_the_tab_stop_initially() {
        let m = fixture();
        assert_eq!(m.renderer.borrow().attr(m.root, "role"), Some("toolbar"));
        assert_eq!(tabindex(&m, 0).as_deref(), Some("0"));
        assert_eq!(tabindex(&m, 1).as_deref(), Some("-1"));
        assert_eq!(tabindex(&m, 2).as_deref(), Some("-1"));
    }

    #[test]
    fn arrow_keys_move_the_tab_stop_and_wrap() {
        let m = fixture();
        press(&m, 0, "ArrowRight");
        assert_eq!(tabindex(&m, 1).as_deref(), Some("0"));
        assert_eq!(tabindex(&m, 0).as_deref(), Some("-1"));
        press(&m, 2, "ArrowRight");
        assert_eq!(tabindex(&m, 0).as_deref(), Some("0"));
        press(&m, 0, "ArrowLeft");
        assert_eq!(tabindex(&m, 2).as_deref(), Some("0"));
    }

    #[test]
    fn arrow_keys_move_focus_to_the_new_tab_stop() {
        let m = fixture();
        let event = press(&m, 0, "ArrowRight");
        assert!(event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(item(&m, 1)));
        press(&m, 1, "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), Some(item(&m, 0)));
    }

    #[test]
    fn home_and_end_move_to_the_ends() {
        let m = fixture();
        press(&m, 0, "End");
        assert_eq!(tabindex(&m, 2).as_deref(), Some("0"));
        press(&m, 2, "Home");
        assert_eq!(tabindex(&m, 0).as_deref(), Some("0"));
        assert_eq!(tabindex(&m, 2).as_deref(), Some("-1"));
    }

    #[test]
    fn home_and_end_move_focus_and_cancel_the_default() {
        let m = fixture();
        let event = press(&m, 0, "End");
        assert!(event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(item(&m, 2)));
        press(&m, 2, "Home");
        assert_eq!(m.renderer.borrow().focused(), Some(item(&m, 0)));
    }

    #[test]
    fn click_makes_the_item_the_tab_stop() {
        let m = fixture();
        RecordingRenderer::fire(&m.renderer, item(&m, 1), "click");
        assert_eq!(tabindex(&m, 1).as_deref(), Some("0"));
        assert_eq!(tabindex(&m, 0).as_deref(), Some("-1"));
    }

    #[test]
    fn modified_and_unrelated_keys_do_nothing() {
        let m = fixture();
        let mut alt_end = KeyEvent::new("End");
        alt_end.alt = true;
        RecordingRenderer::fire_key_event(&m.renderer, item(&m, 0), &alt_end);
        assert!(!alt_end.is_default_prevented());
        let enter = press(&m, 0, "Enter");
        assert!(!enter.is_default_prevented());
        assert_eq!(tabindex(&m, 0).as_deref(), Some("0"));
        assert_eq!(tabindex(&m, 2).as_deref(), Some("-1"));
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    fn built(props: ToolbarProps) -> Mounted<R> {
        mount(|r| toolbar_with(r, props), RecordingRenderer::new())
    }

    #[test]
    fn click_and_enter_or_space_run_the_item_action() {
        let runs = Rc::new(RefCell::new(0));
        let sink = Rc::clone(&runs);
        let m = built(ToolbarProps::new(vec![
            ToolbarItem::new("Save").on_activate(move || *sink.borrow_mut() += 1),
            ToolbarItem::new("Plain"),
        ]));
        RecordingRenderer::fire(&m.renderer, item(&m, 0), "click");
        let enter = press(&m, 0, "Enter");
        assert!(enter.is_default_prevented());
        let space = press(&m, 0, " ");
        assert!(space.is_default_prevented());
        assert_eq!(*runs.borrow(), 3);
        let plain = press(&m, 1, "Enter");
        assert!(!plain.is_default_prevented());
    }

    #[test]
    fn pressed_signal_sets_aria_pressed() {
        let bold = Signal::new(false);
        let m = built(ToolbarProps::new(vec![
            ToolbarItem::new("Bold").pressed(bold),
            ToolbarItem::new("Italic"),
        ]));
        let attr = |m: &Mounted<R>, i: usize| {
            m.renderer
                .borrow()
                .attr(item(m, i), "aria-pressed")
                .map(str::to_owned)
        };
        assert_eq!(attr(&m, 0).as_deref(), Some("false"));
        assert_eq!(attr(&m, 1), None);
        bold.set(true);
        assert_eq!(attr(&m, 0).as_deref(), Some("true"));
    }

    #[test]
    fn separators_are_skipped_by_arrows_and_groups_are_named() {
        let m = built(
            ToolbarProps::new(vec![ToolbarItem::new("A")])
                .separator()
                .group(
                    "Align",
                    vec![ToolbarItem::new("Left"), ToolbarItem::new("Right")],
                ),
        );
        let group = item(&m, 2);
        let (left, right) = {
            let r = m.renderer.borrow();
            assert_eq!(r.attr(item(&m, 1), "role"), Some("separator"));
            assert_eq!(r.attr(group, "role"), Some("group"));
            assert_eq!(r.attr(group, "aria-label"), Some("Align"));
            (r.children(group)[0], r.children(group)[1])
        };
        press(&m, 0, "ArrowRight");
        assert_eq!(
            m.renderer.borrow().focused(),
            Some(left),
            "skips the separator"
        );
        RecordingRenderer::fire_key(&m.renderer, left, "ArrowRight");
        assert_eq!(m.renderer.borrow().focused(), Some(right));
    }

    #[test]
    fn label_names_the_toolbar() {
        let m = built(ToolbarProps::new(vec![ToolbarItem::new("A")]).label("Formatting"));
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-label"),
            Some("Formatting")
        );
    }

    #[test]
    fn vertical_toolbar_moves_with_up_and_down() {
        let m =
            built(ToolbarProps::new(vec![ToolbarItem::new("A"), ToolbarItem::new("B")]).vertical());
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-orientation"),
            Some("vertical")
        );
        press(&m, 0, "ArrowRight");
        assert_eq!(
            tabindex(&m, 0).as_deref(),
            Some("0"),
            "ArrowRight is ignored"
        );
        press(&m, 0, "ArrowDown");
        assert_eq!(tabindex(&m, 1).as_deref(), Some("0"));
    }

    #[test]
    fn rtl_toolbar_maps_left_to_the_next_item() {
        let m =
            built(ToolbarProps::new(vec![ToolbarItem::new("A"), ToolbarItem::new("B")]).rtl(true));
        press(&m, 0, "ArrowLeft");
        assert_eq!(tabindex(&m, 1).as_deref(), Some("0"));
    }
}
