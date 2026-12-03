# Select

A labelled native `<select>` bound to a `Model<String>`. It shows a list of typed options, an optional placeholder, and an optional disabled state. Choosing an option writes the model, and writing the model selects the option.

## When to use

Use a select when the user picks one value from a short, fixed list and the browser's native picker is good enough (mobile pickers, keyboard, and screen readers come for free). For long or searchable lists, use [Combobox](combobox.md).

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{select, SelectOption, SelectProps};
use penoos_ui_view::Model;

let language = Signal::new(String::new());
let disabled = Signal::new(false);

select(
    r,
    SelectProps::new("lang", "Language", Model::new(language))
        .placeholder("Choose a language")
        .options(vec![
            SelectOption::new("en", "English"),
            SelectOption::new("de", "Deutsch").disabled(),
            SelectOption::new("fa", "فارسی"),
        ])
        .disabled(disabled),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (constructor) | required | The select's id. The label points at it with `for`. |
| `label` | `&str` (constructor) | required | The visible label and the accessible name. |
| `value` | `Model<String>` (constructor) | required | The selected option's value. Empty means nothing is selected. |
| `options` | `Vec<SelectOption>` | empty | The choices, in display order. |
| `placeholder` | `&str` | none | Text shown while the model is empty. It is a disabled, hidden first option. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Disables the whole select. |

`SelectOption::new(value, label)` creates an enabled option. `.disabled()` keeps it visible but not choosable.

## Variants

None. The select has one look. Size and width come from the `penoos-select` class.

## Behavior

- **Keyboard:** the native select. Arrow keys change the option, Space or Enter opens the list, and typing a letter jumps to a matching option.
- **Pointer:** click or tap opens the native picker.
- **Touch:** the platform picker opens.
- **Accessibility:** a native `<select>` labelled by a `<label for>`. The placeholder is `disabled` and `hidden`, so it is shown but cannot be chosen again. Disabled options are announced as unavailable.
- **Two-way binding:** a change writes the model. A model write updates the displayed option without moving focus.
- **Ordering:** options are appended before the model is bound, so the initial value selects the right option.
- `SelectOption::group(name)` places an option under an `<optgroup>` labelled `name`. Consecutive options with the same group share one group. Ungrouped options stay directly under the select.

## Tests

In `src/select.rs`:

- `options_are_listed_in_order_and_disabled_ones_are_marked`
- `placeholder_is_a_disabled_hidden_first_option_with_an_empty_value`
- `the_model_drives_the_selected_value_both_ways`
- `disabled_signal_toggles_the_disabled_attribute`
- `the_label_points_at_the_select`

## Not yet

- Multiple selection. Use [MultiSelect](multi-select.md).
- Custom-styled dropdown panel (the native picker is used).
- Form validation messages. Compose with the field component.
