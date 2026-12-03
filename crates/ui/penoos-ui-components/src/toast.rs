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
//!
//! | Builder | Notes |
//! |---------|-------|
//! | `action(label, handler)` | A button, such as "Undo", before the dismiss button. |
//! | `swipe_to_dismiss(pointer)` | A drag of 80 px or more across the toast, through the pointer port, runs `on_dismiss`. Shorter drags spring back. It needs an `on_dismiss` handler. |
//!
//! [`toast_region`] stacks toasts in a `role="region"` landmark. Its shortcut (F6 by default),
//! through the keyboard port, moves focus into the region, so keyboard users can reach the
//! notifications from anywhere on the page.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use penoos_ui_platform::{Drag, KeyPress, Keyboard, Pointer, PointerPress, Timers};
use penoos_ui_reactive::{Signal, on_cleanup};
use penoos_ui_view::{Prop, Renderer, Shared, Slot, add_listener, append_child, focus, set_style};

use crate::util::{Dismiss, bind_attr, classes, dismiss_after, el, html_bool, text_in};

/// How far, in pixels, a drag must go across a toast to dismiss it.
const SWIPE_DISMISS_PX: f64 = 80.0;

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

/// The props of [`toast`]. `N` is the backend's node handle, which the pointer port needs.
pub struct ToastProps<N = ()> {
    tone: ToastTone,
    message: String,
    title: Option<String>,
    visible: Option<Prop<bool>>,
    on_dismiss: Option<Dismiss>,
    auto_dismiss: Option<(Rc<dyn Timers>, Duration)>,
    action: Option<(String, Dismiss)>,
    swipe: Option<Rc<dyn Pointer<Target = N>>>,
}

impl<N: Clone + 'static> ToastProps<N> {
    /// Props for a toast with a `tone` and a `message`.
    pub fn new(tone: ToastTone, message: &str) -> Self {
        Self {
            tone,
            message: message.to_owned(),
            title: None,
            visible: None,
            on_dismiss: None,
            auto_dismiss: None,
            action: None,
            swipe: None,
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

    /// Adds an action button, such as "Undo", that runs `handler` when pressed. It sits before the
    /// dismiss button.
    #[must_use]
    pub fn action(mut self, label: &str, handler: impl FnMut() + 'static) -> Self {
        self.action = Some((label.to_owned(), Rc::new(RefCell::new(Box::new(handler)))));
        self
    }

    /// Lets a drag across the toast dismiss it, through the `pointer` port. A drag of 80 px or
    /// more in either direction runs the `on_dismiss` handler. A shorter drag springs back. Touch
    /// screens use it as a swipe.
    #[must_use]
    pub fn swipe_to_dismiss(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.swipe = Some(pointer);
        self
    }
}

/// Builds a toast.
pub fn toast<R: Renderer>(r: &Shared<R>, props: ToastProps<R::Node>) -> R::Node {
    let ToastProps {
        tone,
        message,
        title,
        visible,
        on_dismiss,
        auto_dismiss,
        action,
        swipe,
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
    if let Some((label, handler)) = action {
        let button = el(
            r,
            "button",
            &[("type", "button"), ("class", "penoos-toast__action")],
        );
        text_in(r, &button, &label);
        add_listener(
            r,
            &button,
            "click",
            Box::new(move || (handler.borrow_mut())()),
        );
        append_child(r, &node, &button);
    }
    if let Some(pointer) = swipe {
        swipe_to_dismiss(r, &node, pointer, on_dismiss.clone());
    }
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

/// Follows a drag that starts on `node`: the toast moves with the pointer, and a release at least
/// [`SWIPE_DISMISS_PX`] away runs `dismiss`. The listeners are removed when the scope ends.
fn swipe_to_dismiss<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    pointer: Rc<dyn Pointer<Target = R::Node>>,
    dismiss: Option<Dismiss>,
) {
    // The pointer's x position when the press on this toast started. `None` outside a drag.
    let origin: Rc<Cell<Option<f64>>> = Rc::default();
    let (press_origin, press_pointer, press_node) =
        (Rc::clone(&origin), Rc::clone(&pointer), node.clone());
    let press = pointer.listen(Box::new(move |press: &PointerPress<R::Node>| {
        if press_pointer.contains(&press_node, &press.target) {
            press_origin.set(Some(press.x));
        }
    }));
    let (drag_origin, drag_r, drag_node) = (Rc::clone(&origin), Shared::clone(r), node.clone());
    let drag = pointer.listen_drag(Box::new(move |event: &Drag| {
        let Some(start) = drag_origin.get() else {
            return;
        };
        match *event {
            Drag::Move { x, .. } => {
                let transform = format!("translateX({}px)", x - start);
                set_style(&drag_r, &drag_node, "transform", &transform);
            }
            Drag::End { x, .. } => {
                drag_origin.set(None);
                set_style(&drag_r, &drag_node, "transform", "");
                if (x - start).abs() >= SWIPE_DISMISS_PX
                    && let Some(dismiss) = &dismiss
                {
                    (dismiss.borrow_mut())();
                }
            }
        }
    }));
    let _ = on_cleanup(move || {
        pointer.unlisten(press);
        pointer.unlisten(drag);
    });
}

/// The props of [`toast_region`].
pub struct ToastRegionProps {
    label: String,
    key: String,
    keyboard: Option<Rc<dyn Keyboard>>,
}

impl ToastRegionProps {
    /// Props for a region named `label`, whose shortcut is F6.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            key: "F6".to_owned(),
            keyboard: None,
        }
    }

    /// Changes the key that moves focus into the region. Use the W3C key name, such as `"F8"`.
    #[must_use]
    pub fn shortcut_key(mut self, key: &str) -> Self {
        self.key = key.to_owned();
        self
    }

    /// Moves focus into the region when the shortcut key is pressed, through the `keyboard` port.
    /// The key must be pressed without Control, Alt, or Meta.
    #[must_use]
    pub fn shortcut(mut self, keyboard: Rc<dyn Keyboard>) -> Self {
        self.keyboard = Some(keyboard);
        self
    }
}

