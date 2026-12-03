//! TextField: a label, an input, help text, and an error message, wired together.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The input's id. Ids for help and error text derive from it. |
//! | `label` | required | A visible `<label for>`. A field without a label is not possible. |
//! | `value` | required | A `Model<String>`: typing writes it, and writing it updates the input. |
//! | `kind` | `Text` | The input `type`. |
//! | `description` | none | Help text, linked with `aria-describedby`. |
//! | `error` | none | A reactive message. It sets `aria-invalid` and is announced politely. |
//! | `required` | `false` | Sets `required` and `aria-required`. The label shows an asterisk. |
//! | `disabled` | `false` | Reactive. |
//! | `placeholder`, `autocomplete` | none | Never a replacement for the label. |
//!
//! Accessibility (WCAG 1.3.1, 3.3.1, 3.3.2, 4.1.2): the label is bound by `for`, help and error
//! text by `aria-describedby`, and the error is a polite live region so it is read when it
//! appears without moving focus.

use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Prop, Renderer, Shared, bind_model, set_attribute};

use crate::util::{aria_bool, bind, bind_attr, el, html_bool, text_in};

/// The `type` of the input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputKind {
    /// Plain text.
    #[default]
    Text,
    /// An email address.
    Email,
    /// A password.
    Password,
    /// A search query.
    Search,
    /// A telephone number.
    Tel,
    /// A web address.
    Url,
    /// A number, shown with the browser's numeric input.
    Number,
}

impl InputKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Password => "password",
            Self::Search => "search",
            Self::Tel => "tel",
            Self::Url => "url",
            Self::Number => "number",
        }
    }
}

/// The props of [`text_field`].
pub struct TextFieldProps {
    id: String,
    label: String,
    value: Model<String>,
    kind: InputKind,
    description: Option<String>,
    error: Option<Prop<Option<String>>>,
    required: bool,
    disabled: Option<Prop<bool>>,
    placeholder: Option<String>,
    autocomplete: Option<String>,
    read_only: bool,
    prefix: Option<String>,
    suffix: Option<String>,
}

impl TextFieldProps {
    /// Props for a field with an input `id`, a visible `label`, and a bound `value`.
    pub fn new(id: &str, label: &str, value: Model<String>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            value,
            kind: InputKind::default(),
            description: None,
            error: None,
            required: false,
            disabled: None,
            placeholder: None,
            autocomplete: None,
            read_only: false,
            prefix: None,
            suffix: None,
        }
    }

    /// Sets the input type.
    #[must_use]
    pub fn kind(mut self, kind: InputKind) -> Self {
        self.kind = kind;
        self
    }

    /// Adds help text.
    #[must_use]
    pub fn description(mut self, text: &str) -> Self {
        self.description = Some(text.to_owned());
        self
    }

    /// Binds an error message. `None` means no error.
    #[must_use]
    pub fn error(mut self, error: Signal<Option<String>>) -> Self {
        self.error = Some(Prop::new(error));
        self
    }

    /// Marks the field as required.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Makes the value visible and selectable but not editable.
    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Sets a placeholder.
    #[must_use]
    pub fn placeholder(mut self, text: &str) -> Self {
        self.placeholder = Some(text.to_owned());
        self
    }

    /// Sets the `autocomplete` token, such as `email` or `current-password`.
    /// Shows `text` before the input, such as a currency symbol or a scheme. It is decorative text,
    /// so the input's label still names the field. Icons are passed as text or symbols.
    #[must_use]
    pub fn prefix(mut self, text: &str) -> Self {
        self.prefix = Some(text.to_owned());
        self
    }

    /// Shows `text` after the input, such as a unit. See [`TextFieldProps::prefix`].
    #[must_use]
    pub fn suffix(mut self, text: &str) -> Self {
        self.suffix = Some(text.to_owned());
        self
    }

    #[must_use]
    pub fn autocomplete(mut self, token: &str) -> Self {
        self.autocomplete = Some(token.to_owned());
        self
    }
}

/// A decorative text piece beside the input.
fn adornment<R: Renderer>(r: &Shared<R>, text: &str) -> R::Node {
    let node = el(r, "span", &[("class", "penoos-input__adornment")]);
    text_in(r, &node, text);
    node
}

