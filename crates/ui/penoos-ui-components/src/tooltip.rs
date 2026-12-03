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

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use penoos_ui_platform::{TimerId, Timers};
use penoos_ui_reactive::{Signal, on_cleanup};
use penoos_ui_view::{
    Renderer, Shared, Slot, add_key_listener, add_listener, append_child, set_attribute,
};

use crate::util::{bind_attr, el, html_bool, text_in};

/// Builds a tooltip around `trigger`. It shows and hides at once.
pub fn tooltip<R: Renderer>(r: &Shared<R>, text: &str, trigger: &Slot<R>) -> R::Node {
    let open = Signal::new(false);
    tooltip_node(
        r,
        text,
        trigger,
        open,
        Rc::new(move |value| open.set(value)),
    )
}

/// Builds a tooltip that waits `show_after` before it shows and `hide_after` before it hides, so
/// a pointer that only crosses the trigger shows nothing. The delays run through the `timers`
/// port. A zero delay acts at once. Escape hides it after `hide_after`.
pub fn tooltip_with_delays<R: Renderer>(
    r: &Shared<R>,
    text: &str,
    trigger: &Slot<R>,
    timers: Rc<dyn Timers>,
    show_after: Duration,
    hide_after: Duration,
) -> R::Node {
    let open = Signal::new(false);
    let set = delayed_setter(timers, open, show_after, hide_after);
    tooltip_node(r, text, trigger, open, set)
}

/// Sets `open` after the delay for its direction, cancelling a pending change first. A delay of
/// zero sets it at once. The pending change is cancelled when the scope ends.
fn delayed_setter(
    timers: Rc<dyn Timers>,
    open: Signal<bool>,
    show_after: Duration,
    hide_after: Duration,
) -> Rc<dyn Fn(bool)> {
    let pending: Rc<Cell<Option<TimerId>>> = Rc::default();
    let (cleanup_timers, cleanup_pending) = (Rc::clone(&timers), Rc::clone(&pending));
    let _ = on_cleanup(move || {
        if let Some(id) = cleanup_pending.take() {
            cleanup_timers.clear_timeout(id);
        }
    });
    Rc::new(move |value| {
        if let Some(id) = pending.take() {
            timers.clear_timeout(id);
        }
        let delay = if value { show_after } else { hide_after };
        if delay.is_zero() {
            open.set(value);
        } else {
            pending.set(Some(
                timers.set_timeout(delay, Box::new(move || open.set(value))),
            ));
        }
    })
}

/// The tooltip element and its listeners. `set` changes `open`, possibly after a delay.
fn tooltip_node<R: Renderer>(
    r: &Shared<R>,
    text: &str,
    trigger: &Slot<R>,
    open: Signal<bool>,
    set: Rc<dyn Fn(bool)>,
) -> R::Node {
    let id = tooltip_id(text);

    let wrapper = el(r, "span", &[("class", "penoos-tooltip")]);
    if let Some(node) = trigger.render(r) {
        set_attribute(r, &node, "aria-describedby", &id);
        append_child(r, &wrapper, &node);
    }
    let show = Rc::clone(&set);
    add_listener(r, &wrapper, "focusin", Box::new(move || show(true)));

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

    let (enter, leave, blur) = (Rc::clone(&set), Rc::clone(&set), Rc::clone(&set));
    add_listener(r, &wrapper, "pointerenter", Box::new(move || enter(true)));
    add_listener(r, &wrapper, "pointerleave", Box::new(move || leave(false)));
    add_listener(r, &wrapper, "focusout", Box::new(move || blur(false)));
    add_key_listener(r, &wrapper, move |event| {
        if event.key == "Escape" {
            set(false);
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
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{KeyEvent, Mounted, create_text, mount};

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

    #[test]
    fn delays_show_and_hide_the_tip_through_the_timers_port() {
        use penoos_ui_platform::fake::FakeTimers;
        use std::time::Duration;

        let timers = Rc::new(FakeTimers::new());
        let clock = timers.clone();
        let m = mount(
            move |r| {
                let trigger = Slot::new(|r| create_text(r, "Save"));
                tooltip_with_delays(
                    r,
                    "Save file",
                    &trigger,
                    clock,
                    Duration::from_millis(300),
                    Duration::from_millis(100),
                )
            },
            RecordingRenderer::new(),
        );
        let (_, tip) = parts(&m);
        RecordingRenderer::fire(&m.renderer, m.root, "pointerenter");
        timers.advance(Duration::from_millis(299));
        assert!(attr(&m, tip, "hidden").is_some());
        timers.advance(Duration::from_millis(1));
        assert!(attr(&m, tip, "hidden").is_none());

        RecordingRenderer::fire(&m.renderer, m.root, "pointerleave");
        timers.advance(Duration::from_millis(99));
        assert!(attr(&m, tip, "hidden").is_none());
        timers.advance(Duration::from_millis(1));
        assert!(attr(&m, tip, "hidden").is_some());
    }

    #[test]
    fn leaving_before_the_show_delay_cancels_the_show() {
        use penoos_ui_platform::fake::FakeTimers;
        use std::time::Duration;

        let timers = Rc::new(FakeTimers::new());
        let clock = timers.clone();
        let m = mount(
            move |r| {
                let trigger = Slot::new(|r| create_text(r, "Save"));
                tooltip_with_delays(
                    r,
                    "Save file",
                    &trigger,
                    clock,
                    Duration::from_millis(300),
                    Duration::ZERO,
                )
            },
            RecordingRenderer::new(),
        );
        let (_, tip) = parts(&m);
        RecordingRenderer::fire(&m.renderer, m.root, "pointerenter");
        RecordingRenderer::fire(&m.renderer, m.root, "pointerleave");
        timers.advance(Duration::from_secs(1));
        assert!(attr(&m, tip, "hidden").is_some());
    }
}
