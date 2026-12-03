# Popover

A popover is a panel of rich content that opens from a trigger and stays open until the user closes it. Use it for a short form, a set of filters, or a preview that needs more room than a tooltip. The trigger and the panel are both slots, so any content can be used.

## When to use

- For content that the user reads or interacts with, such as a form, a color picker, or filter controls.
- For a single short hint, use a [tooltip](tooltip.md).
- For a list of actions, use a [dropdown menu](dropdown-menu.md), which handles arrow-key navigation.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::popover;
use penoos_ui_view::{create_text, Slot};

let open = Signal::new(false);
let trigger = Slot::new(|r| create_text(r, "Filters"));
let body = Slot::new(|r| create_text(r, "Status: open"));
let filters = popover(r, open, &trigger, &body);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `open` | `Signal<bool>` | required | The open state. The trigger writes it, and so does Escape. Read it to react to changes. |
| `trigger` | `&Slot<R>` | empty | The element that opens the popover. It gets the click handler and the ARIA state. |
| `body` | `&Slot<R>` | empty | The content of the panel. |

## Variants

None.

## Behavior

- **Keyboard:** Enter and Space on the trigger open and close it, because they send a click to the trigger. Escape closes the panel from anywhere inside the popover. Tab moves through the trigger and the content.
- **Pointer:** a click on the trigger toggles the panel. The panel stays where the CSS places it, next to the trigger.
- **Touch:** a tap produces a click, so the same rules apply.
- **Accessibility:** the trigger carries `aria-haspopup="dialog"` and `aria-expanded`. The panel is `role="dialog"`. A closed panel is `hidden`. The panel is not modal, so focus is not trapped.
- `popover_closing_outside(r, open, trigger, body, pointer)` closes the popover on a press outside it or a focus move outside it, through the `pointer` port.
- `popover_modal(r, open, trigger, body, pointer)` is the modal variant. Its panel is `aria-modal="true"` and takes focus when it opens. Tab and Shift+Tab stay inside the panel, and focus that moves to the page outside returns to it, through the `pointer` port. Closing returns focus to the trigger.

## Tests

Unit (`src/popover.rs`):

- `panel_is_a_dialog_and_follows_the_open_signal`
- `trigger_click_toggles_and_reports_expanded`
- `escape_closes_from_inside_the_popover_and_returns_focus_to_the_trigger`
- `modal_panel_is_a_modal_dialog_that_takes_focus_when_opened`
- `tab_from_the_last_button_wraps_to_the_first`
- `focus_that_leaves_the_open_modal_returns_to_its_panel`
- `closing_the_modal_returns_focus_to_the_trigger`

Integration (`tests/extended.rs`):

- `tooltip_popover_and_toast_have_semantic_text`

## Not yet

- Moving focus into the panel when it opens by a click. Only ArrowDown moves focus to the first link.
- Placement against the trigger with collision handling. Placement is left to CSS.
