//! Marquee: a line of text that scrolls across the width, for short notices.
//!
//! | Argument | Notes |
//! |----------|-------|
//! | `text` | The message. It is shown twice in the scrolling track so the loop has no gap. |
//!
//! Behavior: the track scrolls with a CSS animation. It pauses while the pointer is over the
//! marquee or while focus is inside it, by setting the `is-paused` class. The stylesheet turns
//! the animation off under `prefers-reduced-motion`.
//!
//! Accessibility: the scrolling track is `aria-hidden`. A visually hidden copy of the text holds
//! the text alternative, and it is focusable, so keyboard users can focus it to pause the motion.
//!
//! Speed, direction, and a pause button are not implemented yet.

use penoos_view::{add_listener, append_child, set_class, Renderer, Shared};

use crate::util::{el, text_in};

/// Builds a marquee that scrolls `text`.
pub fn marquee<R: Renderer>(r: &Shared<R>, text: &str) -> R::Node {
    let root = el(r, "div", &[("class", "penoos-marquee")]);

    let alternative = el(
        r,
        "span",
        &[
            ("class", "penoos-marquee__text penoos-visually-hidden"),
            ("tabindex", "0"),
        ],
    );
    text_in(r, &alternative, text);
    append_child(r, &root, &alternative);

    let track = el(
        r,
        "span",
        &[("class", "penoos-marquee__track"), ("aria-hidden", "true")],
    );
    for _ in 0..2 {
        let item = el(r, "span", &[("class", "penoos-marquee__item")]);
        text_in(r, &item, text);
        append_child(r, &track, &item);
    }
    append_child(r, &root, &track);

    set_paused_on(r, &root, "mouseenter", true);
    set_paused_on(r, &root, "mouseleave", false);
    set_paused_on(r, &root, "focusin", true);
    set_paused_on(r, &root, "focusout", false);
    root
}

fn set_paused_on<R: Renderer>(r: &Shared<R>, node: &R::Node, event: &str, paused: bool) {
    let (target_r, target) = (Shared::clone(r), node.clone());
    add_listener(
        r,
        node,
        event,
        Box::new(move || set_class(&target_r, &target, "is-paused", paused)),
    );
}

#[cfg(test)]
mod tests {
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    use super::*;

    fn build() -> Mounted<RecordingRenderer> {
        mount(|r| marquee(r, "Breaking news"), RecordingRenderer::new())
    }

    fn parts(m: &Mounted<RecordingRenderer>) -> (RecordedNode, RecordedNode) {
        let r = m.renderer.borrow();
        let children = r.children(m.root);
        (children[0], children[1])
    }

    #[test]
    fn text_alternative_is_focusable_and_not_hidden() {
        let m = build();
        let (alternative, _) = parts(&m);
        let r = m.renderer.borrow();
        assert_eq!(r.text(r.children(alternative)[0]), Some("Breaking news"));
        assert_eq!(r.attr(alternative, "tabindex"), Some("0"));
        assert_eq!(r.attr(alternative, "aria-hidden"), None);
    }

    #[test]
    fn scrolling_track_is_hidden_and_repeats_the_text_for_a_seamless_loop() {
        let m = build();
        let (_, track) = parts(&m);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(track, "aria-hidden"), Some("true"));
        let copies = r.children(track);
        assert_eq!(copies.len(), 2);
        for copy in copies {
            assert_eq!(r.text(r.children(*copy)[0]), Some("Breaking news"));
        }
    }

    #[test]
    fn pointer_over_the_marquee_pauses_it_and_leaving_resumes() {
        let m = build();
        RecordingRenderer::fire(&m.renderer, m.root, "mouseenter");
        assert!(m.renderer.borrow().has_class(m.root, "is-paused"));
        RecordingRenderer::fire(&m.renderer, m.root, "mouseleave");
        assert!(!m.renderer.borrow().has_class(m.root, "is-paused"));
    }

    #[test]
    fn focus_inside_the_marquee_pauses_it_and_leaving_resumes() {
        let m = build();
        RecordingRenderer::fire(&m.renderer, m.root, "focusin");
        assert!(m.renderer.borrow().has_class(m.root, "is-paused"));
        RecordingRenderer::fire(&m.renderer, m.root, "focusout");
        assert!(!m.renderer.borrow().has_class(m.root, "is-paused"));
    }
}
