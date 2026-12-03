//! Tabs: a tab list with one panel per tab, selected by a `Model<usize>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | `penoos-tabs` for [`tabs`] | Prefix of the tab and panel ids, which link each tab to its panel. Use [`tabs_with_id`] when a page has more than one tab set. |
//! | `active` | required | A `Model<usize>`: the selected tab, from 0. Reactive both ways. |
//! | `labels` | required | One tab per label. |
//! | `panels` | required | One panel per tab. An empty slot leaves its panel empty. |
//!
//! Behavior: a click selects a tab. On a focused tab, ArrowRight and ArrowLeft select the next or
//! previous tab and wrap at the ends, and Home and End select the first or last tab. Modified
//! keys are ignored. Only the selected tab is in the tab order (roving tabindex). A selection past
//! the last tab puts the last tab in the tab order.
//!
//! Accessibility: a `tablist` of `tab` buttons with `aria-selected` and `aria-controls`. Each
//! `tabpanel` has `aria-labelledby`. Inactive panels use the `hidden` attribute, so assistive
//! technology skips them.
//!
//! [`TabsProps`] adds the options: `.vertical()` lays the tabs out in a column, where ArrowUp and
//! ArrowDown move between tabs. `.rtl(true)` mirrors the horizontal arrows, so ArrowLeft selects
//! the next tab. `.disabled(index)` marks one tab. `.closable(on_close)` adds a close button per
//! tab, and the host removes the tab. Shift with the forward or backward key calls
//! `.on_reorder(from, to)`, so the host can move the tab. The tabs never reorder themselves.

use std::rc::Rc;

use penoos_ui_view::{
    KeyEvent, Model, Renderer, Shared, Slot, add_key_listener, add_listener, append_child, focus,
    set_attribute,
};

use crate::util::{bind_attr, el, html_bool, text_in};

/// The props of [`tabs_with`]. Start from [`TabsProps::new`] and add options.
pub struct TabsProps {
    id: String,
    active: Model<usize>,
    labels: Vec<String>,
    disabled: Vec<bool>,
    vertical: bool,
    rtl: bool,
    on_close: Option<Rc<dyn Fn(usize)>>,
    on_reorder: Option<Rc<dyn Fn(usize, usize)>>,
}

impl TabsProps {
    /// Props for tabs whose ids start with `id`, bound to `active`, with one tab per label.
    pub fn new(id: &str, active: Model<usize>, labels: &[&str]) -> Self {
        Self {
            id: id.to_owned(),
            active,
            labels: labels.iter().map(|label| (*label).to_owned()).collect(),
            disabled: Vec::new(),
            vertical: false,
            rtl: false,
            on_close: None,
            on_reorder: None,
        }
    }

    /// Disables the tab at `index`. It is skipped by the arrow keys and ignores clicks.
    #[must_use]
    pub fn disabled(mut self, index: usize) -> Self {
        if self.disabled.len() <= index {
            self.disabled.resize(index + 1, false);
        }
        self.disabled[index] = true;
        self
    }

    /// Stacks the tabs in a column. ArrowUp and ArrowDown then move between them.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Mirrors the horizontal arrow keys for a right-to-left page, so ArrowLeft selects the next
    /// tab.
    #[must_use]
    pub fn rtl(mut self, on: bool) -> Self {
        self.rtl = on;
        self
    }

    /// Adds a close button to each tab. It calls `on_close` with the tab's index. The host
    /// removes the tab.
    #[must_use]
    pub fn closable(mut self, on_close: impl Fn(usize) + 'static) -> Self {
        self.on_close = Some(Rc::new(on_close));
        self
    }

    /// Calls `on_reorder(from, to)` when Shift and the forward or backward key move a tab by one.
    /// The host moves the label and the panel, then rebuilds the tabs.
    #[must_use]
    pub fn on_reorder(mut self, on_reorder: impl Fn(usize, usize) + 'static) -> Self {
        self.on_reorder = Some(Rc::new(on_reorder));
        self
    }
}

