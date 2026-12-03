# Switch

A switch turns a single setting on or off, and the change takes effect immediately. It is a `<button>` with `role="switch"` and `aria-checked`, bound to a `Model<bool>`. It shares its props and behavior with the [checkbox](checkbox.md), and differs only in role and look.

## When to use

- For a setting that applies as soon as it changes: notifications, dark mode, offline storage.
- Use a [checkbox](checkbox.md) when the choice is part of a form that is submitted later.
- Keep the label short and describe the on state, such as "Notifications".

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{switch, ToggleProps};
use penoos_ui_view::Model;

let notifications = Signal::new(true);
let control = switch(
    r,
    ToggleProps::new("notifications", "Notifications", Model::new(notifications))
        .description("Alerts for new messages."),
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

None. A switch has one look. The checkbox and switch share the `ToggleProps` builder.

## Behavior

- **Keyboard:** Tab moves focus to the switch. Space or Enter toggles it, because the control is a native `<button>`.
- **Pointer and touch:** a click or tap on the switch or on its label toggles it.
- **Disabled:** the control keeps its state, ignores clicks, and is skipped by Tab.
- **Accessibility:** `role="switch"` with `aria-checked`. Screen readers announce the label and the on or off state.

- **Confirm first:** for a setting that is costly to change, `ToggleProps::confirm(message, on_confirm)` shows the message with Confirm and Cancel buttons before the switch moves. Only Confirm changes the model and then calls `on_confirm`. Cancel leaves the setting as it was.
- **Saving:** `ToggleProps::saving(signal)` shows a polite status, "Saving…" while the signal is true and "Saved" after it. With `saved_after_timers(timers)` the "Saved" text clears after two seconds. Without timers it stays until the next change.

## Tests

Integration (`tests/components.rs`):

- `checkbox_and_switch_have_their_roles_and_follow_the_model`
- `the_toggle_is_named_by_its_visible_label`
- `a_disabled_toggle_ignores_clicks`

Unit (`src/toggle.rs`):

- `the_control_is_a_native_button_so_space_and_enter_toggle_it`
- `without_a_description_there_is_no_help_text_to_link`

## Not yet

None for this component.
