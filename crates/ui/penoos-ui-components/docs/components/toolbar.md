# Toolbar

A toolbar is a row of controls, such as formatting buttons above an editor. The row is one tab stop: the arrow keys move between the controls, and Tab leaves the toolbar.

## When to use

- To group related commands that act on the same content, such as bold, italic and underline.
- When the row has more than a few controls and Tab through every one would be slow.
- Do not use a toolbar for a single button. Use a [button](button.md).
- Do not use a toolbar for a page's main navigation. Use [bottom navigation](bottom-navigation.md) or a menu.

## Example

```rust
use penoos_ui_components::toolbar;

let formatting = toolbar(r, &["Bold", "Italic", "Underline"]);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `items` | `&[&str]` (argument) | required | One button per label, in order. |

## Variants

There is one layout: a horizontal row of buttons with the class `penoos-tool`. Vertical toolbars are not available yet.

## Behavior

- **Keyboard:** only one item is in the tab order. ArrowRight and ArrowLeft move the tab stop to the next or previous item and wrap at the ends. Home and End move it to the first or last item. Focus moves to the new tab stop, and the key's default action is cancelled. Keys with Control, Alt or Meta held are ignored.
- **Roving tabindex:** the tab stop has `tabindex="0"`, and the other items have `tabindex="-1"`. Tab enters the toolbar at the tab stop and leaves it from there.
- **Pointer and touch:** a click on an item makes it the tab stop.
- **Accessibility:** the container has the `toolbar` role. Each item is a button with its label as its name.

## Related

- [Tabs](tabs.md) use the same arrow-key pattern, but they also select a panel.
- [Button](button.md) is one control on its own.

## Tests

Unit (`src/toolbar.rs`):

- `first_item_is_the_tab_stop_initially`
- `arrow_keys_move_the_tab_stop_and_wrap`
- `home_and_end_move_to_the_ends`
- `arrow_keys_move_focus_to_the_new_tab_stop`
- `home_and_end_move_focus_and_cancel_the_default`
- `click_makes_the_item_the_tab_stop`
- `modified_and_unrelated_keys_do_nothing`

## Not yet

- Actions for each item. The items take labels only, so a click does nothing except move the tab stop. A slot per item will add the actions.
- Pressed or toggled state for items, such as a bold button that is on.
- Vertical orientation with ArrowUp and ArrowDown.
- Separators and groups inside the toolbar.
- Right-to-left arrow mapping, where ArrowLeft moves to the next item.
- An accessible name for the toolbar (`aria-label`). A page with more than one toolbar needs one to tell them apart.
