# Text field

A text field is a visible label, a text input, optional help text, and an optional error message, wired together for assistive technology. The label is always shown, because a placeholder is not a label. The error message is announced politely when it appears, without moving focus.

## When to use

- For a single line of typed input: an email, a name, a search query, a phone number, a web address, or a password.
- Use a [checkbox](checkbox.md) or a [switch](switch.md) for yes or no answers.
- Set `error` from validation only after the user has finished a field, so the message does not flicker while typing.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{text_field, InputKind, TextFieldProps};
use penoos_ui_view::Model;

let email = Signal::new(String::new());
let error = Signal::new(None::<String>);
let field = text_field(
    r,
    TextFieldProps::new("email", "Email", Model::new(email))
        .kind(InputKind::Email)
        .description("We never share it.")
        .error(error)
        .required()
        .autocomplete("email"),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `TextFieldProps::new`) | required | The input's `id`. The help and error ids derive from it. |
| `label` | `&str` (in `TextFieldProps::new`) | required | A visible `<label for>`. A field without a label is not possible. |
| `value` | `Model<String>` (in `TextFieldProps::new`) | required | Typing writes the model, and writing the model updates the input. |
| `kind` | `InputKind` | `Text` | The input `type`: `Text`, `Email`, `Password`, `Search`, `Tel`, `Url`, or `Number`. |
| `description` | `&str` | none | Help text, linked with `aria-describedby`. |
| `error` | `Signal<Option<String>>` | none | Reactive. `Some` sets `aria-invalid` and shows the message. `None` clears both. |
| `required` | none (a method) | off | Sets `required` and `aria-required`. The label shows an asterisk that assistive technology ignores. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Sets `disabled` on the input. |
| `placeholder` | `&str` | none | A hint inside the input. It never replaces the label. |
| `autocomplete` | `&str` | none | The `autocomplete` token, such as `email` or `current-password`. |

## Variants

`InputKind` selects the input type. It changes the keyboard on mobile devices and what the browser autofills. It does not change the markup otherwise.

## Behavior

- **Keyboard:** Tab moves into the input. Typing updates the model on every change. A disabled input is skipped by Tab.
- **Pointer and touch:** clicking the label focuses the input. The input is a normal text control, so the platform's editing and autofill work.
- **Errors:** the error element is always in the markup, so the live region exists before the first message. Setting an error updates `aria-invalid` and `aria-describedby`.
- **Accessibility:** the label is bound with `for`. `aria-describedby` lists the help text and the error, in that order, when each is present.
- `prefix(text)` and `suffix(text)` show decorative text before and after the input, such as a currency symbol or a unit. The input and its label stay the same. Icons are not part of the crate, so pass a text or symbol.

## Tests

Integration (`tests/components.rs`):

- `a_field_binds_its_label_input_and_help_text`
- `typing_writes_the_model_and_the_model_writes_the_input`
- `an_error_marks_the_input_invalid_and_is_announced_politely`
- `a_required_field_says_so_to_assistive_technology_and_hides_the_asterisk`
- `components_render_on_the_server_with_the_same_markup`

Unit (`src/field.rs`):

- `disabled_follows_its_signal`
- `an_error_without_a_description_is_the_only_thing_described`

## Not yet

- Multi-line input (see the textarea component).
- Built-in validation rules. Validation stays with the caller, which sets `error`.
