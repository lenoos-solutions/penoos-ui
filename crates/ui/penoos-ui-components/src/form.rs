//! Form: a semantic `<form>` that groups fields and buttons.
//!
//! | Argument | Notes |
//! |----------|-------|
//! | `body` | A slot with the fields and actions. Rendered inside the form when given. |
//!
//! [`form`] does not handle submission: a `submit` button inside it submits it, and the caller
//! decides what happens next. [`form_with`] adds the rest of the form behavior, through
//! [`FormProps`]:
//!
//! | Prop | Notes |
//! |------|-------|
//! | `on_submit` | Runs on submit, only when `validate` passes. The browser's submit is prevented, so the page does not reload. |
//! | `validate` | `fn() -> bool`. It runs before `on_submit`, and a `false` result stops the submit. |
//! | `error_summary` | A `Signal<Vec<String>>`. Each message is listed in a `role="alert"` list, which is hidden while empty. |
//! | `pending` | A `Signal<bool>`. While true the fields sit in a disabled `fieldset`, and submits are ignored. |
//!
//! A form built with [`form_with`] wraps its body in a `fieldset`, so `pending` can disable it.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    ListenerOptions, Renderer, Shared, Slot, add_listener_with, append_child, for_each,
};

use crate::util::{bind_attr, el, html_bool, text_in};

/// The props of [`form_with`].
pub struct FormProps<R: Renderer> {
    body: Slot<R>,
    on_submit: Option<Box<dyn FnMut()>>,
    validate: Option<Box<dyn Fn() -> bool>>,
    error_summary: Option<Signal<Vec<String>>>,
    pending: Option<Signal<bool>>,
}

impl<R: Renderer> FormProps<R> {
    /// Props for a form whose fields and actions are `body`.
    pub fn new(body: Slot<R>) -> Self {
        Self {
            body,
            on_submit: None,
            validate: None,
            error_summary: None,
            pending: None,
        }
    }

    /// Sets the handler that runs on submit, when validation passes.
    #[must_use]
    pub fn on_submit(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_submit = Some(Box::new(handler));
        self
    }

    /// Sets the check that runs before `on_submit`. The submit stops when it returns `false`.
    #[must_use]
    pub fn validate(mut self, rule: impl Fn() -> bool + 'static) -> Self {
        self.validate = Some(Box::new(rule));
        self
    }

    /// Lists the messages of the form's invalid fields. The list is hidden while it is empty.
    #[must_use]
    pub fn error_summary(mut self, messages: Signal<Vec<String>>) -> Self {
        self.error_summary = Some(messages);
        self
    }

    /// Disables the fields and ignores submits while `pending` is true.
    #[must_use]
    pub fn pending(mut self, pending: Signal<bool>) -> Self {
        self.pending = Some(pending);
        self
    }
}

/// Builds a semantic form.
pub fn form<R: Renderer>(r: &Shared<R>, body: &Slot<R>) -> R::Node {
    let n = el(r, "form", &[("class", "penoos-form")]);
    if let Some(b) = body.render(r) {
        append_child(r, &n, &b);
    }
    n
}

