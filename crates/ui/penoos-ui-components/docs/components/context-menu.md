# Context Menu

A context menu opens a list of actions for a region when the user right-clicks it or presses the ContextMenu key. Use it for actions that apply to the content under the pointer, such as a canvas, a list row, or a file tile. The keyboard and item behavior match the dropdown menu.

## When to use

- For actions on a specific object or region: copy and paste on a canvas, rename or delete on a list row.
- When the same actions are also available elsewhere, add them to a dropdown menu too. Pointer-only menus are hard to reach by keyboard.
- Do not use it for the main navigation or for actions that need a visible button.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{context_menu, ContextMenuProps, MenuEntry, MenuItem};
use penoos_view::{create_text, Slot};

let copied = Signal::new(false);
let trigger = Slot::new(|r| create_text(r, "Canvas"));
let menu = context_menu(
    r,
    ContextMenuProps::new(
        "canvas",
        "Canvas actions",
        vec![
            MenuEntry::Item(MenuItem::new("Copy").on_select(move || copied.set(true))),
            MenuEntry::Separator,
            MenuEntry::Item(MenuItem::new("Paste")),
        ],
    ),
    &trigger,
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `ContextMenuProps::new`) | required | Prefixes the id of the menu. |
| `label` | `&str` (in `ContextMenuProps::new`) | required | The accessible name of the menu. |
| `entries` | `Vec<MenuEntry>` (in `ContextMenuProps::new`) | required | The rows of the menu, in order. |
| `open` | `Model<bool>` (`.open(..)`) | closed | Binds the open state. |
| `trigger` | `&Slot<R>` (third argument) | empty | The region the menu belongs to. Its content is rendered inside the region. |

`MenuEntry`, `MenuItem`, and their methods (`disabled`, `checkbox`, `on_select`) work as in [dropdown menu](dropdown-menu.md).

## Variants

None. The menu has one look, which the stylesheet sets with the `penoos-menu` classes.

## Behavior

- **Keyboard:** the ContextMenu key and Shift+F10 open the menu. Arrow keys do not open it, so they keep their normal use in the region. While open, ArrowDown and ArrowUp move through the enabled items and wrap. Home and End jump to the ends. A letter jumps to a matching item. Enter and Space activate the active item. Escape and Tab close the menu.
- **Pointer:** a right-click on the region opens the menu. The browser's own context menu is suppressed (`prevent_default`).
- **Touch:** a long press produces a `contextmenu` event on most browsers, so the menu opens the same way.
- **Accessibility:** the menu is `role="menu"` with the given `label` as its name. Items are `menuitem`, checkbox items are `menuitemcheckbox` with `aria-checked`, and separators are `role="separator"`. The keyboard moves DOM focus to the active item, and Escape returns focus to the region.
- **Placement:** the panel is positioned by CSS next to the region. It does not follow the pointer.

## Tests

Unit (`src/context-menu.rs`):

- `right_click_opens_menu_and_suppresses_browser_menu`
- `context_menu_key_and_shift_f10_open_but_arrows_do_not`
- `arrows_move_over_items_and_enter_selects_then_closes`
- `menu_is_named_and_region_keeps_trigger_content`

## Not yet

- Positioning the menu at the pointer coordinates. The renderer does not pass event coordinates to listeners.
- Closing on a click outside the region. It needs a document-level listener.
- Focusing the first item on a pointer open. APG moves focus only for keyboard opens, which is the current behavior.
- Radio items and submenus.