/// Builds tabs from `props` and one panel per tab.
pub fn tabs_with<R: Renderer>(r: &Shared<R>, props: TabsProps, panels: &[Slot<R>]) -> R::Node {
    let TabsProps {
        id,
        active,
        labels,
        disabled,
        vertical,
        rtl,
        on_close,
        on_reorder,
    } = props;
    let axis = Axis { vertical, rtl };
    let root_class = if vertical {
        "penoos-tabs penoos-tabs--vertical"
    } else {
        "penoos-tabs"
    };
    let root = el(r, "div", &[("class", root_class)]);
    let list = el(r, "div", &[("role", "tablist")]);
    if vertical {
        set_attribute(r, &list, "aria-orientation", "vertical");
    }
    let count = labels.len();
    let enabled: Rc<Vec<bool>> = Rc::new(disabled_flags(&disabled, count));
    let mut tab_nodes = Vec::with_capacity(count);
    for (i, label) in labels.iter().enumerate() {
        let (tab_id, panel_id) = ids(&id, i);
        let tab = el(
            r,
            "button",
            &[
                ("type", "button"),
                ("role", "tab"),
                ("class", "penoos-tab"),
                ("id", &tab_id),
                ("aria-controls", &panel_id),
            ],
        );
        text_in(r, &tab, label);
        let disabled_enabled = Rc::clone(&enabled);
        bind_attr(r, &tab, "disabled", move || html_bool(!disabled_enabled[i]));
        let tab_enabled = Rc::clone(&enabled);
        bind_attr(r, &tab, "aria-selected", move || {
            Some(if active.get() == i { "true" } else { "false" }.to_owned())
        });
        let stop_enabled = Rc::clone(&enabled);
        bind_attr(r, &tab, "tabindex", move || {
            let stop = tab_stop(active.get(), &stop_enabled);
            Some(roving_tabindex(stop == Some(i)))
        });
        add_listener(
            r,
            &tab,
            "click",
            Box::new(move || {
                if tab_enabled[i] {
                    active.set(i);
                }
            }),
        );
        append_child(r, &list, &tab);
        if let Some(on_close) = &on_close {
            let close = el(
                r,
                "button",
                &[
                    ("type", "button"),
                    ("class", "penoos-tab-close"),
                    ("aria-label", &format!("Close {label}")),
                ],
            );
            text_in(r, &close, "×");
            let on_close = Rc::clone(on_close);
            add_listener(r, &close, "click", Box::new(move || on_close(i)));
            append_child(r, &list, &close);
        }
        tab_nodes.push(tab);
    }
    add_tab_keys(r, &Rc::new(tab_nodes), active, &enabled, axis, on_reorder);
    append_child(r, &root, &list);

    for (i, panel) in panels.iter().enumerate() {
        let (tab_id, panel_id) = ids(&id, i);
        let panel_el = el(
            r,
            "div",
            &[
                ("role", "tabpanel"),
                ("class", "penoos-tab-panel"),
                ("id", &panel_id),
                ("aria-labelledby", &tab_id),
                ("tabindex", "0"),
            ],
        );
        bind_attr(r, &panel_el, "hidden", move || html_bool(active.get() != i));
        if let Some(node) = panel.render(r) {
            append_child(r, &panel_el, &node);
        }
        append_child(r, &root, &panel_el);
    }
    root
}

/// Builds tabs whose ids start with `penoos-tabs`. Use [`tabs_with_id`] for a second tab set.
pub fn tabs<R: Renderer>(
    r: &Shared<R>,
    active: Model<usize>,
    labels: &[&str],
    panels: &[Slot<R>],
) -> R::Node {
    tabs_with_id(r, "penoos-tabs", active, labels, panels)
}

/// Builds tabs whose ids start with `id`, which must be unique on the page.
pub fn tabs_with_id<R: Renderer>(
    r: &Shared<R>,
    id: &str,
    active: Model<usize>,
    labels: &[&str],
    panels: &[Slot<R>],
) -> R::Node {
    tabs_with_disabled(r, id, active, labels, &[], panels)
}

/// Like [`tabs_with_id`], with `disabled` marking tabs by position. A disabled tab is skipped by
/// the arrow keys and ignores clicks. A tab with no entry in `disabled` is enabled.
pub fn tabs_with_disabled<R: Renderer>(
    r: &Shared<R>,
    id: &str,
    active: Model<usize>,
    labels: &[&str],
    disabled: &[bool],
    panels: &[Slot<R>],
) -> R::Node {
    let mut props = TabsProps::new(id, active, labels);
    props.disabled = disabled.to_vec();
    tabs_with(r, props, panels)
}

fn ids(id: &str, index: usize) -> (String, String) {
    (format!("{id}-tab-{index}"), format!("{id}-panel-{index}"))
}

