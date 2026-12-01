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
| `items` | `&[&str]` (argument of `toolbar`) | required | One button per label, in order. |
| `ToolbarItem::new(label)` | constructor | required | An item whose label is its name. Builder methods: `.on_activate(f)` and `.pressed(signal)`. |
| `ToolbarProps` | `ToolbarProps::new(items)`, used with `toolbar_with(r, props)` | none | The builder for the options below. |
| `.separator()` | flag | none | Adds a `role="separator"` at this point. The arrow keys skip it. |
| `.group(label, items)` | `&str` and `Vec<ToolbarItem>` | none | Adds a `role="group"` named `label` that holds the items. They stay in the arrow order. |
| `.label(text)` | `&str` | none | The toolbar's accessible name, set as `aria-label`. |
| `.vertical()` | flag | off | Stacks the items in a column. ArrowUp and ArrowDown then move between them. |
| `.rtl(on)` | `bool` | `false` | Mirrors the horizontal arrows, so ArrowLeft moves to the next item. |
| `.on_activate(f)` (item) | `FnMut()` | none | Runs on a click, or on Enter or Space when the item is focused. |
| `.pressed(signal)` (item) | `Signal<bool>` | none | Sets `aria-pressed` to `true` or `false` as the signal changes. |

## Variants

The default is a horizontal row of buttons with the class `penoos-tool`. `.vertical()` stacks them in a column, with `aria-orientation="vertical"` on the toolbar.

## Behavior

- **Keyboard:** only one item is in the tab order. ArrowRight and ArrowLeft move the tab stop to the next or previous item and wrap at the ends. Home and End move it to the first or last item. Focus moves to the new tab stop, and the key's default action is cancelled. Keys with Control, Alt or Meta held are ignored.
- **Roving tabindex:** the tab stop has `tabindex="0"`, and the other items have `tabindex="-1"`. Tab enters the toolbar at the tab stop and leaves it from there.
- **Pointer and touch:** a click on an item makes it the tab stop, and runs its `on_activate` action.
- **Activation:** an item with `on_activate` runs it on Enter or Space too. Those keys are default-prevented, so a native button does not run the action twice.
- **Pressed state:** an item with `.pressed(signal)` has `aria-pressed`, which follows the signal in both directions.
- **Vertical and right-to-left:** with `.vertical()`, ArrowUp and ArrowDown move between items and the horizontal arrows do nothing. With `.rtl(true)`, ArrowLeft moves to the next item.
- **Separators and groups:** a separator is a `role="separator"` that the arrow keys skip. A group is a `role="group"`, named by its label, and its items are part of the same arrow order.
- **Accessible name:** `.label(text)` sets `aria-label`. Give one to each toolbar when a page has more than one.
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
- `click_and_enter_or_space_run_the_item_action`
- `pressed_signal_sets_aria_pressed`
- `separators_are_skipped_by_arrows_and_groups_are_named`
- `label_names_the_toolbar`
- `vertical_toolbar_moves_with_up_and_down`
- `rtl_toolbar_maps_left_to_the_next_item`

## Not yet

None.
