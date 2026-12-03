# Sheet

A sheet is a panel that slides in from the left or right edge of the screen. It is a modal dialog: it has a title, a body, and an open state that the parent controls. Escape closes it.

## When to use

- Navigation or settings that need more room than a menu but should not replace the page.
- Details of a selected item, such as a record or a file, while the list stays visible behind it.

Use `dialog` for a short decision or confirmation that sits in the center of the screen.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{sheet, SheetProps, SheetSide};
use penoos_ui_view::{create_text, Slot};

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
| `resizable` | `Signal<f64>` and `Rc<dyn Pointer>` (in `resizable`) | none | Adds a resize handle on the inner edge. The sheet's width in pixels is the signal. The pointer port drives the drag. |
| `snap_points` | `&[f64]` | none | Pixel widths. A drag that ends snaps to the nearest one. |
| `backdrop` | `bool` (`.backdrop(..)`) | `false` | Adds a visual backdrop behind the open sheet. A press on it runs `on_close`. The sheet is then wrapped in a `div.penoos-dialog-layer` that holds the backdrop before the sheet. |

## Variants

| `SheetSide` | Class | Edge |
|-------------|-------|------|
| `Right` (default) | `penoos-sheet--right` | Right edge of the screen. |
| `Left` | `penoos-sheet--left` | Left edge of the screen. |

Both variants share the `penoos-sheet` class, which sets the position, width, and surface.

## Behavior

- **Keyboard:** Escape closes the sheet when it is open. Tab and Shift+Tab stay inside the sheet while it is open, and focus moves into it when it opens.
- **Resize:** the handle is a focusable `separator` with `aria-valuenow`. Left and Right arrows move it one step of 16 px, outward: on a right sheet, Left widens it. The width is the `Signal<f64>` passed to `resizable`.
- **Pointer and touch:** a press on the handle followed by a drag, through the pointer port, sets the width while the pointer moves. On release the width snaps to the nearest snap point. The handle has `touch-action: none`, so a touch drag resizes rather than scrolls the page. A press elsewhere does not start a drag. With `.backdrop(true)`, a translucent `div.penoos-backdrop` sits behind the open sheet, is `aria-hidden`, and a press on it runs `on_close`; it is visual, so the sheet's behavior is unchanged otherwise. Without it, a tap outside does not close the sheet. Put a close button in the body, or use `close_on_outside_press`.
- **Accessibility:** `role="dialog"` and `aria-modal="true"`, named by the title through `aria-labelledby`. A closed sheet has the `hidden` attribute, so it is removed from view and from the accessibility tree.
- **Classes:** `penoos-sheet` on the root, plus the side class.
- `SheetProps::close_on_outside_press(pointer)` closes the sheet on a press outside it, and focus that moves outside the open sheet returns to it. It needs an `on_close` handler.

## Tests

- `side_selects_the_left_or_right_variant`
- `is_a_modal_dialog_named_by_its_title`
- `open_state_toggles_the_hidden_attribute`
- `escape_closes_only_while_open`
- `opening_moves_focus_to_the_sheet`
- `escape_prevents_the_default_action_only_when_it_closes`
- `a_press_outside_closes_the_sheet_and_a_press_inside_does_not`
- `resize_handle_is_a_focusable_separator_that_reports_the_width`
- `arrow_keys_move_the_handle_outward_by_one_step`
- `dragging_the_handle_resizes_the_sheet_from_the_press_point`
- `release_snaps_the_width_to_the_nearest_snap_point`
- `a_press_away_from_the_handle_does_not_start_a_drag`
- `a_left_sheet_grows_when_the_drag_moves_right`
- `nearest_snap_point_wins_and_no_points_keep_the_width`
- `backdrop_is_a_hidden_sibling_before_the_sheet_and_a_press_closes_it`

Also see `dialog_and_sheet_follow_open_state` in `tests/extended.rs`.

## Not yet

None.
