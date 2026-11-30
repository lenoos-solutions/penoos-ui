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

use crate::util::{el, text_in};
use penoos_view::{append_child, Renderer, Shared};

/// The props of [`table`].
pub struct TableProps {
    /// Column header text.
    pub headers: Vec<String>,
    /// Cell text, one vector per row.
    pub rows: Vec<Vec<String>>,
    caption: Option<String>,
    row_headers: bool,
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
}

/// Builds a semantic table.
pub fn table<R: Renderer>(r: &Shared<R>, props: TableProps) -> R::Node {
    let TableProps {
        headers,
        rows,
        caption,
        row_headers,
    } = props;
    let table = el(r, "table", &[("class", "penoos-table")]);
    if let Some(caption) = &caption {
        let node = el(r, "caption", &[]);
        text_in(r, &node, caption);
        append_child(r, &table, &node);
    }
    let thead = el(r, "thead", &[]);
    let head_row = el(r, "tr", &[]);
    for header in &headers {
        let th = el(r, "th", &[("scope", "col")]);
        text_in(r, &th, header);
        append_child(r, &head_row, &th);
    }
    append_child(r, &thead, &head_row);
    append_child(r, &table, &thead);

    let tbody = el(r, "tbody", &[]);
    for row in &rows {
        let tr = el(r, "tr", &[]);
        for (index, cell) in row.iter().enumerate() {
            let cell_node = if row_headers && index == 0 {
                el(r, "th", &[("scope", "row")])
            } else {
                el(r, "td", &[])
            };
            text_in(r, &cell_node, cell);
            append_child(r, &tr, &cell_node);
        }
        append_child(r, &tbody, &tr);
    }
    append_child(r, &table, &tbody);
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::mount;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};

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
}
