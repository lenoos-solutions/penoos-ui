//! Toast: a short message that is announced to assistive technology.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `tone` | required | `Info`, `Success`, `Warning`, `Danger`. Sets the role and the color. |
//! | `message` | required | The text. |
//! | `title` | none | A bold line above the message. |
//! | `visible` | `true` | Reactive `Signal<bool>`. When `false` the toast is hidden with the `hidden` attribute. |
//! | `on_dismiss` | none | Runs when the "Dismiss" button is pressed. The button appears only when this is set. |
//!
//! Role: `alert` for `Warning` and `Danger`, which interrupt the user. `status` for `Info` and
//! `Success`, which are announced politely. The region exists in the page before it shows, so
//! its content is announced when it changes. The dismiss handler should set the `visible`
//! signal to `false`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use penoos_platform::{TimerId, Timers};
use penoos_reactive::{effect, on_cleanup, Signal};
use penoos_view::{add_listener, append_child, Prop, Renderer, Shared};

use crate::util::{bind_attr, classes, el, html_bool, text_in};

/// The dismiss handler, shared by the button and the auto-dismiss timer.
type Dismiss = Rc<RefCell<Box<dyn FnMut()>>>;

/// Toast tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastTone {
    /// Informational.
    Info,
    /// Success.
    Success,
    /// Warning.
    Warning,
    /// Dangerous action or error.
    Danger,
}

impl ToastTone {
    fn role(self) -> &'static str {
        match self {
            Self::Warning | Self::Danger => "alert",
            Self::Info | Self::Success => "status",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Info => "penoos-toast--info",
            Self::Success => "penoos-toast--success",
            Self::Warning => "penoos-toast--warning",
            Self::Danger => "penoos-toast--danger",
        }
    }
}

/// The props of [`toast`].
pub struct ToastProps {
    tone: ToastTone,
    message: String,
    title: Option<String>,
    visible: Option<Prop<bool>>,
    on_dismiss: Option<Dismiss>,
    auto_dismiss: Option<(Rc<dyn Timers>, Duration)>,
}

impl ToastProps {
    /// Props for a toast with a `tone` and a `message`.
    pub fn new(tone: ToastTone, message: &str) -> Self {
        Self {
            tone,
            message: message.to_owned(),
            title: None,
            visible: None,
            on_dismiss: None,
            auto_dismiss: None,
        }
    }

    /// Sets a bold title above the message.
    #[must_use]
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_owned());
        self
    }

    /// Binds visibility to the parent's signal.
    #[must_use]
    pub fn visible(mut self, visible: Signal<bool>) -> Self {
        self.visible = Some(Prop::new(visible));
        self
    }

    /// Sets the handler for the "Dismiss" button, which makes the button appear.
    #[must_use]
    pub fn on_dismiss(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(RefCell::new(Box::new(handler))));
        self
    }

    /// Runs the dismiss handler `after` a delay, measured from when the toast is shown. The
    /// timer uses the `timers` port, is cancelled when the toast is hidden or removed, and starts
    /// again when it is shown. It needs an `on_dismiss` handler, which should set `visible` to
    /// false.
    #[must_use]
    pub fn auto_dismiss(mut self, timers: Rc<dyn Timers>, after: Duration) -> Self {
        self.auto_dismiss = Some((timers, after));
        self
    }
}

/// Builds a toast.
pub fn toast<R: Renderer>(r: &Shared<R>, props: ToastProps) -> R::Node {
    let ToastProps {
        tone,
        message,
        title,
        visible,
        on_dismiss,
        auto_dismiss,
    } = props;
    let class = classes(["penoos-toast", tone.class()]);
    let node = el(r, "div", &[("role", tone.role()), ("class", &class)]);
    let shown = visible;
    if let Some(visible) = visible {
        bind_attr(r, &node, "hidden", move || html_bool(!visible.get()));
    }
    if let Some(title) = &title {
        let heading = el(r, "strong", &[("class", "penoos-toast__title")]);
        text_in(r, &heading, title);
        append_child(r, &node, &heading);
    }
    let body = el(r, "span", &[("class", "penoos-toast__message")]);
    text_in(r, &body, &message);
    append_child(r, &node, &body);
    if let Some(on_dismiss) = on_dismiss {
        // The label is the only text, so the icon is drawn by CSS and the message stays the
        // only text in the toast.
        let dismiss = el(
            r,
            "button",
            &[
                ("type", "button"),
                ("class", "penoos-toast__dismiss"),
                ("aria-label", "Dismiss"),
            ],
        );
        let button_handler = Rc::clone(&on_dismiss);
        add_listener(
            r,
            &dismiss,
            "click",
            Box::new(move || (button_handler.borrow_mut())()),
        );
        append_child(r, &node, &dismiss);
        if let Some((timers, after)) = auto_dismiss {
            dismiss_after(timers, after, shown, on_dismiss);
        }
    }
    node
}

