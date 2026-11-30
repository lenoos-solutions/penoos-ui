# Pagination

Pagination moves the user between numbered pages of a long list. It shows Previous and Next buttons, the page numbers, and an ellipsis where pages are skipped. The current page is a `Model<usize>`, so the owner can read it, set it, or react to it.

## When to use

- To split a long list of results, rows or records into pages that the server or the client loads one at a time.
- When the user may jump to a page they know the number of.
- Do not use pagination for a feed that loads more as the user scrolls. Use a list with a "Load more" button.
- Do not use pagination for steps in a process. Use a [stepper](stepper.md).

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::pagination;
use penoos_view::Model;

let page = Model::new(Signal::new(1));
// Ten pages. The list shows 1 … 4 5 6 … 10 when page 5 is current.
let nav = pagination(r, page, 10);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `page` | `Model<usize>` (argument) | required | The current page, numbered from 1. A click writes it, and a write moves the list. A value outside `1..=total` is shown clamped. |
| `total` | `usize` (argument) | required | The number of pages. `0` shows no page numbers, and both buttons are disabled. |

## Variants

There is one layout. The page list is a flat row of buttons in a `nav`, so the page numbers, Previous, and Next are all in the same tab order.

## Behavior

- **Keyboard:** Tab moves between the buttons. Enter or Space presses the focused button.
- **Pointer and touch:** a click on a page number selects that page. A click on Previous or Next moves one page.
- **Ellipsis:** the list always shows the first and last page and the pages next to the current one. A gap of one page shows that page instead of an ellipsis. For ten pages on page 1 the list is `1 2 … 10`.
- **Disabled ends:** Previous is disabled on the first page and Next on the last. A disabled button leaves the tab order.
- **State:** the model is the only source of the current page. Changing it from outside redraws the list in the same frame.
- **Accessibility:** a `nav` labelled "Pagination". The current page has `aria-current="page"`. The ellipsis is hidden from assistive technology.

## Related

- [Breadcrumb](breadcrumb.md) shows where the user is in the site, not the position in a list.
- [Tabs](tabs.md) switch between views, not between pages of the same list.

## Tests

Unit (`src/pagination.rs`):

- `long_list_shows_edges_window_and_ellipses`
- `single_page_gap_shows_the_missing_page`
- `current_page_has_aria_current`
- `previous_and_next_are_disabled_at_the_ends`
- `previous_and_next_move_one_page_within_the_bounds`
- `page_number_selects_that_page`
- `model_change_redraws_the_page_list`
- `out_of_range_page_is_clamped_for_display`
- `zero_pages_show_no_numbers_and_no_moves`

Integration (`tests/catalog2.rs`):

- `pagination_command_palette_and_dropdowns_are_accessible` (uses the new `Model<usize>` argument)

## Not yet

- A page-size selector.
- A "jump to page" input.
- Links with `href` for each page, so that the list works without script. The buttons need a navigation handler.
- Keyboard focus that follows the page after a keyboard move. It needs the renderer focus method.
- A live region that announces the new page after a change.
