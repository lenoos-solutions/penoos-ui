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

use std::rc::Rc;

use penoos_view::{
    add_key_listener, add_listener, append_child, focus, KeyEvent, Model, Renderer, Shared, Slot,
};

use crate::util::{bind_attr, el, html_bool, text_in};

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
    let root = el(r, "div", &[("class", "penoos-tabs")]);
    let list = el(r, "div", &[("role", "tablist")]);
    let count = labels.len();
    let mut tab_nodes = Vec::with_capacity(count);
    for (i, label) in labels.iter().enumerate() {
        let (tab_id, panel_id) = ids(id, i);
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
        bind_attr(r, &tab, "aria-selected", move || {
            Some(if active.get() == i { "true" } else { "false" }.to_owned())
        });
        bind_attr(r, &tab, "tabindex", move || {
            Some(roving_tabindex(roving_stop(active.get(), count) == i))
        });
        add_listener(r, &tab, "click", Box::new(move || active.set(i)));
        append_child(r, &list, &tab);
        tab_nodes.push(tab);
    }
    add_roving_keys(r, &Rc::new(tab_nodes), move |next| active.set(next));
    append_child(r, &root, &list);

    for (i, panel) in panels.iter().enumerate() {
        let (tab_id, panel_id) = ids(id, i);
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

fn ids(id: &str, index: usize) -> (String, String) {
    (format!("{id}-tab-{index}"), format!("{id}-panel-{index}"))
}

/// Makes arrow, Home, and End keys move between `items`. A handled key cancels its default
/// action, calls `select` with the target, and moves keyboard focus to the target.
pub(crate) fn add_roving_keys<R: Renderer>(
    r: &Shared<R>,
    items: &Rc<Vec<R::Node>>,
    select: impl Fn(usize) + Clone + 'static,
) {
    let count = items.len();
    for index in 0..count {
        let node = items[index].clone();
        let renderer = Shared::clone(r);
        let items = Rc::clone(items);
        let select = select.clone();
        add_key_listener(r, &node, move |key: &KeyEvent| {
            let Some(next) = roving_target(key, index, count) else {
                return;
            };
            key.prevent_default();
            select(next);
            focus(&renderer, &items[next]);
        });
    }
}

/// The item in the tab order: the selected one, or the last item when the selection is past the end.
pub(crate) fn roving_stop(selected: usize, len: usize) -> usize {
    selected.min(len.saturating_sub(1))
}

/// The `tabindex` of an item: `0` for the tab stop, `-1` for the others.
pub(crate) fn roving_tabindex(is_stop: bool) -> String {
    if is_stop { "0" } else { "-1" }.to_owned()
}

/// The item that an arrow, Home, or End key moves to from `current`. `None` for other keys and
/// for keys with Control, Alt, or Meta held.
pub(crate) fn roving_target(key: &KeyEvent, current: usize, len: usize) -> Option<usize> {
    if len == 0 || key.ctrl || key.alt || key.meta {
        return None;
    }
    match key.key.as_str() {
        "ArrowRight" => Some((current + 1) % len),
        "ArrowLeft" => Some((current + len - 1) % len),
        "Home" => Some(0),
        "End" => Some(len - 1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_reactive::Signal;
    use penoos_view::create_text;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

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
}
