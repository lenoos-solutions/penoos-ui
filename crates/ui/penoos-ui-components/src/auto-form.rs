//! AutoForm: a form built from typed field descriptions, one control for each field.
//!
//! | Field | Control |
//! |-------|---------|
//! | [`AutoField::text`] | Text field. |
//! | [`AutoField::number`] | Text field with `type="number"`. |
//! | [`AutoField::long_text`] | Textarea. |
//! | [`AutoField::flag`] | Checkbox. |
//! | [`AutoField::choice`] | Radio group in a fieldset for [`RADIO_LIMIT`] options or fewer, otherwise a select. |
//! | [`AutoField::section`] | A fieldset with a legend, holding fields whose names gain the section prefix. |
//!
//! Each control's id is the form id, a dash, and the field's dotted name, so a label and its
//! control stay linked. `required` and `error` apply to text and number fields, which are the
//! controls that support them. Choices, flags, and long text show their label only.
//!
//! Server or schema errors reach fields through [`AutoFormProps::errors`]. An error at the path
//! `address.city` shows on the field named `address.city`. Errors for paths with no field are not
//! shown here, so the caller can list them elsewhere.

use penoos_reactive::Signal;
use penoos_validate::{Segment, ValidationErrors};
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
    Section(Vec<AutoField>),
}

/// One field of an auto form: its name, label, control, and rules.
pub struct AutoField {
    name: String,
    label: String,
    kind: AutoKind,
    required: bool,
    description: Option<String>,
    error: Option<Signal<Option<String>>>,
    read_only: bool,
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
            read_only: false,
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

    /// A group of `fields` under a legend. Each field's name gains the section name as a prefix,
    /// so a field `city` in section `address` is named `address.city`.
    pub fn section(name: &str, label: &str, fields: Vec<AutoField>) -> Self {
        Self::new(name, label, AutoKind::Section(fields))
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

    /// Binds an error message to the field. Applies to text and number fields. A server or schema
    /// error from [`AutoFormProps::errors`] takes precedence while one exists.
    #[must_use]
    pub fn error(mut self, error: Signal<Option<String>>) -> Self {
        self.error = Some(error);
        self
    }

    /// Shows the value but does not let the user change it. Applies to text and number fields.
    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }
}

/// The props of [`auto_form`].
pub struct AutoFormProps {
    id: String,
    fields: Vec<AutoField>,
    errors: Option<Signal<Option<ValidationErrors>>>,
    two_columns: bool,
}

impl AutoFormProps {
    /// Props for a form with `id` whose controls are `fields`, in order.
    pub fn new(id: &str, fields: Vec<AutoField>) -> Self {
        Self {
            id: id.to_owned(),
            fields,
            errors: None,
            two_columns: false,
        }
    }

    /// Shows validation errors on the fields they belong to. The caller sets the signal to the
    /// errors of a validation, from a schema or from the server, and to `None` when there are none.
    #[must_use]
    pub fn errors(mut self, errors: Signal<Option<ValidationErrors>>) -> Self {
        self.errors = Some(errors);
        self
    }

    /// Lays the fields out in two columns. Sections take the full width.
    #[must_use]
    pub fn two_columns(mut self) -> Self {
        self.two_columns = true;
        self
    }
}

/// Builds a form with one control per field.
pub fn auto_form<R: Renderer>(r: &Shared<R>, props: AutoFormProps) -> R::Node {
    let AutoFormProps {
        id,
        fields,
        errors,
        two_columns,
    } = props;
    let class = if two_columns {
        "penoos-auto-form penoos-auto-form--two-columns"
    } else {
        "penoos-auto-form"
    };
    let root = el(r, "div", &[("class", class)]);
    for field in fields {
        let control = build_field(r, &id, field, errors);
        append_child(r, &root, &control);
    }
    root
}

/// The path of a field name, as the validator reports it. Dots separate object members, and
/// brackets hold array indexes, so `products[3].name` is `products`, index 3, then `name`.
fn path_of(name: &str) -> Vec<Segment> {
    let mut path = Vec::new();
    for part in name.split('.') {
        let key_end = part.find('[').unwrap_or(part.len());
        path.push(Segment::Field(part[..key_end].to_owned()));
        let mut rest = &part[key_end..];
        while let Some(inner) = rest.strip_prefix('[') {
            let Some(close) = inner.find(']') else {
                break;
            };
            if let Ok(index) = inner[..close].parse::<usize>() {
                path.push(Segment::Index(index));
            }
            rest = &inner[close + 1..];
        }
    }
    path
}

