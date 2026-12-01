//! AutoForm: a form built from typed field descriptions, one control for each field.
//!
//! | Field | Control |
//! |-------|---------|
//! | [`AutoField::text`] | Text field. |
//! | [`AutoField::number`] | Text field with `type="number"`. |
//! | [`AutoField::long_text`] | Textarea. |
//! | [`AutoField::flag`] | Checkbox. |
//! | [`AutoField::choice`] | Radio group in a fieldset for [`RADIO_LIMIT`] options or fewer, otherwise a select. |
//!
//! Each control's id is the form id, a dash, and the field name, so a label and its control stay
//! linked. `required` and `error` apply to text and number fields, which are the controls that
//! support them. Choices, flags, and long text show their label only.

use penoos_reactive::Signal;
use penoos_view::{append_child, Model, Renderer, Shared};

use crate::field::{text_field, InputKind, TextFieldProps};
use crate::radio_group::{radio_group, RadioOption, RadioProps};
use crate::select::{select, SelectOption, SelectProps};
use crate::textarea::{textarea, TextareaProps};
use crate::toggle::{checkbox, ToggleProps};
use crate::util::{el, text_in};

/// Choices up to this count use radio buttons. More choices use a select.
pub const RADIO_LIMIT: usize = 4;

enum AutoKind {
    Text(Model<String>),
    Number(Model<String>),
    LongText(Model<String>),
    Flag(Model<bool>),
    Choice(Model<String>, Vec<(String, String)>),
}

/// One field of an auto form: its name, label, control, and rules.
pub struct AutoField {
    name: String,
    label: String,
    kind: AutoKind,
    required: bool,
    description: Option<String>,
    error: Option<Signal<Option<String>>>,
}

impl AutoField {
    fn new(name: &str, label: &str, kind: AutoKind) -> Self {
        Self {
            name: name.to_owned(),
            label: label.to_owned(),
            kind,
            required: false,
            description: None,
            error: None,
        }
    }

    /// A single-line text field bound to `value`.
    pub fn text(name: &str, label: &str, value: Model<String>) -> Self {
        Self::new(name, label, AutoKind::Text(value))
    }

    /// A numeric field bound to `value`.
    pub fn number(name: &str, label: &str, value: Model<String>) -> Self {
        Self::new(name, label, AutoKind::Number(value))
    }

    /// A multi-line field bound to `value`.
    pub fn long_text(name: &str, label: &str, value: Model<String>) -> Self {
        Self::new(name, label, AutoKind::LongText(value))
    }

    /// A checkbox bound to `checked`.
    pub fn flag(name: &str, label: &str, checked: Model<bool>) -> Self {
        Self::new(name, label, AutoKind::Flag(checked))
    }

    /// One value out of `options`, given as `(value, label)` pairs and bound to `value`.
    pub fn choice(name: &str, label: &str, value: Model<String>, options: &[(&str, &str)]) -> Self {
        let options = options
            .iter()
            .map(|(value, label)| ((*value).to_owned(), (*label).to_owned()))
            .collect();
        Self::new(name, label, AutoKind::Choice(value, options))
    }

    /// Marks the field as required. Applies to text and number fields.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Adds help text below the field, linked with `aria-describedby`.
    #[must_use]
    pub fn description(mut self, text: &str) -> Self {
        self.description = Some(text.to_owned());
        self
    }

    /// Binds an error message to the field. Applies to text and number fields.
    #[must_use]
    pub fn error(mut self, error: Signal<Option<String>>) -> Self {
        self.error = Some(error);
        self
    }
}

/// The props of [`auto_form`].
pub struct AutoFormProps {
    id: String,
    fields: Vec<AutoField>,
}

impl AutoFormProps {
    /// Props for a form with `id` whose controls are `fields`, in order.
    pub fn new(id: &str, fields: Vec<AutoField>) -> Self {
        Self {
            id: id.to_owned(),
            fields,
        }
    }
}

/// Builds a form with one control per field.
pub fn auto_form<R: Renderer>(r: &Shared<R>, props: AutoFormProps) -> R::Node {
    let AutoFormProps { id, fields } = props;
    let root = el(r, "div", &[("class", "penoos-auto-form")]);
    for field in fields {
        let control = build_field(r, &id, field);
        append_child(r, &root, &control);
    }
    root
}

fn build_field<R: Renderer>(r: &Shared<R>, form_id: &str, field: AutoField) -> R::Node {
    let id = format!("{form_id}-{}", field.name);
    let AutoField {
        label,
        kind,
        required,
        description,
        error,
        ..
    } = field;
    match kind {
        AutoKind::Text(value) => text_field(
            r,
            text_props(
                &id,
                &label,
                value,
                InputKind::Text,
                required,
                description,
                error,
            ),
        ),
        AutoKind::Number(value) => text_field(
            r,
            text_props(
                &id,
                &label,
                value,
                InputKind::Number,
                required,
                description,
                error,
            ),
        ),
        AutoKind::LongText(value) => textarea(r, TextareaProps::new(&id, &label, value)),
        AutoKind::Flag(checked) => {
            let mut props = ToggleProps::new(&id, &label, checked);
            if let Some(text) = &description {
                props = props.description(text);
            }
            checkbox(r, props)
        }
        AutoKind::Choice(value, options) => choice(r, &id, &label, value, options),
    }
}

