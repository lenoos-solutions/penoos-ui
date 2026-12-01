//! Spinner: a loading indicator that announces its label once.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | Announced, such as "Loading results". |
//!
//! Accessibility: `role="status"` with `aria-label`. The animation stops under reduced motion.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use penoos_platform::Timers;
use penoos_view::{append_child, remove_attribute, Renderer, Shared};

use crate::util::{dismiss_after, el, text_in, Dismiss};

/// Builds a spinner that also shows `slow` once `after` has passed, through the `timers` port. It
/// is for a request that takes too long, so the user learns that waiting may not help.
pub fn spinner_with_timeout<R: Renderer>(
    r: &Shared<R>,
    label: &str,
    timers: Rc<dyn Timers>,
    after: Duration,
    slow: &str,
) -> R::Node {
    let wrapper = el(r, "span", &[("class", "penoos-spinner-wrap")]);
    append_child(r, &wrapper, &spinner(r, label));
    let note = el(
        r,
        "p",
        &[
            ("class", "penoos-spinner__slow"),
            ("aria-live", "polite"),
            ("hidden", ""),
        ],
    );
    text_in(r, &note, slow);
    append_child(r, &wrapper, &note);
    let (handle, reveal) = (Shared::clone(r), note.clone());
    let show: Dismiss = Rc::new(RefCell::new(Box::new(move || {
        remove_attribute(&handle, &reveal, "hidden");
    })));
    dismiss_after(timers, after, None, show);
    wrapper
}

/// Builds a spinner that announces `label`.
pub fn spinner<R: Renderer>(r: &Shared<R>, label: &str) -> R::Node {
    el(
        r,
        "span",
        &[
            ("role", "status"),
            ("aria-label", label),
            ("class", "penoos-spinner"),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slow_message_is_hidden_until_the_timeout_passes() {
        use penoos_platform::fake::FakeTimers;
        use penoos_view::mount;
        use penoos_view::testing::RecordingRenderer;
        use std::rc::Rc;
        use std::time::Duration;

        let timers = Rc::new(FakeTimers::new());
        let clock = timers.clone();
        let m = mount(
            move |r| {
                spinner_with_timeout(
                    r,
                    "Loading results",
                    clock,
                    Duration::from_secs(5),
                    "Still working. Check your connection.",
                )
            },
            RecordingRenderer::new(),
        );
        let note = m.renderer.borrow().children(m.root)[1];
        assert!(m.renderer.borrow().attr(note, "hidden").is_some());
        timers.advance(Duration::from_secs(5));
        assert!(m.renderer.borrow().attr(note, "hidden").is_none());
    }
}