/// Builds a labelled text field and returns its wrapper.
pub fn text_field<R: Renderer>(r: &Shared<R>, props: TextFieldProps) -> R::Node {
    let TextFieldProps {
        id,
        label,
        value,
        kind,
        description,
        error,
        required,
        disabled,
        placeholder,
        autocomplete,
        read_only,
        prefix,
        suffix,
    } = props;
    let (desc_id, error_id) = (format!("{id}-description"), format!("{id}-error"));

    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label_node = el(r, "label", &[("class", "penoos-label"), ("for", &id)]);
    text_in(r, &label_node, &label);
    if required {
        // The asterisk is decoration: `required` already tells assistive technology.
        let star = el(
            r,
            "span",
            &[("aria-hidden", "true"), ("class", "penoos-required")],
        );
        text_in(r, &star, " *");
        penoos_ui_view::append_child(r, &label_node, &star);
    }
    penoos_ui_view::append_child(r, &wrapper, &label_node);

    let input = el(
        r,
        "input",
        &[
            ("id", &id),
            ("type", kind.as_str()),
            ("class", "penoos-input"),
        ],
    );
    for (name, v) in [
        ("placeholder", &placeholder),
        ("autocomplete", &autocomplete),
    ] {
        if let Some(v) = v {
            set_attribute(r, &input, name, v);
        }
    }
    if required {
        set_attribute(r, &input, "required", "");
        set_attribute(r, &input, "aria-required", "true");
    }
    if read_only {
        set_attribute(r, &input, "readonly", "");
    }
    if kind == InputKind::Number {
        set_attribute(r, &input, "inputmode", "decimal");
    }
    bind_attr(r, &input, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });
    bind_model(r, &input, value);
    if prefix.is_none() && suffix.is_none() {
        penoos_ui_view::append_child(r, &wrapper, &input);
    } else {
        let group = el(r, "div", &[("class", "penoos-input-group")]);
        if let Some(text) = &prefix {
            penoos_ui_view::append_child(r, &group, &adornment(r, text));
        }
        penoos_ui_view::append_child(r, &group, &input);
        if let Some(text) = &suffix {
            penoos_ui_view::append_child(r, &group, &adornment(r, text));
        }
        penoos_ui_view::append_child(r, &wrapper, &group);
    }

    if let Some(text) = &description {
        let help = el(r, "p", &[("id", &desc_id), ("class", "penoos-help")]);
        text_in(r, &help, text);
        penoos_ui_view::append_child(r, &wrapper, &help);
    }

    // The error element is always present, so the live region exists before the message.
    let error_node = el(
        r,
        "p",
        &[
            ("id", &error_id),
            ("class", "penoos-error"),
            ("aria-live", "polite"),
        ],
    );
    let message = penoos_ui_view::create_text(r, "");
    penoos_ui_view::append_child(r, &error_node, &message);
    penoos_ui_view::append_child(r, &wrapper, &error_node);
    {
        let current = move || error.and_then(|e| e.get());
        let has_description = description.is_some();
        bind(r, &message, move |r, node| {
            penoos_ui_view::set_text(r, node, &current().unwrap_or_default());
        });
        bind_attr(r, &input, "aria-invalid", move || {
            aria_bool(current().is_some())
        });
        bind_attr(r, &input, "aria-describedby", move || {
            let mut ids: Vec<&str> = Vec::new();
            if has_description {
                ids.push(&desc_id);
            }
            if current().is_some() {
                ids.push(&error_id);
            }
            (!ids.is_empty()).then(|| ids.join(" "))
        });
    }
    wrapper
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_ssr::render_to_string;
    use penoos_ui_view::testing::RecordingRenderer;
    use penoos_ui_view::{Model, mount};

    use super::{TextFieldProps, text_field};

    #[test]
    fn disabled_follows_its_signal() {
        let disabled = Signal::new(false);
        let m = mount(
            |r| {
                let props =
                    TextFieldProps::new("name", "Name", Model::new(Signal::new(String::new())))
                        .disabled(disabled);
                text_field(r, props)
            },
            RecordingRenderer::new(),
        );
        let input = m.renderer.borrow().children(m.root)[1];
        assert_eq!(m.renderer.borrow().attr(input, "disabled"), None);
        disabled.set(true);
        assert_eq!(m.renderer.borrow().attr(input, "disabled"), Some(""));
    }

    #[test]
    fn an_error_without_a_description_is_the_only_thing_described() {
        let page = render_to_string(|r| {
            let props =
                TextFieldProps::new("zip", "Postcode", Model::new(Signal::new(String::new())))
                    .error(Signal::new(Some("Required".to_owned())));
            text_field(r, props)
        });
        assert!(
            page.html.contains("aria-describedby=\"zip-error\""),
            "{}",
            page.html
        );
        assert!(page.html.contains("aria-invalid=\"true\""), "{}", page.html);
        assert!(!page.html.contains("zip-description"), "{}", page.html);
    }

    #[test]
    fn prefix_and_suffix_wrap_the_input_in_a_group_and_leave_plain_fields_alone() {
        let adorned = mount(
            |r| {
                text_field(
                    r,
                    TextFieldProps::new("price", "Price", Model::new(Signal::new(String::new())))
                        .prefix("$")
                        .suffix("USD"),
                )
            },
            RecordingRenderer::new(),
        );
        let group = adorned.renderer.borrow().children(adorned.root)[1];
        let parts: Vec<_> = adorned.renderer.borrow().children(group).to_vec();
        assert_eq!(parts.len(), 3, "prefix, input, suffix");
        assert_eq!(
            adorned
                .renderer
                .borrow()
                .text(adorned.renderer.borrow().children(parts[0])[0]),
            Some("$")
        );
        assert_eq!(
            adorned
                .renderer
                .borrow()
                .text(adorned.renderer.borrow().children(parts[2])[0]),
            Some("USD")
        );

        let plain = mount(
            |r| {
                text_field(
                    r,
                    TextFieldProps::new("name", "Name", Model::new(Signal::new(String::new()))),
                )
            },
            RecordingRenderer::new(),
        );
        let input = plain.renderer.borrow().children(plain.root)[1];
        assert_eq!(
            plain.renderer.borrow().tag(input),
            Some("input"),
            "no group without adornments"
        );
    }
}