/// The direction of the keys that move between tabs. Vertical tabs use the up and down arrows.
/// With `rtl`, the horizontal arrows swap, so ArrowLeft is the forward key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Axis {
    pub(crate) vertical: bool,
    pub(crate) rtl: bool,
}

impl Axis {
    /// The key that moves to the next item.
    pub(crate) fn forward_key(self) -> &'static str {
        if self.vertical {
            "ArrowDown"
        } else if self.rtl {
            "ArrowLeft"
        } else {
            "ArrowRight"
        }
    }

    /// The key that moves to the previous item.
    pub(crate) fn backward_key(self) -> &'static str {
        if self.vertical {
            "ArrowUp"
        } else if self.rtl {
            "ArrowRight"
        } else {
            "ArrowLeft"
        }
    }
}

/// Makes the arrow, Home, and End keys move between `items` along `axis`, skipping those that
/// `enabled` rejects. A handled key cancels its default action, calls `select` with the target,
/// and moves keyboard focus to the target.
pub(crate) fn add_roving_keys<R: Renderer>(
    r: &Shared<R>,
    items: &Rc<Vec<R::Node>>,
    select: impl Fn(usize) + Clone + 'static,
    enabled: impl Fn(usize) -> bool + Clone + 'static,
    axis: Axis,
) {
    let count = items.len();
    for index in 0..count {
        let node = items[index].clone();
        let renderer = Shared::clone(r);
        let items = Rc::clone(items);
        let select = select.clone();
        let enabled = enabled.clone();
        add_key_listener(r, &node, move |key: &KeyEvent| {
            let Some(next) = roving_target_on(key, index, count, &enabled, axis) else {
                return;
            };
            key.prevent_default();
            select(next);
            focus(&renderer, &items[next]);
        });
    }
}

/// The key handling of tabs: the roving keys, plus Shift with the forward or backward key, which
/// reorders the tab when `on_reorder` is set. Reordering moves nothing itself.
fn add_tab_keys<R: Renderer>(
    r: &Shared<R>,
    items: &Rc<Vec<R::Node>>,
    active: Model<usize>,
    enabled: &Rc<Vec<bool>>,
    axis: Axis,
    on_reorder: Option<Rc<dyn Fn(usize, usize)>>,
) {
    let count = items.len();
    for index in 0..count {
        let node = items[index].clone();
        let renderer = Shared::clone(r);
        let items = Rc::clone(items);
        let enabled = Rc::clone(enabled);
        let on_reorder = on_reorder.clone();
        add_key_listener(r, &node, move |key: &KeyEvent| {
            if key.shift
                && !key.ctrl
                && !key.alt
                && !key.meta
                && let Some(reorder) = &on_reorder
            {
                if let Some(to) = shifted_target(key, index, count, axis) {
                    key.prevent_default();
                    reorder(index, to);
                }
                return;
            }
            let Some(next) = roving_target_on(key, index, count, |i| enabled[i], axis) else {
                return;
            };
            key.prevent_default();
            active.set(next);
            focus(&renderer, &items[next]);
        });
    }
}

/// The position a Shift-modified tab key moves a tab to: one step forward or backward, within
/// the list. `None` for other keys and at the ends.
fn shifted_target(key: &KeyEvent, index: usize, count: usize, axis: Axis) -> Option<usize> {
    if key.key == axis.forward_key() {
        (index + 1 < count).then_some(index + 1)
    } else if key.key == axis.backward_key() {
        index.checked_sub(1)
    } else {
        None
    }
}

/// The per-item flags as a vector of `len` entries. Missing entries are enabled.
pub(crate) fn disabled_flags(disabled: &[bool], len: usize) -> Vec<bool> {
    (0..len)
        .map(|i| !disabled.get(i).copied().unwrap_or(false))
        .collect()
}

/// The item in the tab order: the selected one, or the last item when the selection is past the end.
pub(crate) fn roving_stop(selected: usize, len: usize) -> usize {
    selected.min(len.saturating_sub(1))
}

/// The item in the tab order when some items are disabled: the selected one if it is enabled,
/// otherwise the next enabled item after it. `None` when every item is disabled.
fn tab_stop(selected: usize, enabled: &[bool]) -> Option<usize> {
    let len = enabled.len();
    if len == 0 {
        return None;
    }
    let start = roving_stop(selected, len);
    (0..len).map(|k| (start + k) % len).find(|&i| enabled[i])
}

