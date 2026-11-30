# Checkbox

A checkbox is a two-state control for an independent yes or no choice. It is a `<button>` with `role="checkbox"` and `aria-checked`, bound to a `Model<bool>`. The state lives in the model, not in the element, so the control always matches the data.

## When to use

- For a choice that is on or off and does not affect other choices: accept terms, subscribe to a newsletter.
- For several independent options, use one checkbox per option.
- Use a [switch](switch.md) when the change takes effect immediately, such as turning a feature on.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{checkbox, ToggleProps};
use penoos_view::Model;

let subscribed = Signal::new(false);
let control = checkbox(
    r,
    ToggleProps::new("news", "Newsletter", Model::new(subscribed))
        .description("One email a month.")
        .disabled(Signal::new(false)),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `ToggleProps::new`) | required | Ties the visible label to the control. |
| `label` | `&str` (in `ToggleProps::new`) | required | The visible text and the accessible name, through `aria-labelledby`. |
| `checked` | `Model<bool>` (in `ToggleProps::new`) | required | The state. Clicks write it, and writing it updates `aria-checked`. |
| `disabled` | `Signal<bool>` | `false` | Reactive. A disabled control ignores clicks and leaves the tab order. |
| `description` | `&str` | none | Help text, linked with `aria-describedby`. |

## Variants

None. The mixed (indeterminate) state is not implemented yet. See the page's "Not yet" section.

## Behavior

- **Keyboard:** Tab moves focus to the control. Space or Enter toggles it, because the control is a native `<button>`. A disabled control is skipped by Tab.
- **Pointer and touch:** a click or tap on the control or on its label toggles it. The label is a real `<label>` bound to the control.
- **Disabled:** the `disabled` attribute is set and clicks are ignored, so a model change is the only way the state moves.
- **Accessibility:** `role="checkbox"` with `aria-checked="true"` or `"false"`. The name comes from the visible label, and the description from the help text when one is given.

## Tests

Integration (`tests/components.rs`):

- `checkbox_and_switch_have_their_roles_and_follow_the_model`
- `the_toggle_is_named_by_its_visible_label`
- `a_disabled_toggle_ignores_clicks`

Unit (`src/toggle.rs`):

- `the_control_is_a_native_button_so_space_and_enter_toggle_it`
- `without_a_description_there_is_no_help_text_to_link`

## Not yet

- The mixed (indeterminate) state, for a parent that groups children.
- A group component that shares one label across several checkboxes.
