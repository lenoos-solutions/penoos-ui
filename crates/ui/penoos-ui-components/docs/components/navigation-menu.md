# Navigation Menu

A navigation menu is the site's main navigation. Each entry is either a link, or a panel button that shows a group of links. It is a `<nav>` landmark, so assistive technology can list and jump to it. Panels disclose their links with a button, not with a hover-only menu, so the navigation works with the keyboard and on touch screens.

## When to use

- For the top-level navigation of a site or application, where some sections have sub-pages.
- For a short list of links in one group, use a plain `<nav>` with links.
- For a list of actions rather than pages, use a [dropdown menu](dropdown-menu.md) or a [menubar](menubar.md).

## Example

```rust
use penoos_ui_components::{navigation_menu, NavLink, NavigationEntry, NavigationMenuProps};

let nav = navigation_menu(
    r,
    NavigationMenuProps::new(
        "site",
        vec![
            NavigationEntry::link("Home", "/"),
            NavigationEntry::panel(
                "Products",
                vec![
                    NavLink::new("Tools", "/products/tools"),
                    NavLink::new("Parts", "/products/parts"),
                ],
            ),
            NavigationEntry::panel("Docs", vec![NavLink::new("Guide", "/docs/guide")]),
        ],
    ),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `NavigationMenuProps::new`) | required | Prefixes the ids of the panels and their triggers. |
| `entries` | `Vec<NavigationEntry>` (in `NavigationMenuProps::new`) | required | The entries, in order. |

`NavigationEntry` is one of:

| Constructor | Description |
|-------------|-------------|
| `NavigationEntry::link(label, href)` | A link that is always visible. |
| `NavigationEntry::panel(label, links)` | A button that shows the `links` (a `Vec<NavLink>`) when opened. |

`NavLink::new(label, href)` builds one link.

## Variants

None. Links use the `penoos-link` class. Panels use the `penoos-navigation-menu` classes.

## Behavior

- **Keyboard:** Tab moves through the links and panel triggers. Enter and Space on a trigger toggle its panel. ArrowDown on a trigger opens its panel. Escape closes the open panel from anywhere in the bar.
- **Pointer:** a click on a trigger toggles its panel. Opening one panel closes the other. A click on a link in a panel closes the panel and lets the browser follow the link.
- **Touch:** a tap produces a click, so the same rules apply.
- **Accessibility:** the bar is a `<nav>` landmark. Each trigger is a `<button>` with `aria-expanded` and `aria-controls`. A closed panel is `hidden`, so its links are not in the accessibility tree.
- `NavigationMenuProps::hover_open()` opens a panel when the pointer enters its trigger, and closes it when the pointer leaves the entry. Without it, hovering does nothing. `close_on_outside_press(pointer)` closes the open panel on a press or focus move outside the bar.

## Tests

Unit (`src/navigation-menu.rs`):

- `bar_is_a_nav_landmark_with_links_and_panel_triggers`
- `clicking_a_panel_trigger_toggles_it_and_closes_the_other`
- `arrow_down_opens_and_escape_closes_from_the_bar`
- `clicking_a_link_in_a_panel_closes_it`

## Not yet

- Active page highlighting with `aria-current`.