/// The first message the validator reports at `name`, if there is one.
fn server_message(errors: &ValidationErrors, name: &str) -> Option<String> {
    errors
        .at(&path_of(name))
        .first()
        .map(|error| error.message.to_owned())
}

fn build_field<R: Renderer>(
    r: &Shared<R>,
    form_id: &str,
    field: AutoField,
    errors: Option<Signal<Option<ValidationErrors>>>,
) -> R::Node {
    let name = field.name.clone();
    let id = format!("{form_id}-{name}");
    let AutoField {
        label,
        kind,
        required,
        description,
        error,
        read_only,
        ..
    } = field;
    match kind {
        AutoKind::Text(value) => {
            let props = text_props(
                &id,
                &label,
                value,
                InputKind::Text,
                required,
                description,
                message_signal(&name, error, errors),
            );
            text_field(r, apply_read_only(props, read_only))
        }
        AutoKind::Number(value) => {
            let props = text_props(
                &id,
                &label,
                value,
                InputKind::Number,
                required,
                description,
                message_signal(&name, error, errors),
            );
            text_field(r, apply_read_only(props, read_only))
        }
        AutoKind::LongText(value) => textarea(r, TextareaProps::new(&id, &label, value)),
        AutoKind::Flag(checked) => {
            let mut props = ToggleProps::new(&id, &label, checked);
            if let Some(text) = &description {
                props = props.description(text);
            }
            checkbox(r, props)
        }
        AutoKind::Choice(value, options) => choice(r, &id, &label, value, options),
        AutoKind::Section(fields) => section(r, form_id, &name, &label, fields, errors),
    }
}

/// The error signal a text or number field shows. Without server errors, it is the field's own
/// signal. With them, it is the server message for the field, or the field's own message when the
/// server has none.
fn message_signal(
    name: &str,
    own: Option<Signal<Option<String>>>,
    errors: Option<Signal<Option<ValidationErrors>>>,
) -> Option<Signal<Option<String>>> {
    let Some(errors) = errors else {
        return own;
    };
    let name = name.to_owned();
    let shown = Signal::new(None::<String>);
    penoos_reactive::effect(move || {
        let server = errors.with(|found| {
            found
                .as_ref()
                .and_then(|found| server_message(found, &name))
        });
        let local = own.and_then(|own| own.get());
        shown.set(server.or(local));
    });
    Some(shown)
}

fn section<R: Renderer>(
    r: &Shared<R>,
    form_id: &str,
    name: &str,
    label: &str,
    fields: Vec<AutoField>,
    errors: Option<Signal<Option<ValidationErrors>>>,
) -> R::Node {
    let fieldset = el(r, "fieldset", &[("class", "penoos-auto-form__section")]);
    let legend = el(r, "legend", &[]);
    text_in(r, &legend, label);
    append_child(r, &fieldset, &legend);
    for mut field in fields {
        field.name = format!("{name}.{}", field.name);
        let control = build_field(r, form_id, field, errors);
        append_child(r, &fieldset, &control);
    }
    fieldset
}

