//! Spinner: a loading indicator that announces its label once.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | Announced, such as "Loading results". |
//! | `size` | `Md` | [`SpinnerSize`], set as a `penoos-spinner--sm`, `--md`, or `--lg` class. Set with [`spinner_with`]. |
//! | `caption` | none | Visible text shown next to the spinner. Set with [`spinner_with`]. |
//!
//! Accessibility: `role="status"` with `aria-label`. The animation stops under reduced motion.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use penoos_ui_platform::Timers;
use penoos_ui_view::{Renderer, Shared, append_child, remove_attribute};

use crate::util::{Dismiss, classes, dismiss_after, el, text_in};

/// The size of a spinner built with [`spinner_with`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpinnerSize {
    /// A small spinner for a line of text or a button.
    Sm,
    /// The default size.
    #[default]
    Md,
    /// A large spinner for a region or a full page.
    Lg,
}

impl SpinnerSize {
    fn class(self) -> &'static str {
        match self {
            Self::Sm => "penoos-spinner--sm",
            Self::Md => "penoos-spinner--md",
            Self::Lg => "penoos-spinner--lg",
        }
    }
}

/// The props of [`spinner_with`].
pub struct SpinnerProps {
    label: String,
    size: SpinnerSize,
    caption: Option<String>,
}

impl SpinnerProps {
    /// Props for a spinner that announces `label`.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            size: SpinnerSize::default(),
            caption: None,
        }
    }

    /// Sets the size.
    #[must_use]
    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    /// Shows `text` next to the spinner. It is visible and is read with the label.
    #[must_use]
    pub fn caption(mut self, text: &str) -> Self {
        self.caption = Some(text.to_owned());
        self
    }
}

/// Builds a spinner with a size and, optionally, a visible caption.
pub fn spinner_with<R: Renderer>(r: &Shared<R>, props: SpinnerProps) -> R::Node {
    let SpinnerProps {
        label,
        size,
        caption,
    } = props;
    let class = classes(["penoos-spinner", size.class()]);
    let Some(text) = caption else {
        return el(
            r,
            "span",
            &[
                ("role", "status"),
                ("aria-label", &label),
                ("class", &class),
            ],
        );
    };
    let root = el(
        r,
        "span",
        &[
            ("role", "status"),
            ("aria-label", &label),
            ("class", "penoos-spinner-row"),
        ],
    );
    let mark = el(r, "span", &[("class", &class), ("aria-hidden", "true")]);
    append_child(r, &root, &mark);
    let caption_node = el(r, "span", &[("class", "penoos-spinner__caption")]);
    text_in(r, &caption_node, &text);
    append_child(r, &root, &caption_node);
    root
}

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
        use penoos_ui_platform::fake::FakeTimers;
        use penoos_ui_view::mount;
        use penoos_ui_view::testing::RecordingRenderer;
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

    #[test]
    fn each_size_sets_its_class() {
        use crate::util::has_class_attr;
        use penoos_ui_view::mount;
        use penoos_ui_view::testing::RecordingRenderer;

        for (size, class) in [
            (SpinnerSize::Sm, "penoos-spinner--sm"),
            (SpinnerSize::Md, "penoos-spinner--md"),
            (SpinnerSize::Lg, "penoos-spinner--lg"),
        ] {
            let m = mount(
                move |r| spinner_with(r, SpinnerProps::new("Loading").size(size)),
                RecordingRenderer::new(),
            );
            assert!(
                has_class_attr(&m.renderer.borrow(), m.root, class),
                "{class}"
            );
        }
    }

    #[test]
    fn a_caption_is_visible_text_beside_the_spinner_and_the_label_is_kept() {
        use penoos_ui_view::mount;
        use penoos_ui_view::testing::RecordingRenderer;

        let m = mount(
            |r| spinner_with(r, SpinnerProps::new("Saving").caption("Saving changes")),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("status"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Saving"));
        let caption = r.children(m.root)[1];
        assert_eq!(r.text(r.children(caption)[0]), Some("Saving changes"));
    }
}
