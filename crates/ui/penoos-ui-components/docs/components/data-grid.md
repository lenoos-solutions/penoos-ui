# Data grid

A data grid shows typed rows in a table that can be navigated with the keyboard, filtered by text, and paged. It is the grid form of the [data table](data-table.md): a cell takes focus, so a user can move across the rows and columns, and a long list is split into pages.

## When to use

- A list of records with several fields, where a user moves between cells to read or compare them.
- A list with more rows than fit on one screen, where the user needs to find rows by text and move through pages.
- Use a [data table](data-table.md) for a static table that sorts but does not need cell-by-cell movement.
- Infinite loading (`feed`, `on_end`) and keyboard movement into rows that are not rendered are described under Behavior. See "Not yet" for the items still open.

## Example

```rust
use penoos_ui_components::{data_grid, DataColumn, DataGridProps};
use penoos_ui_view::Model;
use penoos_ui_reactive::Signal;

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
| `page_sizes` | `&[usize]`, through `.page_sizes()` | none | Offers these sizes in a "Rows per page" select. Changing the size returns to the first page. |
| `id` | `&str`, through `.id()` | `data-grid` | The id prefix of the grid's own controls: the page-size select and the page-number field. Set it when two grids share a page. |
| `frozen_columns` | `usize`, through `.frozen_columns()` | `0` | Keeps the first this-many data columns in view while the grid scrolls sideways (sticky position). Selection checkboxes are not counted. |
| `resizable` | none, through `.resizable()` | off | Adds a resize handle to each header. Focus a handle and press ArrowLeft or ArrowRight to narrow or widen its column, by 8px per press, never below 40px. |
| `virtualized` | `row_height`, `viewport_height` (pixels) and `Signal<f64>` scroll offset, through `.virtualized()` | off | Renders only the rows of the page in view, plus 3 rows of overscan on each side. The grid root becomes a scroll container of `viewport_height`. The host sets the scroll offset from the scroll event. |
| `on_edit` | `FnMut(usize, usize, &str)`, through `.on_edit()` | none | Runs when an edit is committed with Enter. The arguments are the row's position in the rows given to the grid, the data column, and the new text. |
| `pointer` | `Rc<dyn Pointer<Target = Node>>`, through `.pointer()` | none | With `resizable`, a press on a handle and a drag change its column's width. The drag starts from the column's current width and ends at the release. |
| `sort` | `Model<Option<Sort>>`, through `.sort()` | unsorted | The active sort: a column index and a direction. Sortable columns (those given a comparison in the data table) sort on a header click: ascending first, then descending. |
| `multi_sort` | `Model<Vec<Sort>>`, through `.multi_sort()` | none | Sorts by several columns. The first key is the primary one. When set, it replaces `sort`. |
| `selection` | `Model<Vec<usize>>`, through `.selection()` | none | Adds a checkbox to each row and a select-all checkbox to the header. The model holds the positions in `rows` of the selected rows, ascending. |
| `feed` | `RowFeed<T>`, through `.feed()` | none | Takes the rows from a `RowFeed` that the host can append to. The `rows` given to `DataGridProps::new` are then ignored. |
| `on_end` | `FnMut()`, through `.on_end()` | none | Runs when the rendered rows reach the end of the rows (see Behavior). It runs while the grid is updating, so it only requests the next batch. The host appends the rows later, from its own task. |

## Variants

There are no variants. The grid is the same whether or not it is filtered or paged.

## Behavior

- **Keyboard:** one cell is in the tab order, and the rest have `tabindex="-1"`. Arrow keys move one cell at a time over the whole page and stop at the edges. Home and End move to the first and last column of the current row. Moving focus focuses the new cell. When a move reaches a row that is not rendered, the grid scrolls the row into view and focuses it.
- **Filter:** typing in the bound query updates the rows at once. The grid returns to the first page when the query changes. While a query is set, the status line reads "Page x of y, n rows match".
- **Sorting:** a sortable header is a button. The header's `aria-sort` shows the direction. The sort is stable, and it applies before paging. Sorting does not change the page.
- **Multi-column sort:** a click on a sortable header adds its column as the last sort key, then cycles it ascending, descending, and off. Each header's `aria-sort` shows its key's direction, or `none` when it has no key. A "Clear sorts" button empties the keys. Later keys break ties of earlier ones.
- **Virtualization:** spacer rows hold the height of the rows that are not rendered. The table reports `aria-rowcount` for every row on the page, and each rendered row reports its `aria-rowindex`. Scrolling rebuilds the rendered rows and keeps the active cell's position. Focus returns to the active cell only after a keyboard move, so a host scroll from the wheel or a scrollbar does not move focus.
- **Editing:** a column built with `DataColumn::editable(setter)` can be edited. Enter on its cell opens a text input with the current value, and the input takes focus. Enter commits the value: the setter writes it into the row, `on_edit` runs, the rows are rebuilt, and focus returns to the cell. Escape cancels and leaves the row unchanged. While the editor is open, arrow keys move inside the input and not between cells. Enter on a column that is not editable does nothing. Double-clicking an editable cell opens its editor the same way. A column built with `DataColumn::validated(check)` checks the text on commit: a rejected value keeps the editor open, sets `aria-invalid="true"` on the input, and shows the message beside the cell in an alert. Ctrl+Z (Cmd+Z on macOS) outside an editor undoes the most recent committed edit: the previous text is written back, and `on_edit` reports it.
- **Selection:** each row checkbox is a `button` with `role="checkbox"` and `aria-checked`. Select-all selects the rows on the current page, and clears them when they are all selected already. Changing the selection updates the checkboxes in place, so focus stays where it is.
- **Pagination:** "Previous page" is disabled on the first page and "Next page" is disabled on the last one. A status line reads "Page x of y" and is a polite live region, so the new page is announced.
- **Infinite loading:** with `feed`, the host appends rows to the `RowFeed`. `on_end` runs when the grid is on the last page and the rendered window reaches the last row. It runs once for each number of rows, so it does not run again until the rows grow. It runs while the grid is updating, so the handler must only request rows (for example, start a fetch). Appending from inside `on_end` is not supported, because the grid is still updating; append from a later task.
- **Frozen columns:** the first columns carry a sticky class, so they stay at the start edge when the grid scrolls sideways.
- **Resizing:** a resize handle is a focusable `separator` labelled "Resize {column}". Arrow keys change the column's width. With `pointer`, a press on a handle and a drag change it too, and the release ends the drag. Other columns keep their automatic width.
- **Page size:** with `page_sizes`, a "Rows per page" select changes how many rows a page shows. The first page is shown again.
- **Jump to page:** a "Page number" field and a "Go" button show the page typed in. Numbers past the last page show the last page, and text that is not a number does nothing.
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
- `sorted_positions_orders_ascending_descending_and_leaves_unsortable_columns`
- `header_click_sorts_then_reverses_and_sets_aria_sort`
- `row_checkbox_toggles_its_row_in_the_selection`
- `page_size_choice_changes_rows_per_page_and_the_first_page_returns`
- `jump_to_page_goes_to_the_typed_page_and_clamps_to_the_last`
- `frozen_columns_carry_the_sticky_class_in_headers_and_cells`
- `a_header_click_adds_a_key_then_cycles_it_and_finally_removes_it`
- `multi_sort_header_clicks_build_the_keys_the_grid_sorts_by`
- `clear_sorts_empties_the_keys_in_multi_sort_mode`
- `arrow_keys_on_a_resize_handle_change_the_column_width_down_to_the_minimum`
- `a_drag_from_a_resize_handle_sets_the_width_until_the_release`
- `a_press_outside_every_handle_does_not_start_a_resize`
- `a_drag_cannot_shrink_a_column_below_the_minimum`
- `visible_window_covers_the_viewport_with_overscan_and_stays_in_range`
- `enter_edits_a_cell_and_enter_commits_it_through_the_setter`
- `escape_discards_the_edit_and_does_not_report_it`
- `enter_on_a_column_that_is_not_editable_opens_no_editor`
- `the_status_reports_how_many_rows_a_filter_matches`
- `a_virtualized_grid_renders_only_the_rows_in_view_and_follows_the_scroll`
- `select_all_selects_the_page_and_clears_it_when_all_are_selected`
- `arrow_down_past_the_rendered_rows_scrolls_the_next_row_into_view`
- `scroll_to_show_moves_the_offset_only_when_the_row_is_outside_the_viewport`
- `on_end_runs_once_for_the_rows_shown_and_again_when_the_host_appends`
- `on_end_waits_until_the_last_page_is_shown`
- `a_rejected_edit_keeps_the_editor_open_with_its_message_until_it_is_valid`
- `ctrl_z_restores_the_text_an_edit_replaced`
- `double_clicking_a_cell_opens_its_editor`

Browser (`tests/browser.rs`):

- `arrow_keys_move_real_focus_between_grid_cells`
- `enter_in_a_grid_editor_commits_once_and_does_not_reopen_the_editor`
- `arrow_down_past_the_rendered_rows_scrolls_and_focuses_the_next_row`

## Not yet

None for this component.
