# Stepper

A stepper shows progress through an ordered list of steps, such as a checkout or a setup wizard. Each step is completed, current, or upcoming. The steps are shown in order, and the state of each one is visible without colour.

## When to use

- To show where the user is in a process that has a fixed order.
- To show what is done and what is left, such as "Account, Address, Payment, Review".
- Do not use a stepper for views the user can visit in any order. Use [tabs](tabs.md).
- Do not use a stepper for a long list of results. Use [pagination](pagination.md).

## Example

```rust
use penoos_ui_components::stepper;

// Step 2 of 4 is current: step 1 is completed, steps 3 and 4 are upcoming.
let progress = stepper(r, &["Account", "Address", "Payment", "Review"], 1);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `steps` | `&[&str]` (argument) | required | The step labels, in order. |
| `active` | `usize` (argument) | required | The index of the current step, from 0. Earlier steps are completed and later steps are upcoming. An index past the last step marks every step completed. |
| `stepper_reactive` | `Signal<usize>` (argument) | required | The same stepper, with `active` as a signal. Changing it updates the steps in place: their classes, `aria-current`, markers, and state text. The steps are not rebuilt. |
| `StepperProps` | `StepperProps::new(steps, active)`, used with `stepper_with(r, props)` | none | The builder for the options below. |
| `.clickable(on_select)` | `Fn(usize)` | off | Makes each step a button. A completed step calls `on_select` with its index. Upcoming steps are disabled buttons. |
| `.vertical()` | flag | off | Stacks the steps in a column, with the class `penoos-stepper--vertical`. |
| `.error(index, message)` | `usize` and `&str` | none | Marks step `index` with `aria-invalid="true"` and shows `message` under its label. |

## Variants

The states are the variants. Each step has one of them:

- **Completed:** the step is before `active`. Its marker is a check mark, and its class is `is-completed`.
- **Current:** the step is `active`. It has `aria-current="step"`, and its class is `is-active`.
- **Upcoming:** the step is after `active`. Its marker is its number, and its class is `is-upcoming`.

## Behavior

- **Keyboard:** completed steps are buttons only when `.clickable` is set. Then they take Tab and Enter or Space selects them. Without it there is nothing to focus. The wizard that rebuilds the stepper, or handles `on_select`, decides what the user can do.
- **Pointer and touch:** with `.clickable`, a click or tap on a completed step calls `on_select`. Other steps ignore it.
- **State text:** each step shows "Completed", "Current" or "Upcoming" as text, so the state is clear without colour.
- **Accessibility:** an ordered list. The current step has `aria-current="step"`. The marker is hidden from assistive technology, which reads the label and the state text. A step with an error has `aria-invalid="true"`, and its message is read after the state text.
- **Errors:** `.error(index, message)` is static. Set it when the stepper is built.

## Related

- [Tabs](tabs.md) for views the user can visit in any order.
- [Progress](progress.md) for a single amount of work done, without steps.

## Tests

Unit (`src/stepper.rs`):

- `steps_before_active_are_completed_and_after_are_upcoming`
- `only_the_active_step_is_the_current_step`
- `state_text_names_each_step_state`
- `completed_steps_show_a_check_mark_and_others_their_number`
- `index_past_the_last_step_completes_every_step`
- `clickable_completed_steps_select_and_upcoming_steps_are_disabled`
- `error_marks_the_step_invalid_and_shows_the_message`
- `reactive_stepper_updates_states_in_place`
- `vertical_stepper_has_its_own_class`

Integration (`tests/catalog2.rs`):

- `slider_stepper_and_toggle_group_expose_state`

## Not yet

None.
