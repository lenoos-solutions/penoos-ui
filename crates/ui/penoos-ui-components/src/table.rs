//! Table: a semantic table with an optional caption and row headers.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `headers` | required | Column headers. Each is a `<th scope="col">` in the `<thead>`. |
//! | `rows` | required | Cell text, one `Vec` per row. |
//! | `caption` | none | Names the table for assistive technology, as the first child. |
//! | `row_headers` | `false` | Makes the first cell of each row a `<th scope="row">`. |
//!
//! Accessibility: real table markup, so assistive technology reads each cell with its column
//! header (and row header, when set). For a table with sorting or an empty-state row, use
//! `data_table` instead.

use crate::util::{bind_attr, el, text_in};
use penoos_ui_view::{Model, Renderer, Shared, add_listener, append_child, set_attribute};

/// One cell of a table: its text and how many columns and rows it spans.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableCell {
    text: String,
    colspan: usize,
    rowspan: usize,
}

impl TableCell {
    /// A cell that spans one column and one row.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            colspan: 1,
            rowspan: 1,
        }
    }

    /// Makes the cell span `cols` columns and `rows` rows (`colspan` and `rowspan`). A count of
    /// zero is treated as one. A row below a rowspan simply has fewer cells, as in HTML.
    #[must_use]
    pub fn span(mut self, cols: usize, rows: usize) -> Self {
        self.colspan = cols.max(1);
        self.rowspan = rows.max(1);
        self
    }
}

/// The props of [`table`].
pub struct TableProps {
    /// Column header text.
    pub headers: Vec<String>,
    /// Cell text, one vector per row.
    pub rows: Vec<Vec<String>>,
    caption: Option<String>,
    row_headers: bool,
    selection: Option<Model<Vec<usize>>>,
    sticky_header: bool,
    cells: Option<Vec<Vec<TableCell>>>,
}

impl TableProps {
    /// Props for a table with `headers` and `rows`.
    pub fn new(headers: Vec<&str>, rows: Vec<Vec<&str>>) -> Self {
        Self {
            headers: headers.into_iter().map(str::to_owned).collect(),
            rows: rows
                .into_iter()
                .map(|row| row.into_iter().map(str::to_owned).collect())
                .collect(),
            caption: None,
            row_headers: false,
            selection: None,
            sticky_header: false,
            cells: None,
        }
    }

    /// Sets the caption that names the table.
    #[must_use]
    pub fn caption(mut self, caption: &str) -> Self {
        self.caption = Some(caption.to_owned());
        self
    }

    /// Makes the first cell of each row a row header.
    #[must_use]
    pub fn row_headers(mut self, on: bool) -> Self {
        self.row_headers = on;
        self
    }

    /// Adds a checkbox column. `selection` holds the indices of the selected rows, from 0. The
    /// header checkbox selects every row, or clears them when all are selected.
    #[must_use]
    pub fn selectable(mut self, selection: Model<Vec<usize>>) -> Self {
        self.selection = Some(selection);
        self
    }

    /// Keeps the header row in view while the body scrolls. The table sits in a wrapper that
    /// scrolls sideways, so a wide table does not push the page wider.
    #[must_use]
    pub fn sticky_header(mut self) -> Self {
        self.sticky_header = true;
        self
    }

    /// Sets the body from cells, so that cells can span columns and rows. When set, `rows` is
    /// not used.
    #[must_use]
    pub fn cells(mut self, rows: Vec<Vec<TableCell>>) -> Self {
        self.cells = Some(rows);
        self
    }
}

/// `rows` with `row` removed when present, or added when absent.
fn toggled_row(mut rows: Vec<usize>, row: usize) -> Vec<usize> {
    match rows.iter().position(|&r| r == row) {
        Some(index) => {
            rows.remove(index);
        }
        None => rows.push(row),
    }
    rows
}

