# Checkbox

A checkbox is a two-state control for an independent yes or no choice. It is a `<button>` with `role="checkbox"` and `aria-checked`, bound to a `Model<bool>`. The state lives in the model, not in the element, so the control always matches the data.

## When to use

- For a choice that is on or off and does not affect other choices: accept terms, subscribe to a newsletter.
- For several independent options, use one checkbox per option.
- Use a [switch](switch.md) when the change takes effect immediately, such as turning a feature on.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{checkbox, ToggleProps};
use penoos_ui_view::Model;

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

The checkbox has one look. With `indeterminate` set it shows the mixed state, a dash on a filled box, and `aria-checked="mixed"`. `checkbox_group` puts several checkboxes under one shared legend.

## Behavior

- **Keyboard:** Tab moves focus to the control. Space or Enter toggles it, because the control is a native `<button>`. A disabled control is skipped by Tab.
- **Pointer and touch:** a click or tap on the control or on its label toggles it. The label is a real `<label>` bound to the control.
- **Disabled:** the `disabled` attribute is set and clicks are ignored, so a model change is the only way the state moves.
- **Accessibility:** `role="checkbox"` with `aria-checked="true"` or `"false"`. The name comes from the visible label, and the description from the help text when one is given.
- **Mixed state:** `ToggleProps::indeterminate(signal)` shows the mixed state while the signal is true. The control then reports `aria-checked="mixed"` and the `is-indeterminate` class. A click on a mixed checkbox toggles the model as usual. The parent sets the signal when its children disagree. A switch never shows the mixed state.
- **Group:** `checkbox_group(r, label, items)` builds a `fieldset` whose `legend` is the label, with one checkbox per `ToggleProps`, in order.
- **Confirm:** `ToggleProps::confirm(message, on_confirm)` makes a click show the message with Confirm and Cancel buttons. Only Confirm changes the model, and then calls `on_confirm`. Cancel hides the panel.
- **Saving:** `ToggleProps::saving(signal)` adds a polite status. It reads "Saving…" while the signal is true and "Saved" after it turns false. `saved_after_timers(timers)` hides "Saved" after two seconds through the timer port. Without timers, "Saved" stays until the next change.

## Tests

Integration (`tests/components.rs`):

- `checkbox_and_switch_have_their_roles_and_follow_the_model`
- `the_toggle_is_named_by_its_visible_label`
- `a_disabled_toggle_ignores_clicks`

Unit (`src/toggle.rs`):

- `the_control_is_a_native_button_so_space_and_enter_toggle_it`
- `without_a_description_there_is_no_help_text_to_link`
- `an_indeterminate_checkbox_reports_the_mixed_state`
- `a_switch_never_shows_the_mixed_state`
- `a_confirm_step_changes_the_setting_only_on_confirm`
- `saving_shows_a_status_and_saved_fades_after_the_timer_port_runs`
- `a_checkbox_group_shares_one_legend_across_its_checkboxes`

## Not yet

None for this component.
