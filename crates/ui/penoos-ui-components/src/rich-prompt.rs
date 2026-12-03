//! RichPrompt: a multi-line prompt where Enter submits and Shift+Enter starts a new line.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The accessible name (`aria-label`). |
//! | `value` | required | A `Model<String>`, two-way bound. |
//! | `submitting` | none | Reactive. While true the prompt is disabled, sets `aria-busy`, and Enter does nothing. |
//! | `on_submit` | none | Receives the trimmed text. Empty or blank text is not submitted. |
//! | `max_length` | none | Limits the length in characters, sets the native `maxlength`, and shows "n of max characters" under the prompt. |
//!
//! The handler leaves the model as it is, so the parent clears or keeps the text. Enter is
//! default-prevented, so it never adds a line break. Shift+Enter is left to the browser, which
//! inserts the line break. With `max_length` the prompt is wrapped in a `<div>`, which becomes the
//! root; without it the root is the `<textarea>`.

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    KeyEvent, Model, Prop, Renderer, Shared, add_key_listener, append_child, bind_model,
    create_text, set_attribute, set_text,
};

use crate::textarea::CountUnit;
use crate::util::{aria_bool, bind, bind_attr, el, html_bool};

type SubmitHandler = Box<dyn FnMut(&str)>;

/// The props of [`rich_prompt`].
pub struct RichPromptProps {
    label: String,
    value: Model<String>,
    submitting: Option<Prop<bool>>,
    on_submit: Option<SubmitHandler>,
    max_length: Option<usize>,
}

impl RichPromptProps {
    /// Props for a prompt with an accessible `label`, bound to `value`.
    pub fn new(label: &str, value: Model<String>) -> Self {
        Self {
            label: label.to_owned(),
            value,
            submitting: None,
            on_submit: None,
            max_length: None,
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

    /// Limits the prompt to `max` characters and shows a live count.
    #[must_use]
    pub fn max_length(mut self, max: usize) -> Self {
        self.max_length = Some(max);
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
        max_length,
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
    if let Some(max) = max_length {
        set_attribute(r, &area, "maxlength", &max.to_string());
    }

    add_key_listener(r, &area, move |event: &KeyEvent| {
        // An IME composition uses Enter to confirm its text, so the key is left to the input method.
        if event.key != "Enter" || event.shift || event.composing {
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
    let Some(max) = max_length else {
        return area;
    };
    let wrapper = el(r, "div", &[("class", "penoos-rich-prompt-wrap")]);
    append_child(r, &wrapper, &area);
    let counter = el(r, "p", &[("class", "penoos-help"), ("aria-live", "polite")]);
    let text = create_text(r, "");
    append_child(r, &counter, &text);
    bind(r, &text, move |r, node| {
        let used = value.with(|s| CountUnit::Characters.measure(s));
        set_text(r, node, &format!("{used} of {max} characters"));
    });
    append_child(r, &wrapper, &counter);
    wrapper
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};
    use std::cell::RefCell;
    use std::rc::Rc;

    fn submissions(log: &Rc<RefCell<Vec<String>>>) -> impl FnMut(&str) + 'static + use<> {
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
    fn enter_during_ime_composition_is_left_to_the_input_method() {
        let text = Signal::new("nihon".to_owned());
        let submitted = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&submitted);
        let m = mount(
            |r| {
                let props = RichPromptProps::new("Message", Model::new(text))
                    .on_submit(move |text| sink.borrow_mut().push(text.to_owned()));
                rich_prompt(r, props)
            },
            RecordingRenderer::new(),
        );
        let mut composing = KeyEvent::new("Enter");
        composing.composing = true;
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &composing);
        assert!(!composing.is_default_prevented());
        assert!(submitted.borrow().is_empty());

        press(&m, m.root, "Enter");
        assert_eq!(*submitted.borrow(), vec!["nihon".to_owned()]);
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

    #[test]
    fn max_length_sets_the_native_limit_and_a_live_count() {
        let text = Signal::new("hello".to_owned());
        let m = mount(
            |r| {
                rich_prompt(
                    r,
                    RichPromptProps::new("Message", Model::new(text)).max_length(10),
                )
            },
            RecordingRenderer::new(),
        );
        let (area, counter) = {
            let r = m.renderer.borrow();
            let children = r.children(m.root);
            (children[0], children[1])
        };
        let r = m.renderer.borrow();
        assert_eq!(r.attr(area, "maxlength"), Some("10"));
        assert_eq!(r.text(r.children(counter)[0]), Some("5 of 10 characters"));
        drop(r);
        text.set("hello there".to_owned());
        let r = m.renderer.borrow();
        assert_eq!(r.text(r.children(counter)[0]), Some("11 of 10 characters"));
    }
}
