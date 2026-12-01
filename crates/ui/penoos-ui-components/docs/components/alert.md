# Alert

An alert is a titled message with a tone: information, success, warning, or danger. Warnings and errors interrupt the user at once, so they use `role="alert"`. Information and success wait until the user is idle, so they use `role="status"`. The stylesheet adds a tone colour, but the title should say the tone in words too, so the meaning never depends on colour.

## When to use

- For a message that the user must read before continuing: a failed save, a session that is about to expire.
- For a result that is good news but does not need an action: "Changes saved".
- Do not use an alert for a field-level validation message. Use the `error` of a [text field](text-field.md).
- Do not use an alert for a status that only describes an item. Use a [badge](badge.md).

## Example

```rust
use penoos_ui_components::{alert, AlertVariant};

let warning = alert(
    r,
    AlertVariant::Warning,
    "Session expires soon",
    "Save your work to avoid losing it.",
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `variant` | `AlertVariant` (argument to `alert`) | `Info` | The tone: `Info`, `Success`, `Warning`, or `Danger`. |
| `title` | `&str` (argument to `alert`) | required | A short heading. It is the first thing read. |
| `message` | `&str` (argument to `alert`) | required | The body text. |

## Variants

- `AlertVariant::Info`: neutral information. Role `status`.
- `AlertVariant::Success`: a completed action. Role `status`.
- `AlertVariant::Warning`: a condition that needs attention. Role `alert`.
- `AlertVariant::Danger`: a failure that needs action. Role `alert`.

The role follows the variant, so a caller never sets it by hand.

## Behavior

- **Keyboard:** not focusable. An alert does not move focus when it appears, so typing continues uninterrupted.
- **Pointer and touch:** no response to clicks or taps. An alert with an action puts a [button](button.md) next to the message.
- **Announcement:** `alert` is read as soon as it is rendered. `status` is read when the user is idle.
- **Accessibility:** the title is a `<strong>` and the message is a `<p>`, in that order, so the title is read first.
- `alert_auto_dismiss(r, timers, after, …)` runs the dismiss handler once after the delay, through the `timers` port. A click on Dismiss cancels the timer.

## Tests

Integration (`tests/components.rs`):

- `alerts_use_alert_for_problems_and_status_for_news`

Unit (`src/alert.rs`):

- `each_variant_sets_its_tone_and_keeps_title_before_message`

## Dismissible alert

`alert_dismissible(r, variant, title, message, on_dismiss)` adds a "Dismiss" button after the
message. `on_dismiss` runs on each click. The alert does not remove itself, so the caller takes it
out of the page in the handler.

Unit (`src/alert.rs`):

- `dismiss_button_runs_the_handler_after_the_message`

## Not yet

- Icons for each tone. The tone is currently carried by the text and the stylesheet.
- Actions inside the alert.
