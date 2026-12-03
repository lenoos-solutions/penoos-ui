//! AutoForm: a form built from typed field descriptions, one control for each field.
//!
//! | Field | Control |
//! |-------|---------|
//! | [`AutoField::text`] | Text field. |
//! | [`AutoField::number`] | Text field with `type="number"`. [`AutoField::format_number`] shows a formatted copy of the number under it. |
//! | [`AutoField::long_text`] | Textarea. |
//! | [`AutoField::flag`] | Checkbox. |
//! | [`AutoField::choice`] | Radio group in a fieldset for [`RADIO_LIMIT`] options or fewer, otherwise a select. |
//! | [`AutoField::section`] | A fieldset with a legend, holding fields whose names gain the section prefix. |
//! | [`AutoField::repeat`] | A list of rows, each built from a row function, with add and remove buttons. Names gain the row index, such as `items[0].name`. |
//! | [`AutoField::custom`] | A node the caller builds. It is placed as it is. |
//!
//! Each control's id is the form id, a dash, and the field's dotted name, so a label and its
//! control stay linked. `required` and `error` apply to text, number, choice, flag, and long-text
//! fields. A required choice, flag, or long text shows an asterisk after its label, and its error
//! message appears under it.
//!
//! Server or schema errors reach fields through [`AutoFormProps::errors`]. An error at the path
//! `address.city` shows on the field named `address.city`. Errors for paths with no field are not
//! shown here, so the caller can list them elsewhere. The caller validates the data and sets the
//! errors; this form does not validate on submit.
//!
//! With [`AutoFormProps::two_columns`] the fields form two columns once the form is at least
//! 36rem wide, and one column below that.

use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_validate::{RuleKind, Schema, Segment, ValidationErrors};
use penoos_ui_view::{
    Model, Renderer, Shared, add_listener, append_child, create_text, for_each, set_text,
};

use crate::field::{InputKind, TextFieldProps, text_field};
use crate::radio_group::{RadioOption, RadioProps, radio_group};
use crate::select::{SelectOption, SelectProps, select};
use crate::textarea::{TextareaProps, textarea};
use crate::toggle::{ToggleProps, checkbox};
use crate::util::{bind, bind_attr, el, html_bool, text_in};

/// Choices up to this count use radio buttons. More choices use a select.
pub const RADIO_LIMIT: usize = 4;

/// Builds the rows of a [`AutoField::repeat`] group: the fields of the row at an index.
type RowBuilder<R> = Rc<dyn Fn(usize) -> Vec<AutoField<R>>>;

/// Builds a caller's control from the renderer.
type CustomBuilder<R> = Rc<dyn Fn(&Shared<R>) -> <R as Renderer>::Node>;

/// Formats a number for display.
type NumberFormat = Rc<dyn Fn(f64) -> String>;

enum AutoKind<R: Renderer> {
    Text(Model<String>),
    Number(Model<String>),
    LongText(Model<String>),
    Flag(Model<bool>),
    Choice(Model<String>, Vec<(String, String)>),
    Section(Vec<AutoField<R>>),
    Repeat(RowBuilder<R>),
    Custom(CustomBuilder<R>),
}

/// One field of an auto form: its name, label, control, and rules.
pub struct AutoField<R: Renderer> {
    name: String,
    label: String,
    kind: AutoKind<R>,
    required: bool,
    description: Option<String>,
    error: Option<Signal<Option<String>>>,
    read_only: bool,
    format_number: Option<NumberFormat>,
}

impl<R: Renderer> AutoField<R> {
    fn new(name: &str, label: &str, kind: AutoKind<R>) -> Self {
        Self {
            name: name.to_owned(),
            label: label.to_owned(),
            kind,
            required: false,
            description: None,
            error: None,
            read_only: false,
            format_number: None,
        }
    }

