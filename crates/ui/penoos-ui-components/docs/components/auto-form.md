# AutoForm

An auto form builds a set of controls from a list of typed field descriptions. Each field has one control, a label, and optional help text. Use it when a form's fields are known and simple, and each field needs the same label, help, and error wiring as a hand-written control.

## When to use

- A settings or profile form with plain fields: text, numbers, long text, flags, and a short list of choices.
- A form whose fields come from a description, so the controls and their order are the same wherever the form appears.
- Do not use it for a layout that needs custom arrangement, for example two columns or a wizard. Compose the controls by hand with [form](form.md).

## Example

```rust
use penoos_ui_components::{auto_form, AutoField, AutoFormProps};
use penoos_ui_view::Model;
use penoos_ui_reactive::Signal;

let name = Model::new(Signal::new(String::new()));
let size = Model::new(Signal::new(String::new()));
let news = Model::new(Signal::new(false));

let fields = vec![
    AutoField::text("name", "Name", name).required(),
    AutoField::choice("size", "Size", size, &[("s", "Small"), ("m", "Medium"), ("l", "Large")]),
    AutoField::flag("news", "Subscribe to updates", news),
];
let form = auto_form(r, AutoFormProps::new("profile", fields));
```

## Props

`AutoFormProps::new(id, fields)` takes the form id and the fields in display order. The id prefixes each control's id, as `{id}-{name}`.

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (argument to `AutoFormProps::new`) | required | The form id. Each control's id is the form id, a dash, and the field name. |
| `fields` | `Vec<AutoField<R>>` (argument to `AutoFormProps::new`) | required | The fields, in display order. |
| `errors` | `Signal<Option<ValidationErrors>>`, through `.errors()` | none | Validation errors from `penoos-ui-validate`, a schema or the server. Each text and number field shows the first message at its path. `None` clears them. |
| `two_columns` | `bool`, through `.two_columns()` | `false` | Lays the fields out in two columns. Sections take the full width. |

Each field is built with one constructor. Every constructor takes the field `name` and a `label`.

| Constructor | Value | Control |
|-------------|-------|---------|
| `AutoField::text(name, label, value)` | `Model<String>` | Single-line text field. |
| `AutoField::number(name, label, value)` | `Model<String>` | Text field with `type="number"`. |
| `AutoField::long_text(name, label, value)` | `Model<String>` | Textarea. |
| `AutoField::flag(name, label, checked)` | `Model<bool>` | Checkbox. |
| `AutoField::choice(name, label, value, options)` | `Model<String>` and `&[(value, label)]` | Radio group in a fieldset, for [`RADIO_LIMIT`](#variants) options or fewer. More options use a select. |
| `AutoField::section(name, label, fields)` | a list of fields | A `fieldset` with a legend. Each child's name gains the section name as a prefix. |

Builder methods on a field:

| Method | Applies to | Description |
|--------|------------|-------------|
| `.required()` | text, number, choice, flag, and long-text fields | Marks the control required. On choices, flags, and long text, an asterisk follows the label. |
| `.description(text)` | text, number, and flag fields | Help text, linked with `aria-describedby`. |
| `.error(signal)` | text, number, choice, flag, and long-text fields | A reactive error message. It sets `aria-invalid` on the control. On the controls that take a label only, the message is shown under the control. |
| `.read_only()` | text and number fields | Shows the value and blocks editing. |
| `.format_number(fn)` | number fields | Shows a formatted copy of the number under the field, such as "1,234.50". The field keeps the typed number, so the stored value stays a number. |

Other constructors:

| Constructor | Description |
|-------------|-------------|
| `AutoField::repeat(name, label, row)` | A list of rows. `row(index)` returns the fields of the row at that index, so the caller can bind each row to its own data. The list starts empty. The add button appends a row, and the remove button drops the last one. Field `name` of row `i` is named `name[i].field`. |
| `AutoField::custom(name, render)` | A control the caller builds. `render(r)` returns the node, which is placed in the form as it is. |
| `AutoField::from_schema(&schema)` | Builds one field per member of a `penoos-ui-validate` `Schema`, in order. Text members become text fields, number members number fields, and boolean members flags. Required members are marked required. Arrays and nested schemas have no control here and are skipped. Each field starts with its own empty value. |

## Variants

- **Text** and **number**: the number control uses the browser's numeric input.
- **Read-only**: `read_only()` on a text or number field shows the value and blocks editing.
- **Array paths**: a name such as `products[3].name` maps to the validator's path, so the error for item 3 shows on that field.
- **Repeat**: a repeat group's rows are named by index, so `items[0].name` is the first row's name field. Errors at those paths reach the right row.
- **Section**: a fieldset with a legend. A child `city` in section `address` has the name `address.city`, so its id is `{form id}-address.city` and its error path is `address` then `city`.
- **Two columns**: `two_columns()` lays the fields out on a two-column grid once the form is at least 36rem wide, using a container query. Below that width the fields form one column. Sections span both columns.
- **Choice**: `RADIO_LIMIT` is 4. A choice with four options or fewer is a radio group in a fieldset, so the legend names the group. A choice with more options is a select.

## Behavior

- **Keyboard:** each control keeps its own keyboard behavior. Radio groups move with the arrow keys, and a select opens with the browser's native control.
- **Pointer and touch:** each control responds as its underlying component does.
- **Order:** controls appear in the order of `fields`. The form does not reorder them.
- **From a schema:** `AutoField::from_schema` maps each member's kind to a control, so the form's layout follows the schema. The values live in the fields' own models and are not returned, so validate the data with the schema and show the messages through `errors`.
- **Errors:** the form maps each validation error to the field at its path, and updates when the `errors` signal changes. A server message takes precedence over a field's own `error` signal, and the field's own signal shows when there is no server message. Errors whose path matches no field are not shown, so the caller can list them elsewhere.
- **Accessibility:** every control has a label. A choice group is a `fieldset` with a `legend`. Required and error state are announced by the control they belong to.

## Related

- [Form](form.md) groups hand-written controls and does not build them.
- [Text field](text-field.md), [textarea](textarea.md), [checkbox](checkbox.md), [radio group](radio-group.md), and [select](select.md) are the controls an auto form builds.

## Tests

Unit (`src/auto-form.rs`):

- `text_and_number_fields_use_their_input_types_and_required_flag`
- `choices_up_to_the_limit_are_radio_groups_and_more_are_selects`
- `flags_are_checkboxes_and_long_text_is_a_textarea`
- `an_error_signal_marks_the_text_field_invalid`
- `validation_errors_mark_the_field_at_their_path_and_clear_when_resolved`
- `section_fields_take_dotted_names_and_show_nested_errors`
- `two_columns_sets_the_layout_class`
- `errors_at_array_paths_reach_the_indexed_field`
- `read_only_fields_keep_their_value_visible_and_are_not_editable`
- `number_fields_ask_for_a_decimal_keyboard`
- `number_fields_show_the_formatted_value_and_keep_the_typed_number`
- `repeat_rows_are_named_by_their_index_and_added_or_removed`
- `custom_fields_place_the_node_the_caller_builds`
- `required_and_error_apply_to_choices_flags_and_long_text`
- `two_columns_wraps_the_fields_in_a_grid_that_a_container_query_widens`
- `fields_from_a_schema_map_text_number_and_bool_members_and_skip_others`

## Not yet

None.

## Out of scope

- Running validation on submit. The caller validates and sets the `errors` signal, by design. The form has no submit button and does not block submission while async validation is pending. Use [Form](form.md) with `validate` when the form needs a submit check.
