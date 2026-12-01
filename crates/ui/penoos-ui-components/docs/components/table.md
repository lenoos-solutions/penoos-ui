# Table

A table shows rows of text in a semantic `<table>`. Column headers are `<th scope="col">`, and rows can have a row header. An optional caption names the table for assistive technology.

## When to use

- A small, static set of rows where the user reads values, not sorts them.
- Reference data, such as a price list or a settings summary.

Use `data_table` when users sort the rows or when the table needs an empty-state row.

## Example

```rust
use penoos_ui_components::{table, TableProps};

let props = TableProps::new(
    vec!["Plan", "Seats", "Price"],
    vec![
        vec!["Starter", "5", "9"],
        vec!["Team", "25", "49"],
    ],
)
.caption("Plans")
.row_headers(true);
let node = table(&renderer, props);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `headers` | `Vec<String>` (in `new`, from `Vec<&str>`) | required | Column header text. Each becomes a `<th scope="col">`. |
| `rows` | `Vec<Vec<String>>` (in `new`, from `Vec<Vec<&str>>`) | required | Cell text, one vector per row. |
| `caption` | `&str` | none | The `<caption>`, placed first in the table. Omitted when not set. |
| `row_headers` | `bool` | `false` | When `true`, the first cell of each row is a `<th scope="row">`. |
| `selectable` | `TableProps::selectable(Model<Vec<usize>>)` | off | Adds a checkbox column. The model holds the indices of the selected rows, from 0. The header checkbox selects every row, or clears them when all are selected. |
| `sticky_header` | `TableProps::sticky_header()` | off | Keeps the header row in view while the body scrolls. The table sits in a wrapper that scrolls sideways (`overflow-x: auto`), with the class `penoos-table-scroll`. |
| `cells` | `TableProps::cells(Vec<Vec<TableCell>>)` | none | Sets the body from cells, so a cell can span columns and rows. Build a cell with `TableCell::new(text).span(cols, rows)`, which sets `colspan` and `rowspan`. When set, `rows` is not used. A row under a rowspan has fewer cells, as in HTML. |

`TableProps` keeps its public `headers` and `rows` fields, so code that reads them still compiles.

## Variants

The component has one look. The header row is `<thead>` and the body is `<tbody>`. Style them through the `penoos-table` class.

## Behavior

- **Keyboard:** with `.selectable`, each row checkbox and the header checkbox are buttons in the tab order, and Enter or Space toggles them. The table has no other focus stops. Screen readers move between cells, and each cell announces its column header (and row header, when set).
- **Pointer and touch:** a click on a row checkbox toggles that row, and a click on the header checkbox selects or clears every row. Use `data_table` for sortable columns.
- **Selection:** the checkboxes are `role="checkbox"` buttons with `aria-checked` (`true`, `false`, or `mixed` on the header when some rows are picked). They are named "Select row n" and "Select all rows".
- **Sticky header:** the header row stays at the top of the scrolling wrapper, and the wrapper scrolls sideways when the table is wider than its container.
- **Spans:** `colspan` and `rowspan` are set only for cells that span more than one column or row.
- **Accessibility:** real table markup. `scope="col"` on column headers and `scope="row"` on row headers. The caption, when present, is the first child of the table.
- **Classes:** `penoos-table` on the table.

## Tests

- `caption_is_the_first_child_when_set`
- `headers_are_column_scoped_and_no_caption_is_added_by_default`
- `row_headers_make_the_first_cell_of_each_row_a_row_header`
- `selectable_adds_a_checkbox_column_and_toggles_rows_in_the_model`
- `select_all_selects_every_row_then_clears_them`
- `cell_spans_become_colspan_and_rowspan`
- `sticky_header_wraps_the_table_in_a_scrolling_container`

## Not yet

None.