/// Builds a region that holds the toasts in `toasts`, named by its label.
pub fn toast_region<R: Renderer>(
    r: &Shared<R>,
    props: ToastRegionProps,
    toasts: &Slot<R>,
) -> R::Node {
    let ToastRegionProps {
        label,
        key,
        keyboard,
    } = props;
    let region = el(
        r,
        "div",
        &[
            ("role", "region"),
            ("aria-label", &label),
            ("class", "penoos-toast-region"),
            ("tabindex", "-1"),
        ],
    );
    if let Some(content) = toasts.render(r) {
        append_child(r, &region, &content);
    }
    if let Some(keyboard) = keyboard {
        let (handle, target) = (Shared::clone(r), region.clone());
        let id = keyboard.listen(Box::new(move |press: &KeyPress| {
            if press.key == key && !(press.ctrl || press.alt || press.meta) {
                focus(&handle, &target);
            }
        }));
        let _ = on_cleanup(move || keyboard.unlisten(id));
    }
    region
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use penoos_ui_reactive::Signal;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    use super::*;

    fn build(props: ToastProps<RecordedNode>) -> Mounted<RecordingRenderer> {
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
        use penoos_ui_platform::fake::FakeTimers;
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
        use penoos_ui_platform::fake::FakeTimers;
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

    #[test]
    fn action_button_runs_its_handler_before_the_dismiss_button() {
        let undone = Rc::new(Cell::new(0));
        let seen = Rc::clone(&undone);
        let m = build(
            ToastProps::new(ToastTone::Info, "Deleted")
                .action("Undo", move || seen.set(seen.get() + 1))
                .on_dismiss(|| {}),
        );
        let children = m.renderer.borrow().children(m.root).to_vec();
        let action = children[children.len() - 2];
        assert_eq!(
            m.renderer
                .borrow()
                .text(m.renderer.borrow().children(action)[0]),
            Some("Undo")
        );
        RecordingRenderer::fire(&m.renderer, action, "click");
        assert_eq!(undone.get(), 1);
    }

    /// A toast with a swipe pointer, and the number of times it was dismissed.
    fn swipeable() -> (
        Mounted<RecordingRenderer>,
        Rc<penoos_ui_platform::fake::FakePointer<RecordedNode>>,
        Rc<Cell<u32>>,
    ) {
        use penoos_ui_platform::fake::FakePointer;
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let dismissed = Rc::new(Cell::new(0));
        let (seen, shared) = (Rc::clone(&dismissed), Rc::clone(&pointer));
        let m = mount(
            move |r| {
                let props = ToastProps::new(ToastTone::Info, "Saved")
                    .on_dismiss(move || seen.set(seen.get() + 1))
                    .swipe_to_dismiss(shared.clone());
                toast(r, props)
            },
            RecordingRenderer::new(),
        );
        (m, pointer, dismissed)
    }

    #[test]
    fn a_swipe_of_at_least_80_pixels_dismisses_the_toast() {
        let (m, pointer, dismissed) = swipeable();
        pointer.press(200.0, 0.0, m.root);
        pointer.move_to(150.0, 0.0);
        assert_eq!(
            m.renderer.borrow().style(m.root, "transform"),
            Some("translateX(-50px)")
        );
        pointer.release_at(100.0, 0.0);
        assert_eq!(dismissed.get(), 1);
        assert_eq!(m.renderer.borrow().style(m.root, "transform"), None);
    }

    #[test]
    fn a_short_drag_springs_back_without_dismissing() {
        let (m, pointer, dismissed) = swipeable();
        pointer.press(200.0, 0.0, m.root);
        pointer.release_at(150.0, 0.0);
        assert_eq!(dismissed.get(), 0);
        assert_eq!(m.renderer.borrow().style(m.root, "transform"), None);
    }

    #[test]
    fn a_drag_that_did_not_start_on_the_toast_is_ignored() {
        let (m, pointer, dismissed) = swipeable();
        let elsewhere = m.renderer.borrow_mut().create_element("div");
        pointer.press(200.0, 0.0, elsewhere);
        pointer.release_at(0.0, 0.0);
        assert_eq!(dismissed.get(), 0);
    }

    /// A region with one toast inside, and the keyboard double that drives its shortcut.
    fn region_with_keyboard() -> (
        Mounted<RecordingRenderer>,
        Rc<penoos_ui_platform::fake::FakeKeyboard>,
    ) {
        use penoos_ui_platform::fake::FakeKeyboard;
        let keyboard = Rc::new(FakeKeyboard::new());
        let shared = Rc::clone(&keyboard);
        let m = mount(
            move |r| {
                let toasts = Slot::new(|r| toast(r, ToastProps::new(ToastTone::Info, "Saved")));
                let props = ToastRegionProps::new("Notifications").shortcut(shared.clone());
                toast_region(r, props, &toasts)
            },
            RecordingRenderer::new(),
        );
        (m, keyboard)
    }

    #[test]
    fn region_is_a_named_landmark_that_holds_the_toasts() {
        let (m, _) = region_with_keyboard();
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("region"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Notifications"));
        assert_eq!(r.children(m.root).len(), 1);
    }

    #[test]
    fn f6_moves_focus_into_the_region_and_other_keys_do_not() {
        use penoos_ui_platform::KeyPress;
        let (m, keyboard) = region_with_keyboard();
        keyboard.press(&KeyPress::new("Tab"));
        assert_eq!(m.renderer.borrow().focused(), None);
        keyboard.press(&KeyPress::new("F6"));
        assert_eq!(m.renderer.borrow().focused(), Some(m.root));
    }

    #[test]
    fn the_shortcut_key_can_be_changed_and_modified_presses_are_ignored() {
        use penoos_ui_platform::KeyPress;
        use penoos_ui_platform::fake::FakeKeyboard;
        let keyboard = Rc::new(FakeKeyboard::new());
        let shared = Rc::clone(&keyboard);
        let m = mount(
            move |r| {
                let props = ToastRegionProps::new("Notifications")
                    .shortcut_key("F8")
                    .shortcut(shared.clone());
                toast_region(r, props, &Slot::empty())
            },
            RecordingRenderer::new(),
        );
        keyboard.press(&KeyPress::new("F6"));
        assert_eq!(m.renderer.borrow().focused(), None);
        let mut with_ctrl = KeyPress::new("F8");
        with_ctrl.ctrl = true;
        keyboard.press(&with_ctrl);
        assert_eq!(m.renderer.borrow().focused(), None);
        keyboard.press(&KeyPress::new("F8"));
        assert_eq!(m.renderer.borrow().focused(), Some(m.root));
    }
}
