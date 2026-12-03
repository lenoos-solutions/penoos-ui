# Toast

A toast is a short message that appears after an action, such as "Saved" or "Upload failed", and that the user can dismiss. Its region is a live region, so assistive technology announces the message without moving focus.

## When to use

- To confirm that an action finished: "Saved", "Message sent".
- To report a failure that does not block the user: "Could not reach the server, retrying".
- Do not use a toast for a message that needs an answer. Use a [dialog](dialog.md).
- Do not use a toast for a message that must stay on the page. Use an [alert](alert.md).

## Example

```rust
use penoos_ui_reactive::Signal;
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
| `action` | `&str`, `FnMut()` (`ToastProps::action`) | none | An action button, such as "Undo", before the Dismiss button. |
| `swipe_to_dismiss` | `Rc<dyn Pointer>` (`ToastProps::swipe_to_dismiss`) | none | A drag of 80 px or more across the toast runs `on_dismiss`. It needs an `on_dismiss` handler. |

`toast_region(r, ToastRegionProps::new(label), &toasts)` wraps the toasts in a `role="region"` landmark. Its `shortcut(keyboard)` and `shortcut_key(key)` builders set the key that moves focus into it. The key defaults to F6.

## Variants

`ToastTone`:

- `Info`: neutral, for information. Role `status`.
- `Success`: for a finished action. Role `status`.
- `Warning`: for a risk the user should know about. Role `alert`.
- `Danger`: for a failure. Role `alert`.

`Warning` and `Danger` use `role="alert"`, which interrupts the screen reader. `Info` and `Success` use `role="status"`, which waits for a pause.

## Behavior

- **Keyboard:** the action and Dismiss buttons are in the tab order when they are shown. Pressing Enter or Space on one runs its handler.
- **Focus:** a toast never moves focus on its own. The user reaches it with Tab when it is shown.
- **Region shortcut:** with `shortcut(keyboard)`, pressing F6 (or `shortcut_key`) moves focus to the region, through the `Keyboard` port. The key must be pressed without Control, Alt, or Meta. Some browsers use F6 for the address bar, and the port cannot cancel that, so a host may choose another key with `shortcut_key`.
- **Auto-dismiss:** `auto_dismiss(timers, after)` runs `on_dismiss` after the delay. The timer comes from the `Timers` port (`penoos_ui_platform`), so tests use `FakeTimers`. Hiding the toast cancels the pending call, and showing it again starts a new delay. Auto-dismiss needs an `on_dismiss` handler, which should set `visible` to false.
- **Swipe:** `swipe_to_dismiss(pointer)` starts a drag on a press on the toast, through the `Pointer` port. The toast follows the pointer with a horizontal transform. A release 80 px or more from the press runs `on_dismiss`. A shorter drag springs back, with a short transition that `prefers-reduced-motion` turns off.
- **Pointer:** a click or tap on Dismiss or on the action runs its handler.
- **Visibility:** the `visible` signal adds or removes the `hidden` attribute. Hiding the toast removes it from the accessibility tree.
- **Accessibility:** the Dismiss button is named "Dismiss". Its icon is drawn by the stylesheet, so the name is the only text. The region exists in the page before the message changes, so its content is announced when it appears. The toast region is a named landmark that the shortcut focuses.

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
- `action_button_runs_its_handler_before_the_dismiss_button`
- `a_swipe_of_at_least_80_pixels_dismisses_the_toast`
- `a_short_drag_springs_back_without_dismissing`
- `a_drag_that_did_not_start_on_the_toast_is_ignored`
- `region_is_a_named_landmark_that_holds_the_toasts`
- `f6_moves_focus_into_the_region_and_other_keys_do_not`
- `the_shortcut_key_can_be_changed_and_modified_presses_are_ignored`

Integration (`tests/extended.rs`):

- `tooltip_popover_and_toast_have_semantic_text`

## Not yet

None.
