# Tooltip

A tooltip is a short text that appears when the pointer or the keyboard reaches the element it describes. Use it to explain an icon-only control or to add a hint. The text is always in the document and linked to the trigger with `aria-describedby`, so assistive technology reads it whether or not it is visible.

## When to use

- To name an icon-only button, where the tooltip supplements a real label (use `aria-label` for the name itself).
- Put text that every user must read in the page itself. A tooltip is supplementary, and touch users may never see it.
- For a short hint, such as the keyboard shortcut of an action.
- Do not put essential information, interactive content, or links in a tooltip. Use a [popover](popover.md) for those.

## Example

```rust
use penoos_ui_components::tooltip;
use penoos_ui_view::{create_text, Slot};

let trigger = Slot::new(|r| create_text(r, "Undo"));
let hint = tooltip(r, "Undo the last change", &trigger);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `text` | `&str` | required | The tooltip text. Its id is derived from the text, so give each tooltip its own text. |
| `trigger` | `&Slot<R>` | empty | The element the tooltip describes. The trigger gets `aria-describedby`. An empty slot renders only the tooltip. |

## Variants

None.

## Behavior

- **Keyboard:** focus entering the tooltip's trigger shows it, so keyboard users get the same hint. Focus leaving hides it. Escape hides an open tooltip.
- **Pointer:** the tooltip shows when the pointer enters the trigger and hides when it leaves. It does not follow the pointer.
- **Touch:** a touch that enters the trigger shows the tooltip, and leaving hides it. Tap-to-toggle and hold-to-show are not supported yet.
- **Accessibility:** the text is `role="tooltip"` and stays in the document while hidden. The trigger carries `aria-describedby` that names it.
- `tooltip_with_delays(r, text, trigger, timers, show_after, hide_after)` waits before it shows and before it hides, through the `timers` port. Leaving the trigger before the show delay cancels the show.

## Tests

Unit (`src/tooltip.rs`):

- `tip_is_described_by_the_trigger_and_hidden_until_hovered`
- `focus_shows_and_blur_hides`
- `escape_dismisses_an_open_tooltip`
- `root_keeps_the_tooltip_class_and_the_id_follows_the_text`

Integration (`tests/extended.rs`):

- `tooltip_popover_and_toast_have_semantic_text`

## Not yet

- Placement sides (top, bottom, left, right) and collision handling. Placement is left to CSS.
- Touch-specific interaction, such as tap to toggle or long press to show.
- Unique ids for tooltips that share the same text. Use different text, or wait for an explicit id prop.
