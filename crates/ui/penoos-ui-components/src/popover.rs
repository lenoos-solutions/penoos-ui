//! Popover: a panel of rich content that opens from a trigger and stays on screen until dismissed.
//!
//! | Parameter | Notes |
//! |-----------|-------|
//! | `open` | A `Signal<bool>` for the open state. The trigger and Escape write it. |
//! | `trigger` | The element that opens the popover (a [`Slot`]). It gets the click handler and the ARIA state. |
//! | `body` | The content of the panel (a [`Slot`]). |
//!
//! Behavior: a click on the trigger toggles the panel. Escape closes it from anywhere inside the
//! popover and returns focus to the trigger. The panel stays in the document while closed and is
//! `hidden`, so bound state is always consistent.
//!
//! Accessibility: the trigger carries `aria-haspopup="dialog"` and `aria-expanded`, and the panel
//! is `role="dialog"`. The panel is not modal, so focus is not trapped in it.
//!
//! [`popover_modal`] is the modal variant. Its panel is `aria-modal="true"`. Opening moves focus
//! into it, Tab stays inside, and focus that moves outside returns to it. Closing returns focus to
//! the trigger.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_platform::Pointer;
use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    Prop, Renderer, Shared, Slot, add_key_listener, add_listener, append_child, set_attribute,
};

use crate::dialog::{
    SharedClose, close_on_outside_focus, close_on_outside_press, focus_when_opened,
    keep_focus_inside, return_focus_on_close, trap_tab,
};
use crate::util::{bind_attr, el, html_bool};

/// Builds a popover that also closes when a press lands outside it, or when focus moves outside
/// it, through the `pointer` port. Closing an outside press or focus does not move focus.
pub fn popover_closing_outside<R: Renderer>(
    r: &Shared<R>,
    open: Signal<bool>,
    trigger: &Slot<R>,
    body: &Slot<R>,
    pointer: Rc<dyn Pointer<Target = R::Node>>,
) -> R::Node {
    let root = popover(r, open, trigger, body);
    let close: SharedClose = Rc::new(RefCell::new(Box::new(move || open.set(false))));
    close_on_outside_focus(
        &root,
        Prop::new(open),
        Rc::clone(&pointer),
        Rc::clone(&close),
    );
    close_on_outside_press(&root, Prop::new(open), pointer, close);
    root
}

/// Builds a modal popover. While it is open, Tab and Shift+Tab stay inside its panel, and focus
/// that moves to the page outside the panel returns to it, through the `pointer` port. Opening
/// moves focus into the panel, and closing returns focus to the trigger.
pub fn popover_modal<R: Renderer>(
    r: &Shared<R>,
    open: Signal<bool>,
    trigger: &Slot<R>,
    body: &Slot<R>,
    pointer: Rc<dyn Pointer<Target = R::Node>>,
) -> R::Node {
    let (root, panel) = popover_parts(r, open, trigger, body);
    set_attribute(r, &panel, "aria-modal", "true");
    set_attribute(r, &panel, "tabindex", "-1");
    return_focus_on_close(r, open);
    focus_when_opened(r, &panel, open);
    keep_focus_inside(r, &panel, Prop::new(open), pointer);
    trap_tab(r, &panel, open);
    root
}

/// Builds a popover.
pub fn popover<R: Renderer>(
    r: &Shared<R>,
    open: Signal<bool>,
    trigger: &Slot<R>,
    body: &Slot<R>,
) -> R::Node {
    popover_parts(r, open, trigger, body).0
}

