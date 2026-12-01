# Breadcrumb

A breadcrumb shows the trail from the top of the site to the page the user is on. Each level is a label, with a separator between levels, and the last label is the current page.

## When to use

- On a page that is several levels deep, so the user can see where they are.
- To show the location in a hierarchy, such as "Home / Projects / Penoos UI".
- Do not use a breadcrumb for the steps of a process. Use a [stepper](stepper.md).
- Do not use a breadcrumb as the only navigation. It shows one path, not the whole site.

## Example

```rust
use penoos_ui_components::breadcrumb;

let trail = breadcrumb(r, &["Home", "Projects", "Penoos UI"]);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `items` | `&[&str]` (argument) | required | The labels from the top level down. The last label is the current page. An empty list shows an empty trail. |
| `BreadcrumbItem::link(label, href)` | constructor | none | A level that links to `href`. `BreadcrumbItem::new(label)` is a level with no link. Use them with `breadcrumb_with(r, props)`. |
| `.current(index)` | `usize` (`BreadcrumbProps`) | the last item | Marks the item at `index` as the current page. |
| `.separator(text)` | `&str` (`BreadcrumbProps`) | `/` | The text between two levels, such as a chevron icon. It is `aria-hidden`. |
| `.max_items(count)` | `usize` (`BreadcrumbProps`) | none | Shows at most `count` levels. A deeper trail shows the first level, an ellipsis button, and the last levels. A `count` below 2 counts as 2. |

## Variants

There are no variants. Every trail uses the same "/" separator and the same layout.

## Behavior

- **Keyboard:** a level with a link is a focusable anchor, and the ellipsis is a button, so Tab reaches them and Enter follows or expands them. Plain levels have nothing to focus.
- **Pointer and touch:** a click on a link follows it. A click on the ellipsis shows the whole trail.
- **Collapsed trail:** with `.max_items(n)`, the hidden levels have the `hidden` attribute, so they leave the layout and the accessibility tree. The separators around them are hidden too, so the visible trail reads "Home / … / Page".
- **Current page:** the last item has `aria-current="page"`. It is the only item with that attribute.
- **Separators:** a "/" sits between items. It has `aria-hidden="true"`, so assistive technology reads only the labels.
- **Accessibility:** a `nav` labelled "Breadcrumb" over an ordered list. The list gives the number of levels and the position of each one.

## Related

- [Pagination](pagination.md) moves between pages of one list, not levels of a site.
- [Bottom navigation](bottom-navigation.md) is the main navigation on a small screen.

## Tests

Unit (`src/breadcrumb.rs`):

- `trail_is_a_labelled_nav_over_a_list`
- `last_item_is_the_current_page`
- `separators_sit_between_items_and_are_hidden`
- `single_item_has_no_separator`

Integration (`tests/catalog2.rs`):

- `accordion_and_breadcrumb_are_semantic`

## Current page

`breadcrumb_with_current(r, items, current)` marks the item at index `current` as the current page.
Use it when the page is not the last item. An index past the end marks nothing. `breadcrumb` is
the same call with the last item as current.

Unit (`src/breadcrumb.rs`):

- `current_flag_can_sit_on_an_item_before_the_last`
- `link_items_render_anchors_with_hrefs`
- `separator_text_is_customizable`
- `deep_trail_collapses_the_middle_and_an_ellipsis_expands_it`

## Not yet

None.