/// The `tabindex` of an item: `0` for the tab stop, `-1` for the others.
pub(crate) fn roving_tabindex(is_stop: bool) -> String {
    if is_stop { "0" } else { "-1" }.to_owned()
}

/// The item that a movement key moves to from `current`, skipping items that `enabled` rejects.
/// `None` for other keys, for keys with Control, Alt, or Meta held, and when no other item can be
/// reached.
pub(crate) fn roving_target_on(
    key: &KeyEvent,
    current: usize,
    len: usize,
    enabled: impl Fn(usize) -> bool,
    axis: Axis,
) -> Option<usize> {
    if len == 0 || key.ctrl || key.alt || key.meta {
        return None;
    }
    let name = key.key.as_str();
    if name == axis.forward_key() {
        next_enabled(current, len, true, &enabled)
    } else if name == axis.backward_key() {
        next_enabled(current, len, false, &enabled)
    } else {
        match name {
            "Home" => first_enabled(len, &enabled),
            "End" => last_enabled(len, &enabled),
            _ => None,
        }
    }
}

/// The next enabled item after `current` in the given direction, wrapping at the ends. It never
/// returns `current` itself.
pub(crate) fn next_enabled(
    current: usize,
    len: usize,
    forward: bool,
    enabled: impl Fn(usize) -> bool,
) -> Option<usize> {
    (1..len)
        .map(|k| {
            if forward {
                (current + k) % len
            } else {
                (current + len - k) % len
            }
        })
        .find(|&i| enabled(i))
}

/// The first enabled item, if any.
pub(crate) fn first_enabled(len: usize, enabled: impl Fn(usize) -> bool) -> Option<usize> {
    (0..len).find(|&i| enabled(i))
}

