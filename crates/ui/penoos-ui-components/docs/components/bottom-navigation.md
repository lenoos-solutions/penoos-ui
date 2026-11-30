# Bottom navigation

Bottom navigation is a bar of two to five destinations at the bottom of a small screen. One destination is selected at a time, and the selection is a `Model<usize>`, so the owner can read it, set it, or react to it.

## When to use

- For the main sections of a small-screen app, such as "Home, Search, Profile".
- When each destination is always one tap away and the user switches between them often.
- Do not use bottom navigation for more than five destinations. Use a side or top menu.
- Do not use it for steps or for filters. Use a [stepper](stepper.md) or [tabs](tabs.md).

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::bottom_navigation;
use penoos_view::Model;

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

## Variants

There is one layout: a row of equal buttons. The selected item has the class `is-active` and `aria-current="page"`.

## Behavior

- **Keyboard:** each item is a native button in the tab order. Tab moves between items, and Enter or Space selects the focused one. The arrow keys are not handled, because a navigation landmark keeps the tab order.
- **Pointer and touch:** a click or tap selects the item.
- **State:** the model is the only source of the selection. Writing it from outside moves the selection in the same frame.
- **Accessibility:** a `nav` labelled "Bottom navigation". The selected item has `aria-current="page"`, which screen readers announce as the current destination.

## Related

- [Tabs](tabs.md) switch between views inside one page, not between app destinations.
- [Breadcrumb](breadcrumb.md) shows the path to the current page.

## Tests

Unit (`src/bottom-navigation.rs`):

- `selected_item_is_the_current_page`
- `click_selects_an_item`
- `model_change_moves_the_selection`

## Not yet

- Badges with a count on an item, such as unread messages.
- Icons with the labels. The items take text only.
- Hiding the bar when the on-screen keyboard is open.
- Arrow-key movement between items. A navigation bar keeps the tab order, so this is not planned.
- A notification that the selection changed, for screen readers that do not announce `aria-current`.
