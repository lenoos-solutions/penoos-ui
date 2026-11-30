//! Tooltip: a short text that appears when the pointer or the keyboard reaches its trigger.
//!
//! | Parameter | Notes |
//! |-----------|-------|
//! | `text` | The tooltip text. It is also the source of the tooltip's id, so two tooltips with the same text share one id. Give each tooltip its own text. |
//! | `trigger` | The element the tooltip describes (a [`Slot`]). Empty slots render only the tooltip. |
//!
//! Behavior: the tooltip shows when the pointer enters the trigger or focus moves into it. It
//! hides when the pointer leaves, focus leaves, or Escape is pressed while it is open.
//!
//! Accessibility: the text is `role="tooltip"`, and the trigger gets `aria-describedby` that
//! names it. The text stays in the document while hidden, so the description is always
//! available to assistive technology.

use penoos_reactive::Signal;
use penoos_view::{
    add_key_listener, add_listener, append_child, set_attribute, Renderer, Shared, Slot,
};

use crate::util::{bind_attr, el, html_bool, text_in};

/// Builds a tooltip around `trigger`.
pub fn tooltip<R: Renderer>(r: &Shared<R>, text: &str, trigger: &Slot<R>) -> R::Node {
    let id = tooltip_id(text);
    let open = Signal::new(false);

    let wrapper = el(r, "span", &[("class", "penoos-tooltip")]);
    if let Some(node) = trigger.render(r) {
        set_attribute(r, &node, "aria-describedby", &id);
        append_child(r, &wrapper, &node);
    }
    add_listener(r, &wrapper, "focusin", Box::new(move || open.set(true)));

    let tip = el(
        r,
        "span",
        &[
            ("id", &id),
            ("role", "tooltip"),
            ("class", "penoos-tooltip__text"),
        ],
    );
    text_in(r, &tip, text);
    bind_attr(r, &tip, "hidden", move || html_bool(!open.get()));
    append_child(r, &wrapper, &tip);

    add_listener(
        r,
        &wrapper,
        "pointerenter",
        Box::new(move || open.set(true)),
    );
    add_listener(
        r,
        &wrapper,
        "pointerleave",
        Box::new(move || open.set(false)),
    );
    add_listener(r, &wrapper, "focusout", Box::new(move || open.set(false)));
    add_key_listener(r, &wrapper, move |event| {
        if event.key == "Escape" {
            open.set(false);
        }
    });
    wrapper
}

/// A stable id for the tooltip element, derived from its text so that server and client agree.
fn tooltip_id(text: &str) -> String {
    let slug: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    format!("penoos-tooltip-{slug}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{create_text, mount, KeyEvent, Mounted};

    fn attr(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> Option<String> {
        m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    /// Returns (trigger, tip) of a tooltip built by `mount`.
    fn parts(m: &Mounted<RecordingRenderer>) -> (RecordedNode, RecordedNode) {
        let r = m.renderer.borrow();
        (r.children(m.root)[0], r.children(m.root)[1])
    }

    fn build(text: &'static str) -> Mounted<RecordingRenderer> {
        mount(
            |r| {
                let trigger = Slot::new(|r| create_text(r, "Save"));
                tooltip(r, text, &trigger)
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn tip_is_described_by_the_trigger_and_hidden_until_hovered() {
        let m = build("Save the file");
        let (trigger, tip) = parts(&m);
        assert_eq!(attr(&m, tip, "role").as_deref(), Some("tooltip"));
        assert!(attr(&m, tip, "hidden").is_some());
        let id = attr(&m, tip, "id").expect("tip has an id");
        assert_eq!(
            attr(&m, trigger, "aria-describedby").as_deref(),
            Some(id.as_str())
        );
        RecordingRenderer::fire(&m.renderer, m.root, "pointerenter");
        assert!(attr(&m, tip, "hidden").is_none());
        RecordingRenderer::fire(&m.renderer, m.root, "pointerleave");
        assert!(attr(&m, tip, "hidden").is_some());
    }

    #[test]
    fn focus_shows_and_blur_hides() {
        let m = build("Undo");
        let (_, tip) = parts(&m);
        RecordingRenderer::fire(&m.renderer, m.root, "focusin");
        assert!(attr(&m, tip, "hidden").is_none());
        RecordingRenderer::fire(&m.renderer, m.root, "focusout");
        assert!(attr(&m, tip, "hidden").is_some());
    }

    #[test]
    fn escape_dismisses_an_open_tooltip() {
        let m = build("Redo");
        let (_, tip) = parts(&m);
        RecordingRenderer::fire(&m.renderer, m.root, "pointerenter");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &KeyEvent::new("Escape"));
        assert!(attr(&m, tip, "hidden").is_some());
    }

    #[test]
    fn root_keeps_the_tooltip_class_and_the_id_follows_the_text() {
        let m = build("Tip");
        assert_eq!(attr(&m, m.root, "class").as_deref(), Some("penoos-tooltip"));
        assert_eq!(tooltip_id("Save the file"), "penoos-tooltip-save-the-file");
    }
}