/// Builds a popover and returns its root and its panel.
fn popover_parts<R: Renderer>(
    r: &Shared<R>,
    open: Signal<bool>,
    trigger: &Slot<R>,
    body: &Slot<R>,
) -> (R::Node, R::Node) {
    let root = el(r, "div", &[("class", "penoos-popover")]);
    let mut trigger_node = None;
    if let Some(node) = trigger.render(r) {
        set_attribute(r, &node, "aria-haspopup", "dialog");
        bind_attr(r, &node, "aria-expanded", move || {
            Some(if open.get() { "true" } else { "false" }.to_owned())
        });
        add_listener(r, &node, "click", Box::new(move || open.set(!open.get())));
        append_child(r, &root, &node);
        trigger_node = Some(node);
    }
    let panel = el(
        r,
        "div",
        &[("role", "dialog"), ("class", "penoos-popover__panel")],
    );
    if let Some(b) = body.render(r) {
        append_child(r, &panel, &b)
    }
    bind_attr(r, &panel, "hidden", move || html_bool(!open.get()));
    append_child(r, &root, &panel);
    let focus_r = Shared::clone(r);
    add_key_listener(r, &root, move |event| {
        if event.key == "Escape" && open.get() {
            open.set(false);
            if let Some(node) = &trigger_node {
                penoos_ui_view::focus(&focus_r, node);
            }
        }
    });
    (root, panel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, create_text, mount};

    fn attr(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> Option<String> {
        m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    /// Returns (trigger, panel) of a popover built by `mount`.
    fn parts(m: &Mounted<RecordingRenderer>) -> (RecordedNode, RecordedNode) {
        let r = m.renderer.borrow();
        (r.children(m.root)[0], r.children(m.root)[1])
    }

    fn build(open: Signal<bool>) -> Mounted<RecordingRenderer> {
        mount(
            |r| {
                let trigger = Slot::new(|r| create_text(r, "Open"));
                let body = Slot::new(|r| create_text(r, "Menu"));
                popover(r, open, &trigger, &body)
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn panel_is_a_dialog_and_follows_the_open_signal() {
        let open = Signal::new(false);
        let m = build(open);
        let (_, panel) = parts(&m);
        assert_eq!(attr(&m, panel, "role").as_deref(), Some("dialog"));
        assert!(attr(&m, panel, "hidden").is_some());
        open.set(true);
        assert!(attr(&m, panel, "hidden").is_none());
    }

    #[test]
    fn trigger_click_toggles_and_reports_expanded() {
        let open = Signal::new(false);
        let m = build(open);
        let (trigger, _) = parts(&m);
        assert_eq!(
            attr(&m, trigger, "aria-haspopup").as_deref(),
            Some("dialog")
        );
        assert_eq!(attr(&m, trigger, "aria-expanded").as_deref(), Some("false"));
        RecordingRenderer::fire(&m.renderer, trigger, "click");
        assert!(open.get());
        assert_eq!(attr(&m, trigger, "aria-expanded").as_deref(), Some("true"));
        RecordingRenderer::fire(&m.renderer, trigger, "click");
        assert!(!open.get());
    }

    #[test]
    fn escape_closes_from_inside_the_popover_and_returns_focus_to_the_trigger() {
        let open = Signal::new(true);
        let m = build(open);
        let (trigger, panel) = parts(&m);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Escape");
        assert!(!open.get());
        assert!(attr(&m, panel, "hidden").is_some());
        assert_eq!(m.renderer.borrow().focused(), Some(trigger));
    }

    /// A modal popover whose panel holds two buttons, with the fake pointer that reports focus.
    fn modal(
        open: Signal<bool>,
        pointer: Rc<penoos_ui_platform::fake::FakePointer<RecordedNode>>,
    ) -> Mounted<RecordingRenderer> {
        use penoos_ui_view::{append_child, create_element};
        mount(
            move |r| {
                let trigger = Slot::new(|r| create_text(r, "Open"));
                let body = Slot::new(|r| {
                    let wrap = create_element(r, "div");
                    for _ in 0..2 {
                        append_child(r, &wrap, &create_element(r, "button"));
                    }
                    wrap
                });
                popover_modal(r, open, &trigger, &body, pointer.clone())
            },
            RecordingRenderer::new(),
        )
    }

    /// The modal's panel and its two buttons.
    fn modal_parts(m: &Mounted<RecordingRenderer>) -> (RecordedNode, Vec<RecordedNode>) {
        let r = m.renderer.borrow();
        let panel = r.children(m.root)[1];
        let wrap = r.children(panel)[0];
        (panel, r.children(wrap).to_vec())
    }

    #[test]
    fn modal_panel_is_a_modal_dialog_that_takes_focus_when_opened() {
        use penoos_ui_platform::fake::FakePointer;
        let open = Signal::new(false);
        let m = modal(open, Rc::new(FakePointer::new()));
        let (panel, _) = modal_parts(&m);
        assert_eq!(attr(&m, panel, "aria-modal").as_deref(), Some("true"));
        assert_eq!(attr(&m, panel, "tabindex").as_deref(), Some("-1"));
        open.set(true);
        assert_eq!(m.renderer.borrow().focused(), Some(panel));
    }

    #[test]
    fn tab_from_the_last_button_wraps_to_the_first() {
        use penoos_ui_platform::fake::FakePointer;
        let open = Signal::new(true);
        let m = modal(open, Rc::new(FakePointer::new()));
        let (panel, buttons) = modal_parts(&m);
        penoos_ui_view::focus(&m.renderer, &buttons[1]);
        let tab = penoos_ui_view::KeyEvent::new("Tab");
        RecordingRenderer::fire_key_event(&m.renderer, panel, &tab);
        assert!(tab.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(buttons[0]));
    }

    #[test]
    fn focus_that_leaves_the_open_modal_returns_to_its_panel() {
        use penoos_ui_platform::fake::FakePointer;
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let open = Signal::new(true);
        let m = modal(open, pointer.clone());
        let (panel, _) = modal_parts(&m);
        let outside = m.renderer.borrow_mut().create_element("button");
        pointer.focus_moved_to(outside);
        assert_eq!(m.renderer.borrow().focused(), Some(panel));
    }

    #[test]
    fn closing_the_modal_returns_focus_to_the_trigger() {
        use penoos_ui_platform::fake::FakePointer;
        let open = Signal::new(false);
        let m = modal(open, Rc::new(FakePointer::new()));
        let trigger = m.renderer.borrow().children(m.root)[0];
        penoos_ui_view::focus(&m.renderer, &trigger);
        open.set(true);
        open.set(false);
        assert_eq!(m.renderer.borrow().focused(), Some(trigger));
    }
}