/// The last enabled item, if any.
pub(crate) fn last_enabled(len: usize, enabled: impl Fn(usize) -> bool) -> Option<usize> {
    (0..len).rev().find(|&i| enabled(i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_reactive::Signal;
    use penoos_ui_view::create_text;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    type R = RecordingRenderer;

    fn mount_tabs(active: Model<usize>, id: &'static str) -> Mounted<R> {
        mount(
            |r| {
                let panels: Vec<Slot<R>> = ["A", "B", "C"]
                    .into_iter()
                    .map(|text| Slot::new(move |r| create_text(r, text)))
                    .collect();
                tabs_with_id(r, id, active, &["A", "B", "C"], &panels)
            },
            RecordingRenderer::new(),
        )
    }

    fn fixture(selected: usize) -> (Mounted<R>, Model<usize>) {
        let active = Model::new(Signal::new(selected));
        (mount_tabs(active, "t"), active)
    }

    fn tab(m: &Mounted<R>, i: usize) -> RecordedNode {
        let r = m.renderer.borrow();
        r.children(r.children(m.root)[0])[i]
    }

    fn panel(m: &Mounted<R>, i: usize) -> RecordedNode {
        m.renderer.borrow().children(m.root)[1 + i]
    }

    fn attr(m: &Mounted<R>, node: RecordedNode, name: &str) -> Option<String> {
        m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    fn press(m: &Mounted<R>, node: RecordedNode, key: &str) -> KeyEvent {
        let event = KeyEvent::new(key);
        RecordingRenderer::fire_key_event(&m.renderer, node, &event);
        event
    }

    #[test]
    fn arrow_keys_move_focus_with_the_selection() {
        let (m, active) = fixture(0);
        let event = press(&m, tab(&m, 0), "ArrowRight");
        assert!(event.is_default_prevented());
        assert_eq!(active.get(), 1);
        assert_eq!(m.renderer.borrow().focused(), Some(tab(&m, 1)));
        press(&m, tab(&m, 1), "End");
        assert_eq!(m.renderer.borrow().focused(), Some(tab(&m, 2)));
        press(&m, tab(&m, 2), "Home");
        assert_eq!(m.renderer.borrow().focused(), Some(tab(&m, 0)));
        press(&m, tab(&m, 0), "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), Some(tab(&m, 2)));
    }

    #[test]
    fn selected_tab_is_the_model_index() {
        let (m, _) = fixture(1);
        assert_eq!(
            attr(&m, tab(&m, 1), "aria-selected").as_deref(),
            Some("true")
        );
        assert_eq!(
            attr(&m, tab(&m, 0), "aria-selected").as_deref(),
            Some("false")
        );
        assert_eq!(attr(&m, tab(&m, 1), "tabindex").as_deref(), Some("0"));
        assert_eq!(attr(&m, tab(&m, 0), "tabindex").as_deref(), Some("-1"));
        assert_eq!(attr(&m, panel(&m, 1), "hidden"), None);
        assert_eq!(attr(&m, panel(&m, 0), "hidden").as_deref(), Some(""));
    }

    #[test]
    fn selection_past_the_end_keeps_the_last_tab_in_order() {
        let (m, _) = fixture(9);
        assert_eq!(attr(&m, tab(&m, 2), "tabindex").as_deref(), Some("0"));
        assert_eq!(attr(&m, tab(&m, 0), "tabindex").as_deref(), Some("-1"));
    }

    #[test]
    fn tabs_and_panels_are_linked_by_id() {
        let (m, _) = fixture(0);
        assert_eq!(attr(&m, tab(&m, 1), "id").as_deref(), Some("t-tab-1"));
        assert_eq!(
            attr(&m, tab(&m, 1), "aria-controls").as_deref(),
            Some("t-panel-1")
        );
        assert_eq!(attr(&m, panel(&m, 1), "id").as_deref(), Some("t-panel-1"));
        assert_eq!(
            attr(&m, panel(&m, 1), "aria-labelledby").as_deref(),
            Some("t-tab-1")
        );
    }

    #[test]
    fn click_selects_a_tab_and_its_panel() {
        let (m, active) = fixture(0);
        RecordingRenderer::fire(&m.renderer, tab(&m, 2), "click");
        assert_eq!(active.get(), 2);
        assert_eq!(
            attr(&m, tab(&m, 2), "aria-selected").as_deref(),
            Some("true")
        );
        assert_eq!(attr(&m, panel(&m, 0), "hidden").as_deref(), Some(""));
        assert_eq!(attr(&m, panel(&m, 2), "hidden"), None);
    }

    #[test]
    fn arrow_keys_select_the_next_or_previous_tab_and_wrap() {
        let (m, active) = fixture(0);
        press(&m, tab(&m, 0), "ArrowRight");
        assert_eq!(active.get(), 1);
        press(&m, tab(&m, 2), "ArrowRight");
        assert_eq!(active.get(), 0);
        press(&m, tab(&m, 0), "ArrowLeft");
        assert_eq!(active.get(), 2);
    }

    #[test]
    fn home_and_end_select_the_first_and_last_tab() {
        let (m, active) = fixture(1);
        press(&m, tab(&m, 1), "End");
        assert_eq!(active.get(), 2);
        press(&m, tab(&m, 2), "Home");
        assert_eq!(active.get(), 0);
    }

    #[test]
    fn modified_and_unrelated_keys_do_nothing() {
        let (m, active) = fixture(0);
        let mut ctrl_right = KeyEvent::new("ArrowRight");
        ctrl_right.ctrl = true;
        RecordingRenderer::fire_key_event(&m.renderer, tab(&m, 0), &ctrl_right);
        assert!(!ctrl_right.is_default_prevented());
        let letter = press(&m, tab(&m, 0), "a");
        assert!(!letter.is_default_prevented());
        assert_eq!(active.get(), 0);
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    #[test]
    fn model_change_moves_the_tab_stop_and_the_visible_panel() {
        let (m, active) = fixture(0);
        active.set(1);
        assert_eq!(attr(&m, tab(&m, 1), "tabindex").as_deref(), Some("0"));
        assert_eq!(attr(&m, tab(&m, 0), "tabindex").as_deref(), Some("-1"));
        assert_eq!(attr(&m, panel(&m, 1), "hidden"), None);
        assert_eq!(attr(&m, panel(&m, 0), "hidden").as_deref(), Some(""));
    }

    #[test]
    fn disabled_tabs_are_skipped_by_arrows_and_ignore_clicks() {
        let active = Model::new(Signal::new(0));
        let m = mount(
            |r| {
                let panels: Vec<Slot<R>> = ["A", "B", "C"]
                    .into_iter()
                    .map(|text| Slot::new(move |r| create_text(r, text)))
                    .collect();
                tabs_with_disabled(
                    r,
                    "t",
                    active,
                    &["A", "B", "C"],
                    &[false, true, false],
                    &panels,
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(attr(&m, tab(&m, 1), "disabled").as_deref(), Some(""));
        press(&m, tab(&m, 0), "ArrowRight");
        assert_eq!(active.get(), 2, "the arrow skips the disabled middle tab");
        RecordingRenderer::fire(&m.renderer, tab(&m, 1), "click");
        assert_eq!(active.get(), 2, "a click on a disabled tab selects nothing");
    }

    fn props_mount(
        active: Model<usize>,
        configure: impl FnOnce(TabsProps) -> TabsProps,
    ) -> Mounted<R> {
        let props = configure(TabsProps::new("t", active, &["A", "B", "C"]));
        mount(
            |r| {
                let panels: Vec<Slot<R>> = ["A", "B", "C"]
                    .into_iter()
                    .map(|text| Slot::new(move |r| create_text(r, text)))
                    .collect();
                tabs_with(r, props, &panels)
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn vertical_tabs_move_with_up_and_down_and_ignore_left_and_right() {
        let active = Model::new(Signal::new(0));
        let m = props_mount(active, TabsProps::vertical);
        assert_eq!(
            attr(&m, tab(&m, 0), "aria-selected").as_deref(),
            Some("true")
        );
        let list = m.renderer.borrow().children(m.root)[0];
        assert_eq!(
            attr(&m, list, "aria-orientation").as_deref(),
            Some("vertical")
        );
        let right = press(&m, tab(&m, 0), "ArrowRight");
        assert!(!right.is_default_prevented());
        assert_eq!(active.get(), 0);
        press(&m, tab(&m, 0), "ArrowDown");
        assert_eq!(active.get(), 1);
        press(&m, tab(&m, 1), "ArrowUp");
        assert_eq!(active.get(), 0);
    }

    #[test]
    fn rtl_swaps_the_horizontal_arrows() {
        let active = Model::new(Signal::new(0));
        let m = props_mount(active, |p| p.rtl(true));
        press(&m, tab(&m, 0), "ArrowLeft");
        assert_eq!(active.get(), 1, "ArrowLeft selects the next tab");
        press(&m, tab(&m, 1), "ArrowRight");
        assert_eq!(active.get(), 0, "ArrowRight selects the previous tab");
    }

    #[test]
    fn disabled_builder_skips_the_tab_in_the_arrow_order() {
        let active = Model::new(Signal::new(0));
        let m = props_mount(active, |p| p.disabled(1));
        assert_eq!(attr(&m, tab(&m, 1), "disabled").as_deref(), Some(""));
        press(&m, tab(&m, 0), "ArrowRight");
        assert_eq!(active.get(), 2);
    }

    #[test]
    fn closable_tabs_have_a_close_button_that_reports_its_index() {
        let closed = Rc::new(std::cell::RefCell::new(Vec::new()));
        let sink = Rc::clone(&closed);
        let active = Model::new(Signal::new(0));
        let m = props_mount(active, move |p| {
            p.closable(move |i| sink.borrow_mut().push(i))
        });
        let close = {
            let r = m.renderer.borrow();
            r.children(r.children(m.root)[0])[3]
        };
        assert_eq!(attr(&m, close, "aria-label").as_deref(), Some("Close B"));
        RecordingRenderer::fire(&m.renderer, close, "click");
        assert_eq!(*closed.borrow(), [1]);
        assert_eq!(active.get(), 0, "closing does not change the selection");
    }

    #[test]
    fn shift_arrows_report_a_reorder_to_the_neighbour() {
        let moves = Rc::new(std::cell::RefCell::new(Vec::new()));
        let sink = Rc::clone(&moves);
        let active = Model::new(Signal::new(0));
        let m = props_mount(active, move |p| {
            p.on_reorder(move |from, to| sink.borrow_mut().push((from, to)))
        });
        let mut shifted = KeyEvent::new("ArrowRight");
        shifted.shift = true;
        RecordingRenderer::fire_key_event(&m.renderer, tab(&m, 1), &shifted);
        assert!(shifted.is_default_prevented());
        let mut at_start = KeyEvent::new("ArrowLeft");
        at_start.shift = true;
        RecordingRenderer::fire_key_event(&m.renderer, tab(&m, 0), &at_start);
        assert_eq!(*moves.borrow(), [(1, 2)]);
        assert_eq!(active.get(), 0, "reordering does not select or move focus");
        assert_eq!(m.renderer.borrow().focused(), None);
    }
}