fn text_props(
    id: &str,
    label: &str,
    value: Model<String>,
    input: InputKind,
    required: bool,
    description: Option<String>,
    error: Option<Signal<Option<String>>>,
) -> TextFieldProps {
    let mut props = TextFieldProps::new(id, label, value).kind(input);
    if required {
        props = props.required();
    }
    if let Some(text) = &description {
        props = props.description(text);
    }
    if let Some(error) = error {
        props = props.error(error);
    }
    props
}

fn choice<R: Renderer>(
    r: &Shared<R>,
    id: &str,
    label: &str,
    value: Model<String>,
    options: Vec<(String, String)>,
) -> R::Node {
    if options.len() <= RADIO_LIMIT {
        let fieldset = el(r, "fieldset", &[("class", "penoos-auto-form__choice")]);
        let legend = el(r, "legend", &[]);
        text_in(r, &legend, label);
        append_child(r, &fieldset, &legend);
        let group = radio_group(
            r,
            RadioProps {
                name: id.to_owned(),
                value,
                options: options
                    .into_iter()
                    .map(|(value, label)| RadioOption { value, label })
                    .collect(),
            },
        );
        append_child(r, &fieldset, &group);
        fieldset
    } else {
        let choices = options
            .iter()
            .map(|(value, label)| SelectOption::new(value, label))
            .collect();
        select(r, SelectProps::new(id, label, value).options(choices))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    type R = RecordingRenderer;

    /// Every node below `node`, in no particular order.
    fn descendants(m: &Mounted<R>, node: RecordedNode) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        let mut out = Vec::new();
        let mut pending = r.children(node).to_vec();
        while let Some(current) = pending.pop() {
            out.push(current);
            pending.extend_from_slice(r.children(current));
        }
        out
    }

    fn with_tag(m: &Mounted<R>, tag: &str) -> Vec<RecordedNode> {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        nodes
            .into_iter()
            .filter(|n| r.tag(*n) == Some(tag))
            .collect()
    }

    fn with_role(m: &Mounted<R>, role: &str) -> Vec<RecordedNode> {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        nodes
            .into_iter()
            .filter(|n| r.attr(*n, "role") == Some(role))
            .collect()
    }

    const OPTIONS: [(&str, &str); 5] = [
        ("s", "Small"),
        ("m", "Medium"),
        ("l", "Large"),
        ("xl", "Extra large"),
        ("xxl", "Huge"),
    ];

    #[test]
    fn text_and_number_fields_use_their_input_types_and_required_flag() {
        let text = Model::new(Signal::new(String::new()));
        let number = Model::new(Signal::new(String::new()));
        let m = mount(
            |r| {
                let fields = vec![
                    AutoField::text("name", "Name", text).required(),
                    AutoField::number("age", "Age", number),
                ];
                auto_form(r, AutoFormProps::new("user", fields))
            },
            RecordingRenderer::new(),
        );
        let inputs = with_tag(&m, "input");
        let r = m.renderer.borrow();
        let by_id = |id: &str| {
            *inputs
                .iter()
                .find(|n| r.attr(**n, "id") == Some(id))
                .expect("control with the field's id")
        };
        let name = by_id("user-name");
        let age = by_id("user-age");
        assert_eq!(r.attr(name, "type"), Some("text"));
        assert_eq!(r.attr(name, "required"), Some(""));
        assert_eq!(r.attr(age, "type"), Some("number"));
        assert_eq!(r.attr(age, "required"), None);
    }

    #[test]
    fn choices_up_to_the_limit_are_radio_groups_and_more_are_selects() {
        let few = Model::new(Signal::new(String::new()));
        let many = Model::new(Signal::new(String::new()));
        let m = mount(
            |r| {
                let fields = vec![AutoField::choice(
                    "size",
                    "Size",
                    few,
                    &OPTIONS[..RADIO_LIMIT],
                )];
                auto_form(r, AutoFormProps::new("few", fields))
            },
            RecordingRenderer::new(),
        );
        assert_eq!(with_role(&m, "radiogroup").len(), 1);
        assert!(with_tag(&m, "select").is_empty());

        let m = mount(
            |r| {
                let fields = vec![AutoField::choice("size", "Size", many, &OPTIONS)];
                auto_form(r, AutoFormProps::new("many", fields))
            },
            RecordingRenderer::new(),
        );
        assert!(with_role(&m, "radiogroup").is_empty());
        assert_eq!(with_tag(&m, "select").len(), 1);
    }

    #[test]
    fn flags_are_checkboxes_and_long_text_is_a_textarea() {
        let flag = Model::new(Signal::new(false));
        let notes = Model::new(Signal::new(String::new()));
        let m = mount(
            |r| {
                let fields = vec![
                    AutoField::flag("news", "Subscribe", flag),
                    AutoField::long_text("notes", "Notes", notes),
                ];
                auto_form(r, AutoFormProps::new("prefs", fields))
            },
            RecordingRenderer::new(),
        );
        assert_eq!(with_role(&m, "checkbox").len(), 1);
        assert_eq!(with_tag(&m, "textarea").len(), 1);
    }

    #[test]
    fn an_error_signal_marks_the_text_field_invalid() {
        let value = Model::new(Signal::new(String::new()));
        let error = Signal::new(None::<String>);
        let m = mount(
            |r| {
                let fields = vec![AutoField::text("email", "Email", value).error(error)];
                auto_form(r, AutoFormProps::new("login", fields))
            },
            RecordingRenderer::new(),
        );
        let input = with_tag(&m, "input")[0];
        assert_eq!(m.renderer.borrow().attr(input, "aria-invalid"), None);
        error.set(Some("Enter an email address".to_owned()));
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-invalid"),
            Some("true")
        );
    }
}
