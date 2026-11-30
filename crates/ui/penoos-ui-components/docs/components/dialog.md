# Dialog

A dialog is a modal window that asks the user for a decision or shows information that needs attention before the page continues. It has a title, a body, and an open state that the parent controls. Escape closes it.

## When to use

- Confirming a destructive action, such as deleting a file.
- A short form or detail view that must be finished or dismissed before the user continues.

Use `sheet` for a longer panel attached to a screen edge, and `alert` for an inline message.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{dialog, DialogProps};
use penoos_view::{create_text, Slot};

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
| body | `&Slot<R>` (passed to `dialog`) | empty | The content below the title, such as text, a form, or buttons. |

## Variants

The component has one look. The open state adds the `is-open` class. The dialog is centered by the page's stylesheet.

## Behavior

- **Keyboard:** Escape closes the dialog when it is open. Tab moves between the controls in the body. The focus trap is not built in yet, see below.
- **Pointer and touch:** the component has no backdrop, so a tap outside does not close it. Put a close button in the body.
- **Accessibility:** `role="dialog"` and `aria-modal="true"`, named by the title through `aria-labelledby`. A closed dialog is `aria-hidden="true"`, so it is removed from the accessibility tree.
- **Classes:** `penoos-dialog` on the root, `is-open` while open.

## Tests

- `is_a_modal_dialog_named_by_its_title`
- `open_state_drives_visibility_and_the_is_open_class`
- `escape_while_open_calls_on_close`
- `escape_while_closed_does_nothing`

Also see `dialog_and_sheet_follow_open_state` in `tests/extended.rs`.

## Not yet

- Focus moves into the dialog when it opens, and stays inside it (a focus trap). This needs the platform focus API.
- Focus returns to the trigger when the dialog closes. This needs the platform focus API.
- A backdrop, and closing on an outside click.
- Stacked dialogs.