/// Builds a semantic table.
pub fn table<R: Renderer>(r: &Shared<R>, props: TableProps) -> R::Node {
    let TableProps {
        headers,
        rows,
        caption,
        row_headers,
        selection,
        sticky_header,
        cells,
    } = props;
    let cells = cells.unwrap_or_else(|| {
        rows.into_iter()
            .map(|row| row.iter().map(|text| TableCell::new(text)).collect())
            .collect()
    });
    let table = el(
        r,
        "table",
        &[(
            "class",
            if sticky_header {
                "penoos-table penoos-table--sticky"
            } else {
                "penoos-table"
            },
        )],
    );
    let root = if sticky_header {
        let wrapper = el(r, "div", &[("class", "penoos-table-scroll")]);
        append_child(r, &wrapper, &table);
        wrapper
    } else {
        table.clone()
    };
    if let Some(caption) = &caption {
        let node = el(r, "caption", &[]);
        text_in(r, &node, caption);
        append_child(r, &table, &node);
    }
    let thead = el(r, "thead", &[]);
    let head_row = el(r, "tr", &[]);
    if let Some(selection) = selection {
        let all = cells.len();
        let th = el(r, "th", &[("scope", "col")]);
        let check = checkbox(r, "Select all rows");
        bind_attr(r, &check, "aria-checked", move || {
            let picked = selection.with(Vec::len);
            let state = if all > 0 && picked == all {
                "true"
            } else if picked > 0 {
                "mixed"
            } else {
                "false"
            };
            Some(state.to_owned())
        });
        add_listener(
            r,
            &check,
            "click",
            Box::new(move || {
                let all_picked = selection.with(Vec::len) == all;
                selection.set(if all_picked {
                    Vec::new()
                } else {
                    (0..all).collect()
                });
            }),
        );
        append_child(r, &th, &check);
        append_child(r, &head_row, &th);
    }
    for header in &headers {
        let th = el(r, "th", &[("scope", "col")]);
        text_in(r, &th, header);
        append_child(r, &head_row, &th);
    }
    append_child(r, &thead, &head_row);
    append_child(r, &table, &thead);

    let tbody = el(r, "tbody", &[]);
    for (row_index, row) in cells.iter().enumerate() {
        let tr = el(r, "tr", &[]);
        if let Some(selection) = selection {
            let td = el(r, "td", &[]);
            let check = checkbox(r, &format!("Select row {}", row_index + 1));
            bind_attr(r, &check, "aria-checked", move || {
                let picked = selection.with(|rows| rows.contains(&row_index));
                Some(if picked { "true" } else { "false" }.to_owned())
            });
            add_listener(
                r,
                &check,
                "click",
                Box::new(move || {
                    selection.set(toggled_row(selection.get(), row_index));
                }),
            );
            append_child(r, &td, &check);
            append_child(r, &tr, &td);
        }
        for (index, cell) in row.iter().enumerate() {
            let cell_node = if row_headers && index == 0 {
                el(r, "th", &[("scope", "row")])
            } else {
                el(r, "td", &[])
            };
            if cell.colspan > 1 {
                set_attribute(r, &cell_node, "colspan", &cell.colspan.to_string());
            }
            if cell.rowspan > 1 {
                set_attribute(r, &cell_node, "rowspan", &cell.rowspan.to_string());
            }
            text_in(r, &cell_node, &cell.text);
            append_child(r, &tr, &cell_node);
        }
        append_child(r, &tbody, &tr);
    }
    append_child(r, &table, &tbody);
    root
}