    /// Builds one field per member of `schema`, in order. A text member becomes a text field, a
    /// number member a number field, and a boolean member a flag. A required member is marked
    /// required. Members of other kinds, such as arrays and nested schemas, have no control here
    /// and are skipped. Each field starts empty, with its own value.
    pub fn from_schema(schema: &Schema) -> Vec<Self> {
        schema
            .fields()
            .into_iter()
            .filter_map(|spec| {
                let field = match spec.kind {
                    RuleKind::Text => Self::text(
                        &spec.name,
                        &spec.name,
                        Model::new(Signal::new(String::new())),
                    ),
                    RuleKind::Number => Self::number(
                        &spec.name,
                        &spec.name,
                        Model::new(Signal::new(String::new())),
                    ),
                    RuleKind::Bool => {
                        Self::flag(&spec.name, &spec.name, Model::new(Signal::new(false)))
                    }
                    RuleKind::Other => return None,
                };
                Some(if spec.required {
                    field.required()
                } else {
                    field
                })
            })
            .collect()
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
    pub fn section(name: &str, label: &str, fields: Vec<AutoField<R>>) -> Self {
        Self::new(name, label, AutoKind::Section(fields))
    }

    /// A list of rows. `row` builds the fields of the row at an index, so the caller can bind each
    /// row to its own data. The group starts empty; the add button appends a row and the remove
    /// button drops the last one. Each field of row `i` is named `name[i].field`.
    pub fn repeat(
        name: &str,
        label: &str,
        row: impl Fn(usize) -> Vec<AutoField<R>> + 'static,
    ) -> Self {
        Self::new(name, label, AutoKind::Repeat(Rc::new(row)))
    }

    /// A control the caller builds. `render` receives the renderer and returns the node, which is
    /// placed in the form as it is.
    pub fn custom(name: &str, render: impl Fn(&Shared<R>) -> R::Node + 'static) -> Self {
        Self::new(name, "", AutoKind::Custom(Rc::new(render)))
    }

    /// Shows the number formatted under the field, such as "1,234.50". The value stays a number.
    /// Applies to number fields.
    #[must_use]
    pub fn format_number(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format_number = Some(Rc::new(format));
        self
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
pub struct AutoFormProps<R: Renderer> {
    id: String,
    fields: Vec<AutoField<R>>,
    errors: Option<Signal<Option<ValidationErrors>>>,
    two_columns: bool,
}

impl<R: Renderer> AutoFormProps<R> {
    /// Props for a form with `id` whose controls are `fields`, in order.
    pub fn new(id: &str, fields: Vec<AutoField<R>>) -> Self {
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
pub fn auto_form<R: Renderer>(r: &Shared<R>, props: AutoFormProps<R>) -> R::Node {
    let AutoFormProps {
        id,
        fields,
        errors,
        two_columns,
    } = props;
    if !two_columns {
        let root = el(r, "div", &[("class", "penoos-auto-form")]);
        for field in fields {
            let control = build_field(r, &id, field, errors);
            append_child(r, &root, &control);
        }
        return root;
    }
    let root = el(
        r,
        "div",
        &[("class", "penoos-auto-form penoos-auto-form--two-columns")],
    );
    let grid = el(r, "div", &[("class", "penoos-auto-form__fields")]);
    for field in fields {
        let control = build_field(r, &id, field, errors);
        append_child(r, &grid, &control);
    }
    append_child(r, &root, &grid);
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
    field: AutoField<R>,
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
        format_number,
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
            let control = text_field(r, apply_read_only(props, read_only));
            match format_number {
                Some(format) => with_formatted_number(r, control, value, format),
                None => control,
            }
        }
        AutoKind::LongText(value) => {
            let control = textarea(r, TextareaProps::new(&id, &marked(&label, required), value));
            with_message(r, control, message_signal(&name, error, errors))
        }
        AutoKind::Flag(checked) => {
            let mut props = ToggleProps::new(&id, &marked(&label, required), checked);
            if let Some(text) = &description {
                props = props.description(text);
            }
            let control = checkbox(r, props);
            with_message(r, control, message_signal(&name, error, errors))
        }
        AutoKind::Choice(value, options) => {
            let control = choice(r, &id, &marked(&label, required), value, options);
            with_message(r, control, message_signal(&name, error, errors))
        }
        AutoKind::Section(fields) => section(r, form_id, &name, &label, fields, errors),
        AutoKind::Repeat(row) => repeat_group(r, form_id, &name, &label, row, errors),
        AutoKind::Custom(render) => (*render)(r),
    }
}

/// The label with an asterisk when the field is required. Used by the controls that take a label
/// only, which have no required marker of their own.
fn marked(label: &str, required: bool) -> String {
    if required {
        format!("{label} *")
    } else {
        label.to_owned()
    }
}

/// Wraps a control that has no error element of its own, and shows `message` under it. Without a
/// message signal the control is returned as it is.
fn with_message<R: Renderer>(
    r: &Shared<R>,
    control: R::Node,
    message: Option<Signal<Option<String>>>,
) -> R::Node {
    let Some(message) = message else {
        return control;
    };
    let wrapper = el(r, "div", &[("class", "penoos-auto-form__item")]);
    append_child(r, &wrapper, &control);
    let note = el(
        r,
        "p",
        &[("class", "penoos-error"), ("aria-live", "polite")],
    );
    let text = create_text(r, "");
    append_child(r, &note, &text);
    bind(r, &text, move |r, node| {
        set_text(r, node, &message.get().unwrap_or_default());
    });
    append_child(r, &wrapper, &note);
    wrapper
}

/// Shows the number under a number field, formatted by `format`. The field keeps the typed value.
fn with_formatted_number<R: Renderer>(
    r: &Shared<R>,
    control: R::Node,
    value: Model<String>,
    format: NumberFormat,
) -> R::Node {
    let wrapper = el(r, "div", &[("class", "penoos-auto-form__item")]);
    append_child(r, &wrapper, &control);
    let shown = el(r, "p", &[("class", "penoos-help")]);
    let text = create_text(r, "");
    append_child(r, &shown, &text);
    bind(r, &text, move |r, node| {
        let formatted = value
            .with(|typed| typed.trim().parse::<f64>().ok().filter(|n| n.is_finite()))
            .map_or_else(String::new, |n| (*format)(n));
        set_text(r, node, &formatted);
    });
    append_child(r, &wrapper, &shown);
    wrapper
}

/// A fieldset with a list of rows and buttons that add a row or remove the last one.
fn repeat_group<R: Renderer>(
    r: &Shared<R>,
    form_id: &str,
    name: &str,
    label: &str,
    row: RowBuilder<R>,
    errors: Option<Signal<Option<ValidationErrors>>>,
) -> R::Node {
    let fieldset = el(r, "fieldset", &[("class", "penoos-auto-form__repeat")]);
    let legend = el(r, "legend", &[]);
    text_in(r, &legend, label);
    append_child(r, &fieldset, &legend);

    let rows = Signal::new(0usize);
    let list = el(r, "div", &[("class", "penoos-auto-form__rows")]);
    let (form_id, name) = (form_id.to_owned(), name.to_owned());
    for_each(
        r,
        &list,
        move || (0..rows.get()).collect::<Vec<usize>>(),
        |index: &usize| *index,
        move |r, index: &usize| {
            let index = *index;
            let node = el(r, "div", &[("class", "penoos-auto-form__row")]);
            for mut field in row(index) {
                field.name = format!("{name}[{index}].{}", field.name);
                let control = build_field(r, &form_id, field, errors);
                append_child(r, &node, &control);
            }
            node
        },
    );
    append_child(r, &fieldset, &list);

    let add = el(
        r,
        "button",
        &[("type", "button"), ("class", "penoos-auto-form__add")],
    );
    text_in(r, &add, &format!("Add {label}"));
    add_listener(r, &add, "click", Box::new(move || rows.set(rows.get() + 1)));
    append_child(r, &fieldset, &add);

    let remove = el(
        r,
        "button",
        &[("type", "button"), ("class", "penoos-auto-form__remove")],
    );
    text_in(r, &remove, "Remove last");
    bind_attr(r, &remove, "disabled", move || html_bool(rows.get() == 0));
    add_listener(
        r,
        &remove,
        "click",
        Box::new(move || rows.set(rows.get().saturating_sub(1))),
    );
    append_child(r, &fieldset, &remove);
    fieldset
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
    penoos_ui_reactive::effect(move || {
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
    fields: Vec<AutoField<R>>,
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
    if read_only { props.read_only() } else { props }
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
    use penoos_ui_json::parse;
    use penoos_ui_validate::{Schema, array, string};
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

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
    fn fields_from_a_schema_map_text_number_and_bool_members_and_skip_others() {
        let schema = Schema::new()
            .required("name", string())
            .optional("age", penoos_ui_validate::integer())
            .required("news", penoos_ui_validate::boolean())
            .optional("tags", array(string()));
        let m = mount(
            |r| {
                auto_form(
                    r,
                    AutoFormProps::new("user", AutoField::from_schema(&schema)),
                )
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
        drop(r);
        assert_eq!(
            with_role(&m, "checkbox").len(),
            1,
            "the boolean member is a flag"
        );
        assert_eq!(
            with_tag(&m, "input").len(),
            2,
            "the array member has no control"
        );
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

    #[test]
    fn number_fields_show_the_formatted_value_and_keep_the_typed_number() {
        let value = Model::new(Signal::new("1234.5".to_owned()));
        let m = mount(
            |r| {
                let field =
                    AutoField::number("price", "Price", value).format_number(|n| format!("{n:.2}"));
                auto_form(r, AutoFormProps::new("shop", vec![field]))
            },
            RecordingRenderer::new(),
        );
        let shown = with_class_nodes(&m, "penoos-help")[0];
        assert_eq!(text_of(&m, shown), "1234.50");
        assert_eq!(value.get(), "1234.5");
    }

    fn text_of(m: &Mounted<R>, node: RecordedNode) -> String {
        let r = m.renderer.borrow();
        r.text(r.children(node)[0]).unwrap_or_default().to_owned()
    }

    #[test]
    fn repeat_rows_are_named_by_their_index_and_added_or_removed() {
        let m = mount(
            |r| {
                let field = AutoField::repeat("items", "Item", |index| {
                    let name = Model::new(Signal::new(format!("item {index}")));
                    vec![AutoField::text("name", "Name", name)]
                });
                auto_form(r, AutoFormProps::new("cart", vec![field]))
            },
            RecordingRenderer::new(),
        );
        assert!(with_tag(&m, "input").is_empty(), "the group starts empty");
        let add = with_role_or_class(&m, "penoos-auto-form__add");
        RecordingRenderer::fire(&m.renderer, add, "click");
        RecordingRenderer::fire(&m.renderer, add, "click");
        let mut names: Vec<String> = with_tag(&m, "input")
            .iter()
            .map(|n| {
                let r = m.renderer.borrow();
                r.attr(*n, "id").unwrap_or_default().to_owned()
            })
            .collect();
        names.sort();
        assert_eq!(names, ["cart-items[0].name", "cart-items[1].name"]);

        let remove = with_role_or_class(&m, "penoos-auto-form__remove");
        RecordingRenderer::fire(&m.renderer, remove, "click");
        assert_eq!(with_tag(&m, "input").len(), 1);
    }

    fn with_role_or_class(m: &Mounted<R>, class: &str) -> RecordedNode {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        *nodes
            .iter()
            .find(|n| crate::util::has_class_attr(&r, **n, class))
            .expect("a control with that class")
    }

    #[test]
    fn custom_fields_place_the_node_the_caller_builds() {
        let m = mount(
            |r| {
                let field = AutoField::custom("color", |r| {
                    let node = penoos_ui_view::create_element(r, "input");
                    penoos_ui_view::set_attribute(r, &node, "type", "color");
                    node
                });
                auto_form(r, AutoFormProps::new("paint", vec![field]))
            },
            RecordingRenderer::new(),
        );
        assert_eq!(with_tag(&m, "input").len(), 1);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(with_tag(&m, "input")[0], "type"), Some("color"));
    }

    #[test]
    fn required_and_error_apply_to_choices_flags_and_long_text() {
        let message = Signal::new(Some("Pick one.".to_owned()));
        let m = mount(
            move |r| {
                let fields = vec![
                    AutoField::flag("terms", "Accept", Model::new(Signal::new(false)))
                        .required()
                        .error(message),
                    AutoField::long_text("notes", "Notes", Model::new(Signal::new(String::new())))
                        .required(),
                    AutoField::choice(
                        "size",
                        "Size",
                        Model::new(Signal::new(String::new())),
                        &OPTIONS,
                    )
                    .required(),
                ];
                auto_form(r, AutoFormProps::new("order", fields))
            },
            RecordingRenderer::new(),
        );
        let errors = with_class_nodes(&m, "penoos-error");
        assert_eq!(errors.len(), 1, "only the flag has an error signal");
        assert_eq!(text_of(&m, errors[0]), "Pick one.");
        let labels: Vec<String> = with_tag(&m, "label")
            .iter()
            .chain(with_tag(&m, "legend").iter())
            .map(|n| {
                let r = m.renderer.borrow();
                r.children(*n).iter().filter_map(|c| r.text(*c)).collect()
            })
            .collect();
        assert!(labels.iter().any(|l| l == "Notes *"), "{labels:?}");
        assert!(labels.iter().any(|l| l == "Size *"), "{labels:?}");
    }

    fn with_class_nodes(m: &Mounted<R>, class: &str) -> Vec<RecordedNode> {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        nodes
            .into_iter()
            .filter(|n| crate::util::has_class_attr(&r, *n, class))
            .collect()
    }

    #[test]
    fn two_columns_wraps_the_fields_in_a_grid_that_a_container_query_widens() {
        let value = Model::new(Signal::new(String::new()));
        let m = mount(
            |r| {
                let fields = vec![AutoField::text("name", "Name", value)];
                auto_form(r, AutoFormProps::new("user", fields).two_columns())
            },
            RecordingRenderer::new(),
        );
        let grid = m.renderer.borrow().children(m.root)[0];
        assert!(crate::util::has_class_attr(
            &m.renderer.borrow(),
            grid,
            "penoos-auto-form__fields"
        ));
    }
}
