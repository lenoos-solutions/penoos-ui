# AutoForm

An auto form builds a set of controls from a list of typed field descriptions. Each field has one control, a label, and optional help text. Use it when a form's fields are known and simple, and each field needs the same label, help, and error wiring as a hand-written control.

## When to use

- A settings or profile form with plain fields: text, numbers, long text, flags, and a short list of choices.
- A form whose fields come from a description, so the controls and their order are the same wherever the form appears.
- Do not use it for a layout that needs custom arrangement, for example two columns or a wizard. Compose the controls by hand with [form](form.md).

## Example

```rust
use penoos_ui_components::{auto_form, AutoField, AutoFormProps};
use penoos_view::Model;
use penoos_reactive::Signal;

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
| `fields` | `Vec<AutoField>` (argument to `AutoFormProps::new`) | required | The fields, in display order. |

Each field is built with one constructor. Every constructor takes the field `name` and a `label`.

| Constructor | Value | Control |
|-------------|-------|---------|
| `AutoField::text(name, label, value)` | `Model<String>` | Single-line text field. |
| `AutoField::number(name, label, value)` | `Model<String>` | Text field with `type="number"`. |
| `AutoField::long_text(name, label, value)` | `Model<String>` | Textarea. |
| `AutoField::flag(name, label, checked)` | `Model<bool>` | Checkbox. |
| `AutoField::choice(name, label, value, options)` | `Model<String>` and `&[(value, label)]` | Radio group in a fieldset, for [`RADIO_LIMIT`](#variants) options or fewer. More options use a select. |

Builder methods on a field:

| Method | Applies to | Description |
|--------|------------|-------------|
| `.required()` | text and number fields | Marks the control required. |
| `.description(text)` | text, number, and flag fields | Help text, linked with `aria-describedby`. |
| `.error(signal)` | text and number fields | A reactive error message. It sets `aria-invalid` on the control. |

## Variants

- **Text** and **number**: the number control uses the browser's numeric input.
- **Choice**: `RADIO_LIMIT` is 4. A choice with four options or fewer is a radio group in a fieldset, so the legend names the group. A choice with more options is a select.

## Behavior

- **Keyboard:** each control keeps its own keyboard behavior. Radio groups move with the arrow keys, and a select opens with the browser's native control.
- **Pointer and touch:** each control responds as its underlying component does.
- **Order:** controls appear in the order of `fields`. The form does not reorder them.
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

## Not yet

- Mapping schema types automatically. The fields are described by hand. A derive or a `penoos-validate` schema can build the descriptions later.
- Validation rules. Validation stays with the caller, which sets each field's error signal. A schema-driven rule set and mapping of server errors by path (for example `products[3].name`) are not built yet.
- Nested structs as sections, and repeatable `Vec` groups.
- `required` and `error` on choices, flags, and long text. Those controls take a label only in this version.
- Two-column layout at a wide breakpoint, read-only fields, and a custom control per field.
- Number format and `inputmode`. The number field uses `type="number"` and nothing more.