/// Calls `dismiss` after `after`, each time the toast is shown (or from the start when it has no
/// `visible` signal). Hiding the toast cancels the pending call.
fn dismiss_after(
    timers: Rc<dyn Timers>,
    after: Duration,
    shown: Option<Prop<bool>>,
    dismiss: Dismiss,
) {
    let pending: Rc<Cell<Option<TimerId>>> = Rc::new(Cell::new(None));
    let (cleanup_timers, cleanup_pending) = (Rc::clone(&timers), Rc::clone(&pending));
    let _ = on_cleanup(move || {
        if let Some(id) = cleanup_pending.take() {
            cleanup_timers.clear_timeout(id);
        }
    });
    effect(move || {
        if let Some(id) = pending.take() {
            timers.clear_timeout(id);
        }
        if shown.is_none_or(|shown| shown.get()) {
            let handler = Rc::clone(&dismiss);
            let id = timers.set_timeout(after, Box::new(move || (handler.borrow_mut())()));
            pending.set(Some(id));
        }
    });
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use penoos_reactive::Signal;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    use super::*;

    fn build(props: ToastProps) -> Mounted<RecordingRenderer> {
        mount(|r| toast(r, props), RecordingRenderer::new())
    }

    fn last_child(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        let r = m.renderer.borrow();
        *r.children(m.root).last().expect("the toast has children")
    }

    #[test]
    fn danger_and_warning_interrupt_as_alerts_and_the_rest_are_status() {
        let cases = [
            (ToastTone::Danger, "alert"),
            (ToastTone::Warning, "alert"),
            (ToastTone::Info, "status"),
            (ToastTone::Success, "status"),
        ];
        for (tone, role) in cases {
            let m = build(ToastProps::new(tone, "Saved"));
            assert_eq!(m.renderer.borrow().attr(m.root, "role"), Some(role));
        }
    }

    #[test]
    fn tone_selects_its_class() {
        let m = build(ToastProps::new(ToastTone::Success, "Saved"));
        let r = m.renderer.borrow();
        let class = r.attr(m.root, "class").unwrap_or_default();
        assert!(class.contains("penoos-toast--success"));
        assert!(!class.contains("penoos-toast--danger"));
    }

    #[test]
    fn title_comes_before_the_message_only_when_set() {
        let plain = build(ToastProps::new(ToastTone::Info, "Saved"));
        assert_eq!(plain.renderer.borrow().children(plain.root).len(), 1);

        let titled = build(ToastProps::new(ToastTone::Info, "Saved").title("Done"));
        let r = titled.renderer.borrow();
        let children = r.children(titled.root);
        assert_eq!(r.attr(children[0], "class"), Some("penoos-toast__title"));
        assert_eq!(r.text(children[0]), None);
        assert_eq!(r.attr(children[1], "class"), Some("penoos-toast__message"));
    }

    #[test]
    fn dismiss_button_appears_only_with_a_handler_and_runs_it() {
        let plain = build(ToastProps::new(ToastTone::Info, "Saved"));
        assert_eq!(plain.renderer.borrow().children(plain.root).len(), 1);

        let presses = Rc::new(Cell::new(0));
        let counter = Rc::clone(&presses);
        let m = build(
            ToastProps::new(ToastTone::Info, "Saved").on_dismiss(move || {
                counter.set(counter.get() + 1);
            }),
        );
        let button = last_child(&m);
        assert_eq!(
            m.renderer.borrow().attr(button, "aria-label"),
            Some("Dismiss")
        );
        assert_eq!(m.renderer.borrow().attr(button, "type"), Some("button"));
        RecordingRenderer::fire(&m.renderer, button, "click");
        assert_eq!(presses.get(), 1);
    }

    #[test]
    fn visibility_signal_hides_and_shows_the_toast() {
        let visible = Signal::new(true);
        let m = build(ToastProps::new(ToastTone::Info, "Saved").visible(visible));
        assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), None);

        visible.set(false);
        assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), Some(""));

        visible.set(true);
        assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), None);
    }

    #[test]
    fn auto_dismiss_runs_the_handler_after_the_delay() {
        use penoos_platform::fake::FakeTimers;
        use std::time::Duration;

        let shown = Signal::new(true);
        let timers = Rc::new(FakeTimers::new());
        let dismissed = Rc::new(Cell::new(0));
        let seen = Rc::clone(&dismissed);
        let m = mount(
            |r| {
                let props = ToastProps::new(ToastTone::Info, "Saved")
                    .visible(shown)
                    .on_dismiss(move || {
                        seen.set(seen.get() + 1);
                        shown.set(false);
                    })
                    .auto_dismiss(timers.clone(), Duration::from_secs(5));
                toast(r, props)
            },
            RecordingRenderer::new(),
        );
        timers.advance(Duration::from_millis(4_999));
        assert_eq!(dismissed.get(), 0);
        timers.advance(Duration::from_millis(1));
        assert_eq!(dismissed.get(), 1);
        assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), Some(""));
    }

    #[test]
    fn hiding_cancels_the_pending_dismissal_and_showing_restarts_it() {
        use penoos_platform::fake::FakeTimers;
        use std::time::Duration;

        let shown = Signal::new(true);
        let timers = Rc::new(FakeTimers::new());
        let dismissed = Rc::new(Cell::new(0));
        let seen = Rc::clone(&dismissed);
        let _m = mount(
            |r| {
                let props = ToastProps::new(ToastTone::Info, "Saved")
                    .visible(shown)
                    .on_dismiss(move || seen.set(seen.get() + 1))
                    .auto_dismiss(timers.clone(), Duration::from_secs(5));
                toast(r, props)
            },
            RecordingRenderer::new(),
        );
        timers.advance(Duration::from_secs(3));
        shown.set(false);
        timers.advance(Duration::from_secs(10));
        assert_eq!(dismissed.get(), 0);
        shown.set(true);
        timers.advance(Duration::from_millis(4_999));
        assert_eq!(dismissed.get(), 0);
        timers.advance(Duration::from_millis(1));
        assert_eq!(dismissed.get(), 1);
    }
}
