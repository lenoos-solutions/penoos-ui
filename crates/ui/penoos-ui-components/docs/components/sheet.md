# Sheet

A sheet is a panel that slides in from the left or right edge of the screen. It is a modal dialog: it has a title, a body, and an open state that the parent controls. Escape closes it.

## When to use

- Navigation or settings that need more room than a menu but should not replace the page.
- Details of a selected item, such as a record or a file, while the list stays visible behind it.

Use `dialog` for a short decision or confirmation that sits in the center of the screen.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{sheet, SheetProps, SheetSide};
use penoos_view::{create_text, Slot};

let open = Signal::new(false);
let body = Slot::new(|r| create_text(r, "Invoice details"));

let props = SheetProps::new("details", "Details", open)
    .side(SheetSide::Left)
    .on_close(move || open.set(false));
let node = sheet(&renderer, props, &body);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `new`) | required | Prefix for the title's `id`, which the sheet uses for `aria-labelledby`. |
| `title` | `&str` (in `new`) | required | The visible heading and the accessible name. |
| `open` | `Signal<bool>` (in `new`) | required | Reactive. `true` shows the sheet. `false` hides it with the `hidden` attribute. |
| `side` | `SheetSide` | `Right` | The screen edge the sheet is attached to. |
| `on_close` | `impl FnMut()` | none | Runs when Escape is pressed while the sheet is open. Set `open` to `false` in the handler. |
| body | `&Slot<R>` (passed to `sheet`) | empty | The content below the title. |

## Variants

| `SheetSide` | Class | Edge |
|-------------|-------|------|
| `Right` (default) | `penoos-sheet--right` | Right edge of the screen. |
| `Left` | `penoos-sheet--left` | Left edge of the screen. |

Both variants share the `penoos-sheet` class, which sets the position, width, and surface.

## Behavior

- **Keyboard:** Escape closes the sheet when it is open. Tab moves between the controls in the body. The focus trap is not built in yet, see below.
- **Pointer and touch:** the component has no backdrop, so a tap outside does not close it. Put a close button in the body.
- **Accessibility:** `role="dialog"` and `aria-modal="true"`, named by the title through `aria-labelledby`. A closed sheet has the `hidden` attribute, so it is removed from view and from the accessibility tree.
- **Classes:** `penoos-sheet` on the root, plus the side class.
- `SheetProps::close_on_outside_press(pointer)` closes the sheet on a press outside it, and focus that moves outside the open sheet returns to it. It needs an `on_close` handler.

## Tests

- `side_selects_the_left_or_right_variant`
- `is_a_modal_dialog_named_by_its_title`
- `open_state_toggles_the_hidden_attribute`
- `escape_closes_only_while_open`

Also see `dialog_and_sheet_follow_open_state` in `tests/extended.rs`.

## Not yet

- A backdrop. It is a visual layer, so it belongs in the stylesheet, and the outside press closes the sheet without it.
- Resizable sheets and snap points for touch.
