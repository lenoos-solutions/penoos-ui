//! Dialog: a modal with an accessible title, a body slot, and Escape to close.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Ties the dialog to its title with `aria-labelledby`. |
//! | `title` | required | The visible heading and the accessible name. |
//! | `open` | required | Reactive `Signal<bool>`. When closed, the dialog gets `aria-hidden="true"` and is hidden. |
//! | `on_close` | none | Runs when Escape is pressed while open. The handler should set `open` to false. |
//!
//! Accessibility: `role="dialog"` with `aria-modal="true"`, named by its title. Escape closes it.
//! Not yet: focus moves and stays inside the dialog (a focus trap), and focus returns to the
//! trigger on close. Both need the platform focus API.

use penoos_reactive::{effect, Signal};
use penoos_view::{add_key_listener, focus, KeyEvent, Renderer, Shared, Slot};

use crate::util::{bind, bind_attr, el, text_in};

/// The props of [`dialog`].
pub struct DialogProps {
    id: String,
    title: String,
    open: Signal<bool>,
    on_close: Option<Box<dyn FnMut()>>,
}

impl DialogProps {
    /// Props for a dialog with `id`, a `title`, and a reactive `open` state.
    pub fn new(id: &str, title: &str, open: Signal<bool>) -> Self {
        Self {
            id: id.to_owned(),
            title: title.to_owned(),
            open,
            on_close: None,
        }
    }

    /// Sets the handler that runs when Escape closes the dialog.
    #[must_use]
    pub fn on_close(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_close = Some(Box::new(handler));
        self
    }
}

/// Builds a dialog.
pub fn dialog<R: Renderer>(r: &Shared<R>, props: DialogProps, body: &Slot<R>) -> R::Node {
    let DialogProps {
        id,
        title,
        open,
        on_close,
    } = props;
    let title_id = format!("{id}-title");
    let root = el(
        r,
        "div",
        &[
            ("role", "dialog"),
            ("aria-modal", "true"),
            ("class", "penoos-dialog"),
            ("aria-labelledby", &title_id),
            ("tabindex", "-1"),
        ],
    );
    let heading = el(r, "h2", &[("id", &title_id)]);
    text_in(r, &heading, &title);
    penoos_view::append_child(r, &root, &heading);
    if let Some(body) = body.render(r) {
        penoos_view::append_child(r, &root, &body);
    }

    bind_attr(r, &root, "aria-hidden", move || {
        Some(if open.get() { "false" } else { "true" }.to_owned())
    });
    bind(r, &root, move |r, node| {
        penoos_view::set_class(r, node, "is-open", open.get());
    });
    focus_when_opened(r, &root, open);
    if let Some(close) = on_close {
        close_on_escape(r, &root, open, close);
    }
    root
}

/// Moves focus to `node` each time `open` becomes true, so the opened content is reached first.
/// Dialogs and sheets share it.
pub(crate) fn focus_when_opened<R: Renderer>(r: &Shared<R>, node: &R::Node, open: Signal<bool>) {
    let (r, node) = (Shared::clone(r), node.clone());
    effect(move || {
        if open.get() {
            focus(&r, &node);
        }
    });
}

/// Runs `close` when Escape is pressed while `open` is true, and stops the browser's default
/// Escape action. Dialogs and sheets share it.
pub(crate) fn close_on_escape<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    open: Signal<bool>,
    mut close: Box<dyn FnMut()>,
) {
    add_key_listener(r, node, move |event: &KeyEvent| {
        if event.key == "Escape" && open.get() {
            event.prevent_default();
            close();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{create_text, mount};
    use std::cell::Cell;
    use std::rc::Rc;

    fn body() -> Slot<RecordingRenderer> {
        Slot::new(|r| create_text(r, "body"))
    }

    #[test]
    fn is_a_modal_dialog_named_by_its_title() {
        let open = Signal::new(true);
        let m = mount(
            |r| dialog(r, DialogProps::new("dlg", "Delete file", open), &body()),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("dialog"));
        assert_eq!(r.attr(m.root, "aria-modal"), Some("true"));
        assert_eq!(r.attr(m.root, "aria-labelledby"), Some("dlg-title"));
        let heading: RecordedNode = r.children(m.root)[0];
        assert_eq!(r.attr(heading, "id"), Some("dlg-title"));
        assert_eq!(r.text(r.children(heading)[0]), Some("Delete file"));
    }

    #[test]
    fn open_state_drives_visibility_and_the_is_open_class() {
        let open = Signal::new(false);
        let m = mount(
            |r| dialog(r, DialogProps::new("dlg", "Title", open), &body()),
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-hidden"),
            Some("true")
        );
        assert!(!m.renderer.borrow().has_class(m.root, "is-open"));
        open.set(true);
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-hidden"),
            Some("false")
        );
        assert!(m.renderer.borrow().has_class(m.root, "is-open"));
    }

    #[test]
    fn escape_while_open_calls_on_close() {
        let open = Signal::new(true);
        let closes = Rc::new(Cell::new(0));
        let seen = Rc::clone(&closes);
        let m = mount(
            |r| {
                let props = DialogProps::new("dlg", "Title", open)
                    .on_close(move || seen.set(seen.get() + 1));
                dialog(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        assert_eq!(closes.get(), 0);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Escape");
        assert_eq!(closes.get(), 1);
    }

    #[test]
    fn escape_while_closed_does_nothing() {
        let open = Signal::new(false);
        let closes = Rc::new(Cell::new(0));
        let seen = Rc::clone(&closes);
        let m = mount(
            |r| {
                let props = DialogProps::new("dlg", "Title", open)
                    .on_close(move || seen.set(seen.get() + 1));
                dialog(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire_key(&m.renderer, m.root, "Escape");
        assert_eq!(closes.get(), 0);
    }

    #[test]
    fn opening_moves_focus_to_the_dialog() {
        let open = Signal::new(false);
        let m = mount(
            |r| dialog(r, DialogProps::new("dlg", "Title", open), &body()),
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().focused(), None);
        open.set(true);
        assert_eq!(m.renderer.borrow().focused(), Some(m.root));
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), Some("-1"));
    }

    #[test]
    fn escape_prevents_the_default_action_only_when_it_closes() {
        let open = Signal::new(true);
        let m = mount(
            |r| {
                let props = DialogProps::new("dlg", "Title", open).on_close(|| {});
                dialog(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        let escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &escape);
        assert!(escape.is_default_prevented());

        let enter = KeyEvent::new("Enter");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &enter);
        assert!(!enter.is_default_prevented());

        open.set(false);
        let closed_escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &closed_escape);
        assert!(!closed_escape.is_default_prevented());
    }
}
