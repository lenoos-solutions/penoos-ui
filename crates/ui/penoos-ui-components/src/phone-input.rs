//! PhoneInput: a labelled `tel` input bound to a `Model<String>`, with an optional `pattern`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The input's id. The help text id derives from it. |
//! | `label` | required | A visible `<label for>`. |
//! | `value` | required | A `Model<String>`, two-way bound. |
//! | `pattern` | none | An HTML `pattern` the browser checks when the form is submitted. |
//! | `description` | none | Help text, linked with `aria-describedby`. |
//! | `disabled` | `false` | Reactive. |
//!
//! The input always sets `autocomplete="tel"`, so browsers offer saved numbers. Validation is the
//! browser's: `pattern` is checked when the form is submitted. The framework does not parse numbers.

use penoos_reactive::Signal;
use penoos_view::{append_child, bind_model, set_attribute, Model, Prop, Renderer, Shared};

use crate::util::{bind_attr, el, html_bool, text_in};

/// The props of [`phone_input`].
pub struct PhoneInputProps {
    id: String,
    label: String,
    value: Model<String>,
    pattern: Option<String>,
    description: Option<String>,
    disabled: Option<Prop<bool>>,
}

impl PhoneInputProps {
    /// Props for a phone input with an input `id`, a visible `label`, and a bound `value`.
    pub fn new(id: &str, label: &str, value: Model<String>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            value,
            pattern: None,
            description: None,
            disabled: None,
        }
    }

    /// Sets the HTML `pattern` that the value must match, such as `[0-9+ ()-]{7,20}`.
    #[must_use]
    pub fn pattern(mut self, pattern: &str) -> Self {
        self.pattern = Some(pattern.to_owned());
        self
    }

    /// Adds help text.
    #[must_use]
    pub fn description(mut self, text: &str) -> Self {
        self.description = Some(text.to_owned());
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }
}

/// Builds a labelled telephone input and returns its wrapper.
pub fn phone_input<R: Renderer>(r: &Shared<R>, props: PhoneInputProps) -> R::Node {
    let PhoneInputProps {
        id,
        label,
        value,
        pattern,
        description,
        disabled,
    } = props;
    let desc_id = format!("{id}-description");

    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label_node = el(r, "label", &[("class", "penoos-label"), ("for", &id)]);
    text_in(r, &label_node, &label);
    append_child(r, &wrapper, &label_node);

    let input = el(
        r,
        "input",
        &[
            ("id", &id),
            ("type", "tel"),
            ("class", "penoos-input"),
            ("autocomplete", "tel"),
        ],
    );
    if let Some(pattern) = &pattern {
        set_attribute(r, &input, "pattern", pattern);
    }
    bind_model(r, &input, value);
    bind_attr(r, &input, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });
    if description.is_some() {
        set_attribute(r, &input, "aria-describedby", &desc_id);
    }
    append_child(r, &wrapper, &input);

    if let Some(text) = &description {
        let help = el(r, "p", &[("id", &desc_id), ("class", "penoos-help")]);
        text_in(r, &help, text);
        append_child(r, &wrapper, &help);
    }
    wrapper
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    fn input_of(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[1]
    }

    #[test]
    fn renders_a_labelled_tel_input_with_autocomplete() {
        let phone = Signal::new(String::new());
        let m = mount(
            |r| phone_input(r, PhoneInputProps::new("phone", "Phone", Model::new(phone))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let label = r.children(m.root)[0];
        assert_eq!(r.attr(label, "for"), Some("phone"));
        let input = r.children(m.root)[1];
        assert_eq!(r.attr(input, "type"), Some("tel"));
        assert_eq!(r.attr(input, "autocomplete"), Some("tel"));
        assert_eq!(r.attr(input, "pattern"), None);
        assert_eq!(r.attr(input, "aria-describedby"), None);
    }

    #[test]
    fn pattern_is_set_on_the_input() {
        let phone = Signal::new(String::new());
        let m = mount(
            |r| {
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone))
                        .pattern("[0-9+ ()-]{7,20}"),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(input_of(&m), "pattern"),
            Some("[0-9+ ()-]{7,20}")
        );
    }

    #[test]
    fn description_is_linked_with_aria_describedby() {
        let phone = Signal::new(String::new());
        let m = mount(
            |r| {
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone))
                        .description("Include the country code."),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(
            r.attr(input_of(&m), "aria-describedby"),
            Some("phone-description")
        );
        let help = r.children(m.root)[2];
        assert_eq!(r.attr(help, "id"), Some("phone-description"));
        assert_eq!(
            r.text(r.children(help)[0]),
            Some("Include the country code.")
        );
    }

    #[test]
    fn typing_writes_the_model_and_the_model_updates_the_input() {
        let phone = Signal::new(String::new());
        let m = mount(
            |r| phone_input(r, PhoneInputProps::new("phone", "Phone", Model::new(phone))),
            RecordingRenderer::new(),
        );
        let input = input_of(&m);
        m.renderer.borrow_mut().write_value(&input, "+98 912");
        RecordingRenderer::fire(&m.renderer, input, "input");
        assert_eq!(phone.get(), "+98 912");
        phone.set("+1 555".to_owned());
        assert_eq!(m.renderer.borrow().attr(input, "value"), Some("+1 555"));
    }

    #[test]
    fn disabled_follows_the_signal() {
        let phone = Signal::new(String::new());
        let disabled = Signal::new(true);
        let m = mount(
            |r| {
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone)).disabled(disabled),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(input_of(&m), "disabled"), Some(""));
        disabled.set(false);
        assert_eq!(m.renderer.borrow().attr(input_of(&m), "disabled"), None);
    }
}
