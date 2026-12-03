# Bottom navigation

Bottom navigation is a bar of two to five destinations at the bottom of a small screen. One destination is selected at a time, and the selection is a `Model<usize>`, so the owner can read it, set it, or react to it.

## When to use

- For the main sections of a small-screen app, such as "Home, Search, Profile".
- When each destination is always one tap away and the user switches between them often.
- Do not use bottom navigation for more than five destinations. Use a side or top menu.
- Do not use it for steps or for filters. Use a [stepper](stepper.md) or [tabs](tabs.md).

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::bottom_navigation;
use penoos_ui_view::Model;

let selected = Model::new(Signal::new(0));
let bar = bottom_navigation(r, selected, &["Home", "Search", "Profile"]);

// Switch to Search from another control:
selected.set(1);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `active` | `Model<usize>` (argument) | required | The index of the selected item, from 0. A click writes it, and a write selects an item from outside. |
| `items` | `&[&str]` (argument) | required | One button per label, in order. |
| `badge` | `BottomNavigationProps::badge(index, count)` | none | A count on item `index`, such as unread messages. The count is announced as "n new". |
| `icon` | `BottomNavigationProps::icon(index, text)` | none | A decorative glyph before the label of item `index`. It is `aria-hidden`, and the label stays the name. |
| `hide_when` | `BottomNavigationProps::hide_when(Signal<bool>)` | none | Adds the `hidden` attribute to the bar while the signal is true, for example while the on-screen keyboard is open. |
| `arrow_keys` | `BottomNavigationProps::arrow_keys()` | off | Opt-in. ArrowLeft and ArrowRight move focus to the previous or next item, wrapping at the ends, and Home and End move it to the first and last items. |
| `BottomNavigationProps` | `BottomNavigationProps::new(active, items)`, used with `bottom_navigation_with(r, props)` | none | The builder for the options above. `bottom_navigation(r, active, items)` keeps the plain markup. |

## Variants

There is one layout: a row of equal buttons. The selected item has the class `is-active` and `aria-current="page"`.

## Behavior

- **Keyboard:** each item is a native button in the tab order. Tab moves between items, and Enter or Space selects the focused one. By default the arrow keys are not handled, because a navigation landmark keeps the tab order. With `arrow_keys()`, ArrowLeft and ArrowRight move focus between items, wrapping at the ends, and Home and End move focus to the first and last items. Arrows only move focus, so the selection changes on Enter, Space, or a click.
- **Pointer and touch:** a click or tap selects the item.
- **State:** the model is the only source of the selection. Writing it from outside moves the selection in the same frame.
- **Accessibility:** a `nav` labelled "Bottom navigation". The selected item has `aria-current="page"`, which screen readers announce as the current destination.
- **Badges:** a badge is a `role="img"` with the name "n new", so a button reads for example "Messages 3 new".
- **Icons:** an icon is `aria-hidden`, so the item is still named by its label.
- **Hiding:** `hide_when` sets `hidden` on the bar, which removes it from the layout and from assistive technology.
- **Status line:** a polite `role="status"` after the items repeats the selected label, so a screen reader hears the change even when it does not announce `aria-current`.

## Related

- [Tabs](tabs.md) switch between views inside one page, not between app destinations.
- [Breadcrumb](breadcrumb.md) shows the path to the current page.

## Tests

Unit (`src/bottom-navigation.rs`):

- `selected_item_is_the_current_page`
- `click_selects_an_item`
- `model_change_moves_the_selection`
- `badge_reads_as_a_count_with_an_accessible_name`
- `icon_is_decorative_and_comes_before_the_label`
- `hide_when_sets_the_hidden_attribute_on_the_bar`
- `arrow_keys_move_focus_between_items_only_when_enabled`
- `arrow_keys_are_not_handled_by_default`
- `status_line_names_the_selected_item`

## Not yet

None.
