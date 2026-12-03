# Dialog

A dialog is a modal window that asks the user for a decision or shows information that needs attention before the page continues. It has a title, a body, and an open state that the parent controls. Escape closes it.

## When to use

- Confirming a destructive action, such as deleting a file.
- A short form or detail view that must be finished or dismissed before the user continues.

Use `sheet` for a longer panel attached to a screen edge, and `alert` for an inline message.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{dialog, DialogProps};
use penoos_ui_view::{create_text, Slot};

let open = Signal::new(false);
let body = Slot::new(|r| create_text(r, "This cannot be undone."));

let props = DialogProps::new("delete", "Delete file?", open)
    .on_close(move || open.set(false));
let node = dialog(&renderer, props, &body);
```

The parent opens the dialog by setting `open` to `true`. The dialog is hidden while `open` is `false`.

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `new`) | required | Prefix for the title's `id`, which the dialog uses for `aria-labelledby`. |
| `title` | `&str` (in `new`) | required | The visible heading and the accessible name. |
| `open` | `Signal<bool>` (in `new`) | required | Reactive. `true` shows the dialog. `false` hides it with `aria-hidden="true"`. |
| `on_close` | `impl FnMut()` | none | Runs when Escape is pressed while the dialog is open. Set `open` to `false` in the handler. |
| `stack` | `DialogStack` (`.stack(..)`) | none | Joins the dialog to a stack shared with the dialogs that can open it. Escape then closes only the innermost dialog of the stack. |
| `backdrop` | `bool` (`.backdrop(..)`) | `false` | Adds a visual backdrop behind the dialog while it is open. A press on it runs `on_close`. The dialog is then wrapped in a `div.penoos-dialog-layer` that holds the backdrop before the dialog. |
| body | `&Slot<R>` (passed to `dialog`) | empty | The content below the title, such as text, a form, or buttons. |

## Variants

The component has one look. The open state adds the `is-open` class. The dialog is centered by the page's stylesheet.

## Behavior

- **Keyboard:** Escape closes the dialog when it is open. Tab moves between the controls in the body. Tab on the last control goes to the first, and Shift+Tab on the first goes to the last, so focus stays in the dialog. Opening moves focus to the dialog, and closing returns focus to the element that had it before. The trap works while focus is inside the dialog; see below.
- **Pointer and touch:** with `.backdrop(true)`, a translucent `div.penoos-backdrop` covers the page behind the open dialog, and a press on it runs `on_close`. It is `aria-hidden` and sits before the dialog as a sibling, so it is not part of the dialog's behavior or its accessible name. Without a backdrop, a tap outside does not close the dialog unless `close_on_outside_press(pointer)` is set. That uses the `Pointer` port (`penoos_ui_platform`), and it needs an `on_close` handler, which should set `open` to false. A press on the dialog or any of its content keeps it open. A press outside it closes it only while it is open. Put a close button in the body for other ways to close.
- **Accessibility:** `role="dialog"` and `aria-modal="true"`, named by the title through `aria-labelledby`. A closed dialog is `aria-hidden="true"`, so it is removed from the accessibility tree.
- **Classes:** `penoos-dialog` on the root, `is-open` while open.
- With `close_on_outside_press(pointer)`, focus that moves outside the open dialog returns to the dialog, so keyboard users stay inside it.
- **Stacked dialogs:** dialogs that share a `DialogStack` form a stack in the order they open. Escape closes only the innermost open dialog, and the dialogs below it stay open. Closing a dialog returns focus to the control that opened it, which may be in the dialog below.

## Tests

- `is_a_modal_dialog_named_by_its_title`
- `open_state_drives_visibility_and_the_is_open_class`
- `escape_while_open_calls_on_close`
- `escape_while_closed_does_nothing`
- `a_press_outside_closes_the_dialog_and_a_press_inside_does_not`
- `tab_from_the_last_control_wraps_to_the_first`
- `shift_tab_from_the_first_control_wraps_to_the_last`
- `tab_between_controls_is_left_to_the_browser`
- `closing_returns_focus_to_the_trigger`
- `escape_closes_only_the_innermost_dialog_of_a_stack`
- `closing_a_dialog_opened_from_another_returns_focus_through_the_stack`
- `backdrop_is_a_hidden_sibling_before_the_dialog_and_a_press_closes_it`

Browser (`tests/browser.rs`):

- `tab_on_the_last_control_of_a_dialog_wraps_to_the_first_in_a_real_dom`

Also see `dialog_and_sheet_follow_open_state` in `tests/extended.rs`.

## Not yet

None.
