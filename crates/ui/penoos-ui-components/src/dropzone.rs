//! Dropzone: a labelled area that opens a file picker on activation and takes dropped files.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The visible text and the accessible name. |
//! | `accept` | any type | Accepted types, such as `image/*,.pdf`. Written to `data-accept` for the platform layer. |
//! | `disabled` | `false` | Reactive. Sets `aria-disabled`, leaves the tab order, and ignores activation. |
//! | `drag_over` | `false` | Reactive. Toggles `is-drag-over` while a file hovers over the area. |
//! | `on_activate` | none | Runs on click, Enter, or Space. The handler opens the file picker. |
//!
//! Accessibility: a `role="button"` that is focusable unless disabled. Enter and Space activate it
//! like a native button. Platform step: the browser's file drop and file picker are handled by
//! the platform layer, which reads `data-accept` and sets `drag_over`.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_reactive::{untrack, Signal};
use penoos_view::{add_key_listener, add_listener, set_class, KeyEvent, Prop, Renderer, Shared};

use crate::util::{aria_bool, bind, bind_attr, el, text_in};

/// The props of [`dropzone`].
pub struct DropzoneProps {
    label: String,
    accept: Option<String>,
    disabled: Option<Prop<bool>>,
    drag_over: Option<Prop<bool>>,
    on_activate: Option<Box<dyn FnMut()>>,
}

impl DropzoneProps {
    /// Props for a dropzone with a visible `label`.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            accept: None,
            disabled: None,
            drag_over: None,
            on_activate: None,
        }
    }

    /// Sets the accepted file types, such as `image/*,.pdf`.
    #[must_use]
    pub fn accept(mut self, types: &str) -> Self {
        self.accept = Some(types.to_owned());
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Binds the drag-over state to the parent's signal.
    #[must_use]
    pub fn drag_over(mut self, drag_over: Signal<bool>) -> Self {
        self.drag_over = Some(Prop::new(drag_over));
        self
    }

    /// Sets the activation handler, which opens the file picker.
    #[must_use]
    pub fn on_activate(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_activate = Some(Box::new(handler));
        self
    }
}

/// Builds a dropzone.
pub fn dropzone<R: Renderer>(r: &Shared<R>, props: DropzoneProps) -> R::Node {
    let DropzoneProps {
        label,
        accept,
        disabled,
        drag_over,
        on_activate,
    } = props;
    let node = el(
        r,
        "div",
        &[
            ("role", "button"),
            ("class", "penoos-dropzone"),
            ("aria-label", &label),
        ],
    );
    if let Some(types) = &accept {
        penoos_view::set_attribute(r, &node, "data-accept", types);
    }
    let text = el(r, "span", &[("class", "penoos-dropzone__label")]);
    text_in(r, &text, &label);
    penoos_view::append_child(r, &node, &text);

    let is_disabled = move || disabled.is_some_and(|d| d.get());
    bind_attr(r, &node, "aria-disabled", move || aria_bool(is_disabled()));
    bind_attr(r, &node, "tabindex", move || {
        (!is_disabled()).then(|| "0".to_owned())
    });
    bind(r, &node, move |r, node| {
        set_class(r, node, "is-drag-over", drag_over.is_some_and(|d| d.get()));
    });

    let handler = Rc::new(RefCell::new(on_activate.unwrap_or_else(|| Box::new(|| {}))));
    let by_click = Rc::clone(&handler);
    add_listener(
        r,
        &node,
        "click",
        Box::new(move || {
            if !untrack(is_disabled) {
                run(&by_click);
            }
        }),
    );
    add_key_listener(r, &node, move |event: &KeyEvent| {
        if matches!(event.key.as_str(), "Enter" | " ") && !untrack(is_disabled) {
            event.prevent_default();
            run(&handler);
        }
    });
    node
}

fn run(handler: &RefCell<Box<dyn FnMut()>>) {
    let mut call = handler.borrow_mut();
    call();
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::mount;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use std::cell::Cell;

    fn counter() -> (Rc<Cell<u32>>, impl FnMut() + 'static) {
        let count = Rc::new(Cell::new(0));
        let seen = Rc::clone(&count);
        (count, move || seen.set(seen.get() + 1))
    }

    fn fire_click(m: &penoos_view::Mounted<RecordingRenderer>, node: RecordedNode) {
        RecordingRenderer::fire(&m.renderer, node, "click");
    }

    #[test]
    fn is_a_labelled_button_that_carries_accepted_types() {
        let m = mount(
            |r| dropzone(r, DropzoneProps::new("Drop files").accept("image/*,.pdf")),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("button"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Drop files"));
        assert_eq!(r.attr(m.root, "data-accept"), Some("image/*,.pdf"));
        assert_eq!(r.attr(m.root, "tabindex"), Some("0"));
    }

    #[test]
    fn click_and_enter_or_space_activate_but_other_keys_do_not() {
        let (count, handler) = counter();
        let m = mount(
            |r| dropzone(r, DropzoneProps::new("Upload").on_activate(handler)),
            RecordingRenderer::new(),
        );
        fire_click(&m, m.root);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        RecordingRenderer::fire_key(&m.renderer, m.root, " ");
        RecordingRenderer::fire_key(&m.renderer, m.root, "a");
        assert_eq!(count.get(), 3);
    }

    #[test]
    fn disabled_state_leaves_the_tab_order_and_ignores_activation() {
        let (count, handler) = counter();
        let disabled = Signal::new(true);
        let m = mount(
            |r| {
                dropzone(
                    r,
                    DropzoneProps::new("Upload")
                        .disabled(disabled)
                        .on_activate(handler),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), None);
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-disabled"),
            Some("true")
        );
        fire_click(&m, m.root);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        assert_eq!(count.get(), 0);

        disabled.set(false);
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), Some("0"));
        assert_eq!(m.renderer.borrow().attr(m.root, "aria-disabled"), None);
        fire_click(&m, m.root);
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn drag_over_state_toggles_its_class() {
        let drag_over = Signal::new(false);
        let m = mount(
            |r| dropzone(r, DropzoneProps::new("Upload").drag_over(drag_over)),
            RecordingRenderer::new(),
        );
        assert!(!m.renderer.borrow().has_class(m.root, "is-drag-over"));
        drag_over.set(true);
        assert!(m.renderer.borrow().has_class(m.root, "is-drag-over"));
    }

    #[test]
    fn enter_and_space_prevent_the_default_action_only_when_enabled() {
        let disabled = Signal::new(false);
        let m = mount(
            |r| dropzone(r, DropzoneProps::new("Upload").disabled(disabled)),
            RecordingRenderer::new(),
        );
        let space = KeyEvent::new(" ");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &space);
        assert!(space.is_default_prevented());

        let other = KeyEvent::new("a");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &other);
        assert!(!other.is_default_prevented());

        disabled.set(true);
        let enter = KeyEvent::new("Enter");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &enter);
        assert!(!enter.is_default_prevented());
    }
}
