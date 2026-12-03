//! Alert: a titled message with a tone. Warnings and errors interrupt; information waits.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `variant` | `Info` | `Info`, `Success`, `Warning`, `Danger`. |
//! | `title` | required | A short heading. The tone is also in the text, never only in colour. |
//! | `message` | required | The body text. |
//!
//! Accessibility: `role="alert"` for `Warning` and `Danger` (read at once), `role="status"` for
//! `Info` and `Success` (read when the user is idle).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use penoos_ui_platform::Timers;
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Prop, Renderer, Shared, add_listener, append_child};

use crate::util::{Dismiss, classes, dismiss_after, el, text_in};

/// The kind of an alert.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    /// Information. Read when the user is idle.
    #[default]
    Info,
    /// A success. Read when the user is idle.
    Success,
    /// A warning. Read at once.
    Warning,
    /// An error. Read at once.
    Danger,
}

impl AlertVariant {
    /// The ARIA role: `alert` interrupts the user, `status` waits.
    pub fn role(self) -> &'static str {
        match self {
            Self::Info | Self::Success => "status",
            Self::Warning | Self::Danger => "alert",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Info => "penoos-alert--info",
            Self::Success => "penoos-alert--success",
            Self::Warning => "penoos-alert--warning",
            Self::Danger => "penoos-alert--danger",
        }
    }
}

/// Builds an alert with a short `title` and a `message`.
pub fn alert<R: Renderer>(
    r: &Shared<R>,
    variant: AlertVariant,
    title: &str,
    message: &str,
) -> R::Node {
    let node = el(
        r,
        "div",
        &[
            ("role", variant.role()),
            ("class", &classes(["penoos-alert", variant.class()])),
        ],
    );
    let heading = el(r, "strong", &[("class", "penoos-alert__title")]);
    text_in(r, &heading, title);
    append_child(r, &node, &heading);
    let body = el(r, "p", &[("class", "penoos-alert__message")]);
    text_in(r, &body, message);
    append_child(r, &node, &body);
    node
}

/// Builds a dismissible alert that also runs `on_dismiss` after `after`, through the `timers`
/// port. A click on "Dismiss" cancels the timer.
pub fn alert_auto_dismiss<R: Renderer>(
    r: &Shared<R>,
    timers: Rc<dyn Timers>,
    after: Duration,
    variant: AlertVariant,
    title: &str,
    message: &str,
    on_dismiss: impl FnMut() + 'static,
) -> R::Node {
    let handler: Dismiss = Rc::new(RefCell::new(Box::new(on_dismiss)));
    let timed = Rc::clone(&handler);
    let live = Signal::new(true);
    let node = alert_dismissible(r, variant, title, message, move || {
        live.set(false);
        (handler.borrow_mut())();
    });
    dismiss_after(timers, after, Some(Prop::new(live)), timed);
    node
}

/// Builds an alert with a "Dismiss" button. `on_dismiss` runs on each click.
///
/// The alert does not remove itself. The caller takes it out of the page in `on_dismiss`.
pub fn alert_dismissible<R: Renderer>(
    r: &Shared<R>,
    variant: AlertVariant,
    title: &str,
    message: &str,
    on_dismiss: impl FnMut() + 'static,
) -> R::Node {
    let node = alert(r, variant, title, message);
    let dismiss = el(
        r,
        "button",
        &[("type", "button"), ("class", "penoos-alert__dismiss")],
    );
    text_in(r, &dismiss, "Dismiss");
    add_listener(r, &dismiss, "click", Box::new(on_dismiss));
    append_child(r, &node, &dismiss);
    node
}

#[cfg(test)]
mod tests {
    use penoos_ui_ssr::render_to_string;

    use super::{AlertVariant, alert, alert_auto_dismiss, alert_dismissible};

    #[test]
    fn each_variant_sets_its_tone_and_keeps_title_before_message() {
        for (variant, tone) in [
            (AlertVariant::Info, "penoos-alert--info"),
            (AlertVariant::Success, "penoos-alert--success"),
            (AlertVariant::Warning, "penoos-alert--warning"),
            (AlertVariant::Danger, "penoos-alert--danger"),
        ] {
            let page = render_to_string(|r| alert(r, variant, "Saved", "Changes stored"));
            assert!(page.html.contains(tone), "{variant:?}: {}", page.html);
            assert!(page.html.ends_with(
                "<strong class=\"penoos-alert__title\">Saved</strong>\
                 <p class=\"penoos-alert__message\">Changes stored</p></div>"
            ));
        }
    }

    #[test]
    fn dismiss_button_runs_the_handler_after_the_message() {
        use penoos_ui_view::testing::RecordingRenderer;
        use penoos_ui_view::{Mounted, mount};
        use std::cell::Cell;
        use std::rc::Rc;

        let dismissed = Rc::new(Cell::new(0));
        let hits = Rc::clone(&dismissed);
        let m: Mounted<RecordingRenderer> = mount(
            |r| {
                alert_dismissible(
                    r,
                    AlertVariant::Info,
                    "Saved",
                    "Changes stored",
                    move || hits.set(hits.get() + 1),
                )
            },
            RecordingRenderer::new(),
        );
        let button = m.renderer.borrow().children(m.root)[2];
        assert_eq!(m.renderer.borrow().tag(button), Some("button"));
        assert_eq!(m.renderer.borrow().attr(button, "type"), Some("button"));
        RecordingRenderer::fire(&m.renderer, button, "click");
        assert_eq!(dismissed.get(), 1);
    }

    #[test]
    fn the_timer_runs_the_dismiss_handler_once_the_delay_has_passed() {
        use penoos_ui_platform::fake::FakeTimers;
        use penoos_ui_view::mount;
        use penoos_ui_view::testing::RecordingRenderer;
        use std::cell::Cell;
        use std::rc::Rc;
        use std::time::Duration;

        let timers = Rc::new(FakeTimers::new());
        let hits = Rc::new(Cell::new(0));
        let (clock, count) = (timers.clone(), Rc::clone(&hits));
        let _m = mount(
            move |r| {
                alert_auto_dismiss(
                    r,
                    clock,
                    Duration::from_secs(5),
                    AlertVariant::Info,
                    "Saved",
                    "Changes stored",
                    move || count.set(count.get() + 1),
                )
            },
            RecordingRenderer::new(),
        );
        timers.advance(Duration::from_millis(4_999));
        assert_eq!(hits.get(), 0);
        timers.advance(Duration::from_millis(1));
        assert_eq!(hits.get(), 1);
    }

    #[test]
    fn a_click_on_dismiss_cancels_the_timer() {
        use penoos_ui_platform::fake::FakeTimers;
        use penoos_ui_view::mount;
        use penoos_ui_view::testing::RecordingRenderer;
        use std::cell::Cell;
        use std::rc::Rc;
        use std::time::Duration;

        let timers = Rc::new(FakeTimers::new());
        let hits = Rc::new(Cell::new(0));
        let (clock, count) = (timers.clone(), Rc::clone(&hits));
        let m = mount(
            move |r| {
                alert_auto_dismiss(
                    r,
                    clock,
                    Duration::from_secs(5),
                    AlertVariant::Info,
                    "Saved",
                    "Changes stored",
                    move || count.set(count.get() + 1),
                )
            },
            RecordingRenderer::new(),
        );
        let button = m.renderer.borrow().children(m.root)[2];
        RecordingRenderer::fire(&m.renderer, button, "click");
        timers.advance(Duration::from_secs(10));
        assert_eq!(hits.get(), 1, "only the click ran the handler");
    }
}
