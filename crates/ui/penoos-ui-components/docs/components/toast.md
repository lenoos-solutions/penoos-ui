# Toast

A toast is a short message that appears after an action, such as "Saved" or "Upload failed", and that the user can dismiss. Its region is a live region, so assistive technology announces the message without moving focus.

## When to use

- To confirm that an action finished: "Saved", "Message sent".
- To report a failure that does not block the user: "Could not reach the server, retrying".
- Do not use a toast for a message that needs an answer. Use a [dialog](dialog.md).
- Do not use a toast for a message that must stay on the page. Use an [alert](alert.md).

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{toast, ToastProps, ToastTone};

let visible = Signal::new(true);
let message = toast(
    r,
    ToastProps::new(ToastTone::Success, "Your changes are saved")
        .title("Saved")
        .visible(visible)
        .on_dismiss(move || visible.set(false)),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `tone` | `ToastTone` (argument to `ToastProps::new`) | required | `Info`, `Success`, `Warning`, or `Danger`. It sets the role and the color. |
| `message` | `&str` (argument to `ToastProps::new`) | required | The text of the message. |
| `title` | `&str` (`ToastProps::title`) | none | A bold line above the message. |
| `visible` | `Signal<bool>` (`ToastProps::visible`) | `true` | Reactive. When `false`, the toast has the `hidden` attribute and is not shown. |
| `on_dismiss` | `FnMut()` (`ToastProps::on_dismiss`) | none | Runs when the Dismiss button is pressed. The button appears only when this is set. |

## Variants

`ToastTone`:

- `Info`: neutral, for information. Role `status`.
- `Success`: for a finished action. Role `status`.
- `Warning`: for a risk the user should know about. Role `alert`.
- `Danger`: for a failure. Role `alert`.

`Warning` and `Danger` use `role="alert"`, which interrupts the screen reader. `Info` and `Success` use `role="status"`, which waits for a pause.

## Behavior

- **Keyboard:** the Dismiss button is in the tab order when it is shown. Pressing Enter or Space on it runs `on_dismiss`.
- **Focus:** a toast never moves focus. The user reaches it with Tab when it is shown.
- **Auto-dismiss:** `auto_dismiss(timers, after)` runs `on_dismiss` after the delay. The timer comes from the `Timers` port (`penoos_platform`), so tests use `FakeTimers`. Hiding the toast cancels the pending call, and showing it again starts a new delay. Auto-dismiss needs an `on_dismiss` handler, which should set `visible` to false.
- **Pointer and touch:** a click or tap on Dismiss runs `on_dismiss`.
- **Visibility:** the `visible` signal adds or removes the `hidden` attribute. Hiding the toast removes it from the accessibility tree.
- **Timing:** a toast does not hide itself after a delay. The framework has no timers yet, so the parent sets `visible` to `false`, for example from its own timer.
- **Accessibility:** the Dismiss button is named "Dismiss". Its icon is drawn by the stylesheet, so the name is the only text. The region exists in the page before the message changes, so its content is announced when it appears.

## Related

- [Alert](alert.md) is for a message that stays on the page.
- [Marquee](marquee.md) is for a repeating notice in a banner.

## Tests

Unit (`src/toast.rs`):

- `danger_and_warning_interrupt_as_alerts_and_the_rest_are_status`
- `tone_selects_its_class`
- `title_comes_before_the_message_only_when_set`
- `dismiss_button_appears_only_with_a_handler_and_runs_it`
- `visibility_signal_hides_and_shows_the_toast`
- `auto_dismiss_runs_the_handler_after_the_delay`
- `hiding_cancels_the_pending_dismissal_and_showing_restarts_it`

Integration (`tests/extended.rs`):

- `tooltip_popover_and_toast_have_semantic_text`

## Not yet

- Stacking several toasts in a viewport region, with a keyboard shortcut to jump to it.
- Swipe to dismiss on touch screens.
- Action buttons, such as "Undo", inside the toast.
