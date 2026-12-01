# Data grid

A data grid shows typed rows in a table that can be navigated with the keyboard, filtered by text, and paged. It is the grid form of the [data table](data-table.md): a cell takes focus, so a user can move across the rows and columns, and a long list is split into pages.

## When to use

- A list of records with several fields, where a user moves between cells to read or compare them.
- A list with more rows than fit on one screen, where the user needs to find rows by text and move through pages.
- Use a [data table](data-table.md) for a static table that sorts but does not need cell-by-cell movement.
- Editing cells, row selection, and very long lists are not part of this component yet. See "Not yet".

## Example

```rust
use penoos_ui_components::{data_grid, DataColumn, DataGridProps};
use penoos_view::Model;
use penoos_reactive::Signal;

struct Person { name: &'static str, city: &'static str }

let query = Model::new(Signal::new(String::new()));
let columns = vec![
    DataColumn::new("Name", |p: &Person| p.name.to_owned()),
    DataColumn::new("City", |p: &Person| p.city.to_owned()),
];
let grid = data_grid(
    r,
    DataGridProps::new(columns, people)
        .caption("People")
        .filter(query)
        .page_size(20),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `columns` | `Vec<DataColumn<T>>` (argument to `DataGridProps::new`) | required | The headers and the cell text, the same as the [data table](data-table.md). |
| `rows` | `Vec<T>` (argument to `DataGridProps::new`) | required | The typed rows. |
| `caption` | `&str`, through `.caption()` | none | Names the grid for assistive technology. |
| `filter` | `Model<String>`, through `.filter()` | empty | Keeps the rows where any cell contains the query. Matching ignores case and surrounding spaces. A change returns to the first page. |
| `page` | `Model<usize>`, through `.page()` | first page | The zero-based page. It is clamped to the last page. |
| `page_size` | `usize`, through `.page_size()` | `10` | Rows per page. A value below 1 is read as 1. |

## Variants

There are no variants. The grid is the same whether or not it is filtered or paged.

## Behavior

- **Keyboard:** one cell is in the tab order, and the rest have `tabindex="-1"`. Arrow keys move one cell at a time and stop at the edges. Home and End move to the first and last column of the current row. Moving focus focuses the new cell.
- **Filter:** typing in the bound query updates the rows at once. The grid returns to the first page when the query changes.
- **Pagination:** "Previous page" is disabled on the first page and "Next page" is disabled on the last one. A status line reads "Page x of y" and is a polite live region, so the new page is announced.
- **Pointer and touch:** a click on a cell does not move the active cell. Use the arrow keys, or a screen reader's grid navigation.
- **Accessibility:** the table is `role="grid"` with `row`, `columnheader`, and `gridcell` roles. Column headers are `scope="col"`. The caption names the grid.

## Related

- [Data table](data-table.md) is a sortable table with no cell navigation and no paging.
- [Pagination](pagination.md) pages a list of links or buttons without a table.

## Tests

Unit (`src/data-grid.rs`):

- `matching_is_case_insensitive_across_columns_and_trims_the_query`
- `page_window_clamps_the_page_and_handles_an_empty_set`
- `step_moves_one_cell_and_stops_at_the_edges`
- `grid_has_grid_row_columnheader_and_gridcell_roles`
- `pages_show_their_rows_and_the_buttons_stop_at_the_ends`
- `a_filter_keeps_matching_rows_and_returns_to_the_first_page`
- `arrow_keys_and_home_end_move_the_active_cell_with_roving_tabindex`

Browser (`tests/browser.rs`):

- `arrow_keys_move_real_focus_between_grid_cells`

## Not yet

- Editing cells. Enter does not start editing, and there is no cell editor.
- Row selection and a select-all control.
- Virtualized rows and infinite loading. All rows on the current page are in the DOM, so a page should stay small.
- Frozen columns and column resizing.
- Sorting. Use the [data table](data-table.md) for a sortable table until the grid gets it.
- Page-size choices and a "jump to page" control.
- Announcing the number of matching rows after a filter change.