/// Builds a form with validation, an error summary, and a pending state.
pub fn form_with<R: Renderer>(r: &Shared<R>, props: FormProps<R>) -> R::Node {
    let FormProps {
        body,
        on_submit,
        validate,
        error_summary,
        pending,
    } = props;
    let root = el(r, "form", &[("class", "penoos-form")]);

    if let Some(messages) = error_summary {
        let list = el(
            r,
            "ul",
            &[("role", "alert"), ("class", "penoos-form__errors")],
        );
        bind_attr(r, &list, "hidden", move || {
            html_bool(messages.with(Vec::is_empty))
        });
        for_each(
            r,
            &list,
            move || {
                messages
                    .get()
                    .into_iter()
                    .enumerate()
                    .collect::<Vec<(usize, String)>>()
            },
            |entry: &(usize, String)| entry.0,
            |r, entry: &(usize, String)| {
                let item = el(r, "li", &[]);
                text_in(r, &item, &entry.1);
                item
            },
        );
        append_child(r, &root, &list);
    }

    let fields = el(r, "fieldset", &[("class", "penoos-form__fields")]);
    if let Some(pending) = pending {
        bind_attr(r, &fields, "disabled", move || html_bool(pending.get()));
    }
    if let Some(node) = body.render(r) {
        append_child(r, &fields, &node);
    }
    append_child(r, &root, &fields);

    if let Some(handler) = on_submit {
        let handler = Rc::new(RefCell::new(handler));
        add_listener_with(
            r,
            &root,
            "submit",
            Box::new(move || {
                if pending.is_some_and(|p| p.get()) {
                    return;
                }
                if validate.as_ref().is_some_and(|rule| !rule()) {
                    return;
                }
                (handler.borrow_mut())();
            }),
            ListenerOptions {
                prevent_default: true,
                ..ListenerOptions::default()
            },
        );
    }
    root
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_ssr::render_to_string;
    use penoos_ui_view::testing::RecordingRenderer;
    use penoos_ui_view::{Slot, create_text, mount};
    use std::cell::Cell;
    use std::rc::Rc;

    use super::{FormProps, form, form_with};

    #[test]
    fn the_form_wraps_its_body() {
        let page = render_to_string(|r| {
            let body = Slot::new(|r| create_text(r, "Name"));
            form(r, &body)
        });
        assert_eq!(page.html, "<form class=\"penoos-form\">Name</form>");
    }

    #[test]
    fn a_form_without_a_body_is_empty() {
        let page = render_to_string(|r| form(r, &Slot::empty()));
        assert_eq!(page.html, "<form class=\"penoos-form\"></form>");
    }

    #[test]
    fn submit_runs_the_handler_only_when_validation_passes() {
        let valid = Rc::new(Cell::new(false));
        let submitted = Rc::new(Cell::new(0));
        let (rule, count) = (Rc::clone(&valid), Rc::clone(&submitted));
        let m = mount(
            move |r| {
                let props = FormProps::new(Slot::empty())
                    .validate(move || rule.get())
                    .on_submit(move || count.set(count.get() + 1));
                form_with(r, props)
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(&m.renderer, m.root, "submit");
        assert_eq!(submitted.get(), 0, "a failed check stops the submit");
        valid.set(true);
        RecordingRenderer::fire(&m.renderer, m.root, "submit");
        assert_eq!(submitted.get(), 1);
    }

    #[test]
    fn a_handled_submit_prevents_the_browser_default() {
        let m = mount(
            |r| form_with(r, FormProps::new(Slot::empty()).on_submit(|| {})),
            RecordingRenderer::new(),
        );
        let options = m.renderer.borrow().listener_options(m.root, "submit");
        assert_eq!(options.map(|o| o.prevent_default), Some(true));
    }

    #[test]
    fn pending_disables_the_fields_and_ignores_submits() {
        let pending = Signal::new(true);
        let submitted = Rc::new(Cell::new(0));
        let count = Rc::clone(&submitted);
        let m = mount(
            move |r| {
                let props = FormProps::new(Slot::empty())
                    .pending(pending)
                    .on_submit(move || count.set(count.get() + 1));
                form_with(r, props)
            },
            RecordingRenderer::new(),
        );
        let fields = m.renderer.borrow().children(m.root)[0];
        assert_eq!(m.renderer.borrow().tag(fields), Some("fieldset"));
        assert_eq!(m.renderer.borrow().attr(fields, "disabled"), Some(""));
        RecordingRenderer::fire(&m.renderer, m.root, "submit");
        assert_eq!(submitted.get(), 0);
        pending.set(false);
        assert_eq!(m.renderer.borrow().attr(fields, "disabled"), None);
        RecordingRenderer::fire(&m.renderer, m.root, "submit");
        assert_eq!(submitted.get(), 1);
    }

    #[test]
    fn the_error_summary_lists_every_message_and_is_hidden_while_empty() {
        let messages = Signal::new(Vec::<String>::new());
        let m = mount(
            move |r| form_with(r, FormProps::new(Slot::empty()).error_summary(messages)),
            RecordingRenderer::new(),
        );
        let list = m.renderer.borrow().children(m.root)[0];
        assert_eq!(m.renderer.borrow().attr(list, "role"), Some("alert"));
        assert_eq!(m.renderer.borrow().attr(list, "hidden"), Some(""));
        messages.set(vec![
            "Name is required.".to_owned(),
            "Age must be a number.".to_owned(),
        ]);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(list, "hidden"), None);
        let items = r.children(list);
        assert_eq!(items.len(), 3, "two messages and the list's own marker");
        assert_eq!(r.text(r.children(items[0])[0]), Some("Name is required."));
    }
}
