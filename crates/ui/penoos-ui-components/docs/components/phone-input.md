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
use penoos_ui_reactive::Signal;
use penoos_ui_components::{phone_input, PhoneInputProps};
use penoos_ui_view::Model;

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
| `pattern` | `&str` | none | An HTML `pattern` that the value must match. Set as the `pattern` attribute. |
| `country` | `Model<String>` (`PhoneInputProps::country`) | `US` | The ISO code of the country, such as `"IR"`. Changing it masks the digits again. |
| `description` | `&str` | none | Help text, linked with `aria-describedby`. |
| `error` | `Signal<Option<String>>` (`PhoneInputProps::error`) | none | Shown under the field. On blur the number is validated, and the message, or `None`, is written here. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Removes the input from the tab order. |

## Variants

None. The input has one look; the stylesheet's `penoos-field`, `penoos-label`, `penoos-input` and
`penoos-help` classes style it. The country select uses `penoos-select`.

## Behavior

**Country and masking.** A select lists about 25 countries by name and dialing code, labelled "Country". The national digits are masked for the chosen country: a French number reads `6 12 34 56 78` and an Iranian one `912 345 6789`. Digits typed in Persian or Arabic-Indic form are converted to ASCII. Changing the country masks the digits again, and a number longer than the new mask is cut to its length.

**Validation.** `validate_phone(country_iso, digits) -> Result<(), String>` checks the number in Rust. It counts the digits against the country's mask, ignores spaces, dashes, and parentheses, and returns a message such as "Iran numbers have 10 digits." An unknown code and letters are also refused. A blank value is not validated on blur, so a required rule belongs to the form. The `pattern` attribute is still checked by the browser when the form is submitted.

**Keyboard.** The country select and the number are ordinary controls. Typing, arrow keys, and selection work as usual.

**Pointer and touch.** Tapping the field opens the phone keypad on mobile devices.

**Accessibility.** The label is bound with `for`. A description and the error are linked with `aria-describedby`, and the input gets `aria-invalid` while the error is shown. The error is a polite live region. The input keeps the native `type="tel"` semantics.

## Tests

Unit tests in `src/phone-input.rs`:

- `renders_a_labelled_tel_input_with_autocomplete`
- `pattern_is_set_on_the_input`
- `description_is_linked_with_aria_describedby`
- `typing_is_masked_for_the_country_and_writes_the_model`
- `persian_digits_are_converted_before_masking`
- `changing_the_country_masks_the_digits_again`
- `the_country_select_lists_every_country_with_its_dial_code`
- `validate_phone_checks_the_digit_count_of_the_country`
- `blur_validates_the_number_and_writes_the_message_to_the_error_signal`
- `disabled_follows_the_signal`

## Not yet

None for this component.
