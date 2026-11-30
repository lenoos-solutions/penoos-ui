# Dropdown Menu

A dropdown menu is a button that opens a list of actions, checkbox items, and separators. It suits a set of commands that belong to one control, such as a File or More menu. The menu follows the WAI-ARIA menu button pattern: the trigger announces `aria-expanded`, and the keyboard moves through enabled items.

## When to use

- For a group of related actions that one button opens: file operations, row actions, or a "more" menu.
- For on/off view options that users toggle several times, use a checkbox item.
- Use a navigation menu instead when the entries are links to pages.
- Use a context menu when the actions belong to a region the user right-clicks.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{dropdown_menu, DropdownMenuProps, MenuEntry, MenuItem};
use penoos_view::Model;

let saved = Signal::new(0usize);
let wrap = Model::new(Signal::new(false));
let menu = dropdown_menu(
    r,
    DropdownMenuProps::new(
        "file",
        "File",
        vec![
            MenuEntry::Item(MenuItem::new("New").on_select(move || saved.set(1))),
            MenuEntry::Item(
                MenuItem::new("Save")
                    .disabled(Signal::new(false))
                    .on_select(move || saved.set(2)),
            ),
            MenuEntry::Separator,
            MenuEntry::Item(MenuItem::new("Wrap lines").checkbox(wrap)),
        ],
    ),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `DropdownMenuProps::new`) | required | Prefixes the ids of the trigger and the menu. |
| `label` | `&str` (in `DropdownMenuProps::new`) | required | The text of the trigger, and its accessible name. |
| `entries` | `Vec<MenuEntry>` (in `DropdownMenuProps::new`) | required | The rows of the menu, in order. |
| `open` | `Model<bool>` (`.open(..)`) | closed | Binds the open state. Writing it opens or closes the menu. |

`MenuItem` builds one action:

| Method | Type | Default | Description |
|--------|------|---------|-------------|
| `MenuItem::new` | `&str` | required | The visible text of the item. |
| `.disabled` | `Signal<bool>` | `false` | Reactive. A disabled item ignores clicks and keys, and the keyboard skips it. |
| `.checkbox` | `Model<bool>` | none | Makes the item a checkbox that toggles the model when activated. |
| `.on_select` | `impl FnMut()` | none | Runs when the item is activated. Selecting any item closes the menu. |

`MenuEntry` is either `Item(MenuItem)` or `Separator`.

## Variants

The trigger uses the outline button style. The menu itself has no variants.

## Behavior

- **Keyboard:** ArrowDown and ArrowUp open the menu on its first or last enabled item. While open, ArrowDown and ArrowUp move through the enabled items and wrap. Home and End jump to the first and last enabled items. A letter moves to the next item that starts with it. Enter and Space activate the active item. Escape and Tab close the menu.
- **Pointer:** a click on the trigger toggles the menu. A click on an enabled item activates it. A click on a disabled item does nothing.
- **Touch:** a tap produces a click, so the same rules apply.
- **Enter and Space:** the browser also sends a click to the trigger for these keys. The component drops that click, so activating an item does not reopen the menu.
- **Accessibility:** the trigger has `aria-haspopup="menu"`, `aria-expanded`, and `aria-controls`. The menu is `role="menu"` and names itself with the trigger. Items are `menuitem`, checkbox items are `menuitemcheckbox` with `aria-checked`, and separators are `role="separator"`. The keyboard moves DOM focus to the active item, and focus returns to the trigger when the menu closes. Disabled items carry `aria-disabled`.

## Tests

Unit (`src/dropdown-menu.rs`):

- `trigger_toggles_menu_and_reports_expanded`
- `arrow_keys_open_and_move_over_enabled_items`
- `enter_selects_active_item_and_click_after_key_does_not_reopen`
- `escape_and_tab_close_the_menu`
- `letter_moves_to_next_matching_item`
- `clicking_enabled_item_selects_and_disabled_item_is_ignored`
- `checkbox_item_toggles_its_model_and_reports_checked`
- `disabled_signal_updates_aria_disabled`
- `separator_is_a_separator_row_and_is_skipped_by_keys`
- `bound_open_model_controls_visibility`
- `keyboard_opening_focuses_first_item_and_arrows_move_focus`
- `enter_on_closed_trigger_opens_at_first_item_and_drops_its_click`
- `escape_returns_focus_to_trigger`
- `enter_on_active_item_runs_it_and_returns_focus_to_trigger`
- `keys_the_menu_owns_are_default_prevented_and_tab_is_not`

## Not yet

- Moving focus back to the trigger when the menu closes by a click outside it. That needs a document-level listener.
- Closing on a click outside the menu. It needs a document-level listener.
- Radio items and nested submenus.
- Positioning the panel against the viewport edges. Placement is left to CSS.