/// A checkbox that is a `button` with `role="checkbox"`, so its state follows the model.
fn checkbox<R: Renderer>(r: &Shared<R>, name: &str) -> R::Node {
    el(
        r,
        "button",
        &[
            ("type", "button"),
            ("role", "checkbox"),
            ("class", "penoos-table-check"),
            ("aria-label", name),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_reactive::Signal;
    use penoos_ui_view::mount;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};

    fn text(r: &RecordingRenderer, node: RecordedNode) -> String {
        let mut out = String::new();
        if let Some(t) = r.text(node) {
            out.push_str(t);
        }
        for child in r.children(node) {
            out.push_str(&text(r, *child));
        }
        out
    }

    #[test]
    fn caption_is_the_first_child_when_set() {
        let m = mount(
            |r| {
                table(
                    r,
                    TableProps::new(vec!["Name"], vec![vec!["Ada"]]).caption("Users"),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let children = r.children(m.root);
        assert_eq!(r.tag(children[0]), Some("caption"));
        assert_eq!(text(&r, children[0]), "Users");
        assert_eq!(r.tag(children[1]), Some("thead"));
    }

    #[test]
    fn headers_are_column_scoped_and_no_caption_is_added_by_default() {
        let m = mount(
            |r| table(r, TableProps::new(vec!["Name"], vec![vec!["Ada"]])),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.children(m.root).len(), 2);
        let th = r.children(r.children(r.children(m.root)[0])[0])[0];
        assert_eq!(r.attr(th, "scope"), Some("col"));
    }

    #[test]
    fn row_headers_make_the_first_cell_of_each_row_a_row_header() {
        let m = mount(
            |r| {
                table(
                    r,
                    TableProps::new(vec!["Name", "Count"], vec![vec!["Ada", "2"]])
                        .row_headers(true),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let tbody = r.children(m.root)[1];
        let row = r.children(tbody)[0];
        let cells = r.children(row);
        assert_eq!(r.tag(cells[0]), Some("th"));
        assert_eq!(r.attr(cells[0], "scope"), Some("row"));
        assert_eq!(r.tag(cells[1]), Some("td"));
    }

    fn body_row(r: &RecordingRenderer, root: RecordedNode, i: usize) -> RecordedNode {
        let table = if r.tag(root) == Some("table") {
            root
        } else {
            r.children(root)[0]
        };
        r.children(
            r.children(table)
                .iter()
                .copied()
                .find(|n| r.tag(*n) == Some("tbody"))
                .unwrap(),
        )[i]
    }

    #[test]
    fn selectable_adds_a_checkbox_column_and_toggles_rows_in_the_model() {
        let selection = Signal::new(Vec::new());
        let m = mount(
            |r| {
                table(
                    r,
                    TableProps::new(vec!["Name"], vec![vec!["Ada"], vec!["Bo"]])
                        .selectable(Model::new(selection)),
                )
            },
            RecordingRenderer::new(),
        );
        let row = body_row(&m.renderer.borrow(), m.root, 1);
        let check = m
            .renderer
            .borrow()
            .children(m.renderer.borrow().children(row)[0])[0];
        let r = m.renderer.borrow();
        assert_eq!(r.attr(check, "role"), Some("checkbox"));
        assert_eq!(r.attr(check, "aria-checked"), Some("false"));
        drop(r);
        RecordingRenderer::fire(&m.renderer, check, "click");
        assert_eq!(selection.get(), [1]);
        assert_eq!(
            m.renderer.borrow().attr(check, "aria-checked"),
            Some("true")
        );
    }

    #[test]
    fn select_all_selects_every_row_then_clears_them() {
        let selection = Signal::new(Vec::new());
        let m = mount(
            |r| {
                table(
                    r,
                    TableProps::new(vec!["Name"], vec![vec!["Ada"], vec!["Bo"]])
                        .selectable(Model::new(selection)),
                )
            },
            RecordingRenderer::new(),
        );
        let head_check = {
            let r = m.renderer.borrow();
            let head_row = r.children(r.children(m.root)[0])[0];
            r.children(r.children(head_row)[0])[0]
        };
        RecordingRenderer::fire(&m.renderer, head_check, "click");
        assert_eq!(selection.get(), [0, 1]);
        assert_eq!(
            m.renderer.borrow().attr(head_check, "aria-checked"),
            Some("true")
        );
        RecordingRenderer::fire(&m.renderer, head_check, "click");
        assert!(selection.get().is_empty());
    }

    #[test]
    fn cell_spans_become_colspan_and_rowspan() {
        let m = mount(
            |r| {
                table(
                    r,
                    TableProps::new(vec!["A", "B"], Vec::new()).cells(vec![
                        vec![TableCell::new("Wide").span(2, 1)],
                        vec![TableCell::new("Tall").span(1, 2), TableCell::new("x")],
                    ]),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let first = r.children(body_row(&r, m.root, 0))[0];
        assert_eq!(r.attr(first, "colspan"), Some("2"));
        assert_eq!(r.attr(first, "rowspan"), None);
        let tall = r.children(body_row(&r, m.root, 1))[0];
        assert_eq!(r.attr(tall, "rowspan"), Some("2"));
        assert_eq!(r.attr(tall, "colspan"), None);
    }

    #[test]
    fn sticky_header_wraps_the_table_in_a_scrolling_container() {
        let m = mount(
            |r| {
                table(
                    r,
                    TableProps::new(vec!["A"], vec![vec!["1"]]).sticky_header(),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert!(crate::util::has_class_attr(
            &r,
            m.root,
            "penoos-table-scroll"
        ));
        let inner = r.children(m.root)[0];
        assert_eq!(r.tag(inner), Some("table"));
        assert!(crate::util::has_class_attr(
            &r,
            inner,
            "penoos-table--sticky"
        ));
    }
}
