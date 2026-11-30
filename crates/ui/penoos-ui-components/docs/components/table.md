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

`TableProps` keeps its public `headers` and `rows` fields, so code that reads them still compiles.

## Variants

The component has one look. The header row is `<thead>` and the body is `<tbody>`. Style them through the `penoos-table` class.

## Behavior

- **Keyboard:** the table is not interactive, so it has no focus stops. Screen readers move between cells, and each cell announces its column header (and row header, when set).
- **Pointer and touch:** no behavior. Use `data_table` for sortable columns.
- **Accessibility:** real table markup. `scope="col"` on column headers and `scope="row"` on row headers. The caption, when present, is the first child of the table.
- **Classes:** `penoos-table` on the table.

## Tests

- `caption_is_the_first_child_when_set`
- `headers_are_column_scoped_and_no_caption_is_added_by_default`
- `row_headers_make_the_first_cell_of_each_row_a_row_header`

## Not yet

- Row selection and checkboxes.
- Sticky headers and horizontal scrolling for wide tables.
- Merged cells (`colspan` and `rowspan`).
