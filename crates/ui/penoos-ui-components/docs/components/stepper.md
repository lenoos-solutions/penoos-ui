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

## Variants

The states are the variants. Each step has one of them:

- **Completed:** the step is before `active`. Its marker is a check mark, and its class is `is-completed`.
- **Current:** the step is `active`. It has `aria-current="step"`, and its class is `is-active`.
- **Upcoming:** the step is after `active`. Its marker is its number, and its class is `is-upcoming`.

## Behavior

- **Keyboard:** nothing to focus. The stepper is a display of progress. The wizard that rebuilds it decides what the user can do.
- **Pointer and touch:** nothing responds to a click or tap.
- **State text:** each step shows "Completed", "Current" or "Upcoming" as text, so the state is clear without colour.
- **Accessibility:** an ordered list. The current step has `aria-current="step"`. The marker is hidden from assistive technology, which reads the label and the state text.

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

Integration (`tests/catalog2.rs`):

- `slider_stepper_and_toggle_group_expose_state`

## Not yet

- A clickable stepper that lets the user return to a completed step.
- Vertical layout.
- Per-step errors, such as a step that failed validation.
- A reactive `active`. Today the caller builds the stepper again when the step changes.
