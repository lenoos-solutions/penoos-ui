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
//! Accessibility: a `toolbar` role. Each item is a button whose label is its name.

use std::rc::Rc;

use penoos_reactive::Signal;
use penoos_view::{add_listener, append_child, Renderer, Shared};

use crate::tabs::{add_roving_keys, roving_stop, roving_tabindex};
use crate::util::{bind_attr, el, text_in};

/// Builds a toolbar with one button per label.
pub fn toolbar<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let root = el(r, "div", &[("role", "toolbar")]);
    let count = items.len();
    let stop = Signal::new(0usize);
    let mut nodes = Vec::with_capacity(count);
    for (i, label) in items.iter().enumerate() {
        let item = el(r, "button", &[("type", "button"), ("class", "penoos-tool")]);
        text_in(r, &item, label);
        bind_attr(r, &item, "tabindex", move || {
            Some(roving_tabindex(roving_stop(stop.get(), count) == i))
        });
        add_listener(r, &item, "click", Box::new(move || stop.set(i)));
        append_child(r, &root, &item);
        nodes.push(item);
    }
    add_roving_keys(r, &Rc::new(nodes), move |next| stop.set(next), |_| true);
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, KeyEvent, Mounted};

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
}
