# Phone Input

A labelled telephone input bound to a model. It sets `type="tel"` and `autocomplete="tel"`, so
mobile browsers show the phone keypad and offer saved numbers. An optional HTML `pattern` and a help
text complete it.

## When to use

- A form field that collects a phone number for contact or two-factor sign-in.
- Any telephone number, where the phone keypad and autofill help the user.

Use [`text_field`](text-field.md) with `InputKind::Email` or `InputKind::Text` for other contact
details.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{phone_input, PhoneInputProps};
use penoos_view::Model;

let phone = Signal::new(String::new());
let props = PhoneInputProps::new("phone", "Mobile number", Model::new(phone))
    .pattern("[0-9+ ()-]{7,20}")
    .description("Include the country code, such as +98.");
phone_input(&renderer, props);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (constructor) | required | The input's id. The help text id derives from it. |
| `label` | `&str` (constructor) | required | The visible `<label for>`. |
| `value` | `Model<String>` (constructor) | required | The number as typed. Two-way bound. |
| `pattern` | `&str` | none | An HTML `pattern` that the value must match. Set as the `pattern` attribute. |
| `description` | `&str` | none | Help text, linked with `aria-describedby`. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Removes the input from the tab order. |

## Variants

None. The input has one look; the stylesheet's `penoos-field`, `penoos-label`, `penoos-input` and
`penoos-help` classes style it.

## Behavior

**Validation.** The `pattern` is enforced by the browser when the surrounding form is submitted,
and the browser then marks the input `:invalid`. The framework does not parse phone numbers, so
the pattern is the only rule. Use a pattern that accepts the formats your users type.

**Keyboard.** A plain text input: typing, arrow keys, and selection work as usual.

**Pointer and touch.** Tapping the field opens the phone keypad on mobile devices.

**Accessibility.** The label is bound with `for`. A description is linked with
`aria-describedby`, so screen readers read it after the label. The input keeps the native
`type="tel"` semantics.

## Tests

Unit tests in `src/phone-input.rs`:

- `renders_a_labelled_tel_input_with_autocomplete`
- `pattern_is_set_on_the_input`
- `description_is_linked_with_aria_describedby`
- `typing_writes_the_model_and_the_model_updates_the_input`
- `disabled_follows_the_signal`

## Not yet

- Country-code selector and per-country formatting (for example `+98 912 …` masks).
- Validating the number in Rust (libphonenumber-style parsing).
- An inline error message bound to a signal. Use the form's error handling for now.
