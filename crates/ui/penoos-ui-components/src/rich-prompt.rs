//! RichPrompt: a multi-line prompt where Enter submits and Shift+Enter starts a new line.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The accessible name (`aria-label`). |
//! | `value` | required | A `Model<String>`, two-way bound. |
//! | `submitting` | none | Reactive. While true the prompt is disabled, sets `aria-busy`, and Enter does nothing. |
//! | `on_submit` | none | Receives the trimmed text. Empty or blank text is not submitted. |
//!
//! The handler leaves the model as it is, so the parent clears or keeps the text. Enter is
//! default-prevented, so it never adds a line break. Shift+Enter is left to the browser, which
//! inserts the line break.

use penoos_reactive::Signal;
use penoos_view::{add_key_listener, bind_model, KeyEvent, Model, Prop, Renderer, Shared};

use crate::util::{aria_bool, bind_attr, el, html_bool};

type SubmitHandler = Box<dyn FnMut(&str)>;

/// The props of [`rich_prompt`].
pub struct RichPromptProps {
    label: String,
    value: Model<String>,
    submitting: Option<Prop<bool>>,
    on_submit: Option<SubmitHandler>,
}

impl RichPromptProps {
    /// Props for a prompt with an accessible `label`, bound to `value`.
    pub fn new(label: &str, value: Model<String>) -> Self {
        Self {
            label: label.to_owned(),
            value,
            submitting: None,
            on_submit: None,
        }
    }

    /// Binds the submitting state to the parent's signal.
    #[must_use]
    pub fn submitting(mut self, submitting: Signal<bool>) -> Self {
        self.submitting = Some(Prop::new(submitting));
        self
    }

    /// Sets the handler that receives the trimmed text on Enter.
    #[must_use]
    pub fn on_submit(mut self, handler: impl FnMut(&str) + 'static) -> Self {
        self.on_submit = Some(Box::new(handler));
        self
    }
}

/// Builds a multi-line prompt.
pub fn rich_prompt<R: Renderer>(r: &Shared<R>, props: RichPromptProps) -> R::Node {
    let RichPromptProps {
        label,
        value,
        submitting,
        mut on_submit,
    } = props;
    let area = el(
        r,
        "textarea",
        &[
            ("class", "penoos-textarea penoos-rich-prompt"),
            ("rows", "2"),
            ("aria-label", &label),
        ],
    );
    let is_busy = move || submitting.is_some_and(|s| s.get());
    bind_model(r, &area, value);
    bind_attr(r, &area, "disabled", move || html_bool(is_busy()));
    bind_attr(r, &area, "aria-busy", move || aria_bool(is_busy()));

    add_key_listener(r, &area, move |event: &KeyEvent| {
        if event.key != "Enter" || event.shift {
            return;
        }
        // Enter belongs to the prompt, so it never adds a line break, even when it submits nothing.
        event.prevent_default();
        if is_busy() {
            return;
        }
        let raw = value.get();
        let text = raw.trim();
        if text.is_empty() {
            return;
        }
        if let Some(handler) = on_submit.as_mut() {
            handler(text);
        }
    });
    area
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};
    use std::cell::RefCell;
    use std::rc::Rc;

    fn submissions(log: &Rc<RefCell<Vec<String>>>) -> impl FnMut(&str) + 'static {
        let log = Rc::clone(log);
        move |text: &str| log.borrow_mut().push(text.to_owned())
    }

    fn press(m: &Mounted<RecordingRenderer>, node: RecordedNode, key: &str) {
        RecordingRenderer::fire_key(&m.renderer, node, key);
    }

    fn press_shift_enter(m: &Mounted<RecordingRenderer>, node: RecordedNode) {
        let mut event = KeyEvent::new("Enter");
        event.shift = true;
        RecordingRenderer::fire_key_event(&m.renderer, node, &event);
    }

    #[test]
    fn enter_prevents_the_line_break_but_shift_enter_and_other_keys_do_not() {
        let text = Signal::new("line".to_owned());
        let m = mount(
            |r| rich_prompt(r, RichPromptProps::new("Message", Model::new(text))),
            RecordingRenderer::new(),
        );
        let enter = KeyEvent::new("Enter");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &enter);
        assert!(enter.is_default_prevented());

        let mut shift_enter = KeyEvent::new("Enter");
        shift_enter.shift = true;
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &shift_enter);
        assert!(!shift_enter.is_default_prevented());

        let letter = KeyEvent::new("a");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &letter);
        assert!(!letter.is_default_prevented());
    }

    #[test]
    fn renders_a_named_textarea_bound_to_the_model() {
        let text = Signal::new("draft".to_owned());
        let m = mount(
            |r| rich_prompt(r, RichPromptProps::new("Message", Model::new(text))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.tag(m.root), Some("textarea"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Message"));
        assert_eq!(r.attr(m.root, "value"), Some("draft"));
    }

    #[test]
    fn enter_submits_the_trimmed_text() {
        let text = Signal::new("  hello  ".to_owned());
        let log = Rc::new(RefCell::new(Vec::new()));
        let m = mount(
            |r| {
                rich_prompt(
                    r,
                    RichPromptProps::new("Message", Model::new(text)).on_submit(submissions(&log)),
                )
            },
            RecordingRenderer::new(),
        );
        press(&m, m.root, "Enter");
        assert_eq!(*log.borrow(), ["hello"]);
    }

    #[test]
    fn enter_on_blank_text_does_not_submit() {
        let text = Signal::new("   ".to_owned());
        let log = Rc::new(RefCell::new(Vec::new()));
        let m = mount(
            |r| {
                rich_prompt(
                    r,
                    RichPromptProps::new("Message", Model::new(text)).on_submit(submissions(&log)),
                )
            },
            RecordingRenderer::new(),
        );
        press(&m, m.root, "Enter");
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn shift_enter_and_other_keys_do_not_submit() {
        let text = Signal::new("line".to_owned());
        let log = Rc::new(RefCell::new(Vec::new()));
        let m = mount(
            |r| {
                rich_prompt(
                    r,
                    RichPromptProps::new("Message", Model::new(text)).on_submit(submissions(&log)),
                )
            },
            RecordingRenderer::new(),
        );
        press_shift_enter(&m, m.root);
        press(&m, m.root, "a");
        press(&m, m.root, "ArrowDown");
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn submitting_disables_the_prompt_and_blocks_enter() {
        let text = Signal::new("send".to_owned());
        let busy = Signal::new(true);
        let log = Rc::new(RefCell::new(Vec::new()));
        let m = mount(
            |r| {
                rich_prompt(
                    r,
                    RichPromptProps::new("Message", Model::new(text))
                        .submitting(busy)
                        .on_submit(submissions(&log)),
                )
            },
            RecordingRenderer::new(),
        );
        {
            let r = m.renderer.borrow();
            assert_eq!(r.attr(m.root, "disabled"), Some(""));
            assert_eq!(r.attr(m.root, "aria-busy"), Some("true"));
        }
        press(&m, m.root, "Enter");
        assert!(log.borrow().is_empty());

        busy.set(false);
        assert_eq!(m.renderer.borrow().attr(m.root, "disabled"), None);
        press(&m, m.root, "Enter");
        assert_eq!(*log.borrow(), ["send"]);
    }

    #[test]
    fn model_changes_update_the_prompt() {
        let text = Signal::new(String::new());
        let m = mount(
            |r| rich_prompt(r, RichPromptProps::new("Message", Model::new(text))),
            RecordingRenderer::new(),
        );
        text.set("next".to_owned());
        assert_eq!(m.renderer.borrow().attr(m.root, "value"), Some("next"));
    }
}
