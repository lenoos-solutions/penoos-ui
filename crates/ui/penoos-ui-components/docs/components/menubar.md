# Menubar

A menu bar is a horizontal row of top-level items. Each item opens its own menu of actions, and only one menu is open at a time. Use it for the application menu of a desktop-style tool, such as File, Edit, and View. It follows the WAI-ARIA menubar pattern.

## When to use

- For a fixed set of application-wide command groups that users scan by name.
- For a single menu of actions attached to one control, use a [dropdown menu](dropdown-menu.md).
- For site navigation with links, use a [navigation menu](navigation-menu.md).

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{menubar, MenubarMenu, MenubarProps, MenuEntry, MenuItem};

let last = Signal::new(String::new());
let bar = menubar(
    r,
    MenubarProps::new(
        "main",
        vec![
            MenubarMenu::new(
                "File",
                vec![
                    MenuEntry::Item(MenuItem::new("New").on_select(move || last.set("new".into()))),
                    MenuEntry::Item(MenuItem::new("Save").on_select(move || last.set("save".into()))),
                ],
            ),
            MenubarMenu::new(
                "View",
                vec![MenuEntry::Item(MenuItem::new("Zoom in"))],
            ),
        ],
    ),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `MenubarProps::new`) | required | Prefixes the ids of the top-level items and the menus. |
| `menus` | `Vec<MenubarMenu>` (in `MenubarProps::new`) | required | The top-level items, in order. |

`MenubarMenu::new(label, entries)` builds one top-level item. Its `label` is the visible text of the item, and `entries` is the menu it opens. Each entry is a `MenuEntry`: an action, a checkbox item, or a separator. See [dropdown menu](dropdown-menu.md) for `MenuItem`.

## Variants

None. Top-level items use the ghost button style.

## Behavior

- **Keyboard:** ArrowRight and ArrowLeft move between the top-level items and wrap. When a menu is open, they open the neighboring menu. ArrowDown and ArrowUp open the current menu. Inside an open menu, ArrowDown and ArrowUp move through the enabled items, Home and End jump to the ends, a letter jumps to a matching item, Enter and Space activate the active item, and Escape and Tab close the menu.
- **Pointer:** a click on a top-level item toggles its menu and closes any other open menu. A click on an enabled item activates it.
- **Touch:** a tap produces a click, so the same rules apply.
- **Accessibility:** the bar is `role="menubar"`. Each top-level item is `role="menuitem"` with `aria-haspopup="menu"` and `aria-expanded`, and `aria-controls` names its menu. The current item is the only one in the tab order (roving `tabindex`), and the keys move that stop between items.
- While a menu is open, pointer entry on another top-level item opens that menu. A press outside the bar, or focus that moves outside it, closes the open menu (`MenubarProps::close_on_outside_press`, through the `pointer` port).

## Tests

Unit (`src/menubar.rs`):

- `bar_and_items_have_menu_roles_and_roving_tab_stop`
- `clicking_one_item_opens_it_and_closes_the_other`
- `arrow_right_moves_the_roving_stop_and_wraps`
- `arrow_right_while_open_moves_the_open_menu`
- `arrow_down_opens_menu_and_enter_runs_its_item`
- `escape_closes_the_open_menu`

## Not yet

- Focus on a pointer open of the bar. Only keyboard use moves focus, and a click leaves focus where the browser puts it.
- Submenus and radio items.
