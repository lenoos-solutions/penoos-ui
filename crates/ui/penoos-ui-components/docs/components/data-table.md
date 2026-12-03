# Data Table

A data table shows typed rows in a semantic table. Columns can be sorted by clicking their headers, the sort state can be controlled from outside, and an empty-state row appears when there is nothing to show.

## When to use

- A list of records with several fields, where users compare values across rows.
- Data the user may want to sort by a column, such as name, date, or amount.

Use `table` when the rows are plain text and do not need sorting or an empty row.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{data_table, DataColumn, DataTableProps, Sort, SortDirection};
use penoos_ui_view::Model;

struct Invoice { number: u32, customer: &'static str, total: u64 }

let sort = Model::new(Signal::new(None::<Sort>));
let columns = vec![
    DataColumn::new("Number", |i: &Invoice| i.number.to_string())
        .sortable(|a, b| a.number.cmp(&b.number)),
    DataColumn::new("Customer", |i: &Invoice| i.customer.to_owned())
        .sortable(|a, b| a.customer.cmp(b.customer)),
    DataColumn::new("Total", |i: &Invoice| i.total.to_string())
        .sortable(|a, b| a.total.cmp(&b.total)),
];
let props = DataTableProps::new(columns, invoices)
    .caption("Invoices")
    .sort(sort)
    .empty_message("No invoices this month.");
let node = data_table(&renderer, props);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `columns` | `Vec<DataColumn<T>>` | required | Each column has a header, a cell renderer, and an optional comparison that makes it sortable. |
| `rows` | `Vec<T>` | required | Typed rows. Each column renders one cell per row. |
| `caption` | `&str` | none | Names the table for assistive technology. |
| `sort` | `Model<Option<Sort>>` | internal state | The active sort. Reactive: changing it re-orders the rows and updates `aria-sort`. |
| `empty_message` | `&str` | `No results.` | Shown in one row that spans every column when `rows` is empty. |

`DataColumn::sortable` takes a comparison that orders two rows ascending. The table reverses it for descending order and keeps the original order of equal rows.

## Variants

| Type | Meaning |
|------|---------|
| `SortDirection::Ascending` | Smallest first. Header `aria-sort="ascending"`, arrow `▲`. |
| `SortDirection::Descending` | Largest first. Header `aria-sort="descending"`, arrow `▼`. |
| no sort, sortable column | Header `aria-sort="none"`, no arrow. |
| non-sortable column | Plain header text, no button, no `aria-sort`. |

## Behavior

- **Keyboard:** a sortable header holds a `<button>`. Tab reaches it, and Enter or Space sorts. Pressing the same header again switches between ascending and descending. Pressing a different header sorts that column ascending. Escape on the button of the sorted column clears the sort, and the rows return to their original order.
- **Pointer and touch:** a click or tap on a sortable header works like Enter on the button.
- **Accessibility:** header cells are `scope="col"`. The sorted header's `<th>` carries `aria-sort`, so the direction is announced. The arrow is `aria-hidden`, so the button name is the header text.
- **Reactive state:** an external `Model` can set the sort, for example from a URL. The rows are re-ordered in place, so their state is kept.
- **Empty state:** with no rows, one `<td colspan>` shows `empty_message`, and the headers stay in place.

## Tests

- `sortable_headers_have_a_button_and_aria_sort_and_others_do_not`
- `pressing_a_sortable_header_sorts_ascending_then_descending`
- `choosing_another_column_sorts_it_ascending_and_clears_the_first`
- `external_sort_model_reorders_rows_reactively`
- `empty_rows_show_one_message_row_spanning_every_column`
- `caption_names_the_table_as_its_first_child`
- `escape_on_a_sorted_header_clears_the_sort`
- `escape_on_an_unsorted_header_is_left_alone`

## Out of scope

- **Filtering rows, column visibility, and row selection.** [Data grid](data-grid.md) covers them, with the same sort model. This table does not duplicate them.
- **Pagination.** All rows are rendered here. [Data grid](data-grid.md) pages through large sets.
- **Multi-column sorting.** Only one column is sorted at a time. [Data grid](data-grid.md) sorts by several columns.

## Not yet

None.