fn apply_read_only(props: TextFieldProps, read_only: bool) -> TextFieldProps {
    if read_only {
        props.read_only()
    } else {
        props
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
                    .map(|(value, label)| RadioOption {
                        value,
                        label,
                        disabled: false,
                    })
                    .collect(),
                disabled: false,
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
    use penoos_json::parse;
    use penoos_validate::{array, string, Schema};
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

    fn control_with_id(m: &Mounted<R>, id: &str) -> RecordedNode {
        let nodes = with_tag(m, "input");
        let r = m.renderer.borrow();
        *nodes
            .iter()
            .find(|n| r.attr(**n, "id") == Some(id))
            .expect("control with the field's id")
    }

    const OPTIONS: [(&str, &str); 5] = [
        ("s", "Small"),
        ("m", "Medium"),
        ("l", "Large"),
        ("xl", "Extra large"),
        ("xxl", "Huge"),
    ];

    /// The validation errors of `document` against `schema`, which must have some.
    fn errors_for(schema: &Schema, document: &str) -> ValidationErrors {
        let value = parse(document).expect("valid JSON");
        schema
            .validate(&value)
            .expect_err("the document breaks the schema")
    }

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
        let r = m.renderer.borrow();
        let name = control_with_id(&m, "user-name");
        let age = control_with_id(&m, "user-age");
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
        let input = control_with_id(&m, "login-email");
        assert_eq!(m.renderer.borrow().attr(input, "aria-invalid"), None);
        error.set(Some("Enter an email address".to_owned()));
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-invalid"),
            Some("true")
        );
    }

    #[test]
    fn validation_errors_mark_the_field_at_their_path_and_clear_when_resolved() {
        let schema = Schema::new().required("email", string().min_len(5));
        let value = Model::new(Signal::new(String::new()));
        let errors = Signal::new(None::<ValidationErrors>);
        let m = mount(
            |r| {
                let fields = vec![AutoField::text("email", "Email", value)];
                auto_form(r, AutoFormProps::new("login", fields).errors(errors))
            },
            RecordingRenderer::new(),
        );
        let input = control_with_id(&m, "login-email");
        assert_eq!(m.renderer.borrow().attr(input, "aria-invalid"), None);

        errors.set(Some(errors_for(&schema, r#"{"email":"ab"}"#)));
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-invalid"),
            Some("true")
        );

        errors.set(None);
        assert_eq!(m.renderer.borrow().attr(input, "aria-invalid"), None);
    }

    #[test]
    fn section_fields_take_dotted_names_and_show_nested_errors() {
        let schema = Schema::new().required(
            "address",
            Schema::new().required("city", string().min_len(3)),
        );
        let city = Model::new(Signal::new(String::new()));
        let errors = Signal::new(None::<ValidationErrors>);
        let m = mount(
            |r| {
                let section = AutoField::section(
                    "address",
                    "Address",
                    vec![AutoField::text("city", "City", city)],
                );
                auto_form(r, AutoFormProps::new("user", vec![section]).errors(errors))
            },
            RecordingRenderer::new(),
        );
        assert_eq!(with_tag(&m, "fieldset").len(), 1);
        assert_eq!(with_tag(&m, "legend").len(), 1);
        let input = control_with_id(&m, "user-address.city");
        errors.set(Some(errors_for(&schema, r#"{"address":{"city":"x"}}"#)));
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-invalid"),
            Some("true")
        );
    }

    #[test]
    fn two_columns_sets_the_layout_class() {
        let value = Model::new(Signal::new(String::new()));
        let m = mount(
            |r| {
                let fields = vec![AutoField::text("name", "Name", value)];
                auto_form(r, AutoFormProps::new("user", fields).two_columns())
            },
            RecordingRenderer::new(),
        );
        let class = m
            .renderer
            .borrow()
            .attr(m.root, "class")
            .unwrap_or_default()
            .to_owned();
        assert!(class.contains("penoos-auto-form--two-columns"), "{class}");
    }

    #[test]
    fn errors_at_array_paths_reach_the_indexed_field() {
        let schema = Schema::new().required(
            "products",
            array(Schema::new().required("name", string().min_len(2))),
        );
        let name = Model::new(Signal::new(String::new()));
        let errors = Signal::new(None::<ValidationErrors>);
        let m = mount(
            |r| {
                let fields = vec![AutoField::text("products[0].name", "Name", name)];
                auto_form(r, AutoFormProps::new("cart", fields).errors(errors))
            },
            RecordingRenderer::new(),
        );
        let input = control_with_id(&m, "cart-products[0].name");
        errors.set(Some(errors_for(&schema, r#"{"products":[{"name":"x"}]}"#)));
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-invalid"),
            Some("true")
        );
    }

    #[test]
    fn read_only_fields_keep_their_value_visible_and_are_not_editable() {
        let value = Model::new(Signal::new("INV-1".to_owned()));
        let m = mount(
            |r| {
                let fields = vec![AutoField::text("invoice", "Invoice", value).read_only()];
                auto_form(r, AutoFormProps::new("bill", fields))
            },
            RecordingRenderer::new(),
        );
        let input = control_with_id(&m, "bill-invoice");
        assert_eq!(m.renderer.borrow().attr(input, "readonly"), Some(""));
    }

    #[test]
    fn number_fields_ask_for_a_decimal_keyboard() {
        let value = Model::new(Signal::new(String::new()));
        let m = mount(
            |r| {
                let fields = vec![AutoField::number("price", "Price", value)];
                auto_form(r, AutoFormProps::new("shop", fields))
            },
            RecordingRenderer::new(),
        );
        let input = control_with_id(&m, "shop-price");
        assert_eq!(
            m.renderer.borrow().attr(input, "inputmode"),
            Some("decimal")
        );
    }
}
