//! Semantic table.

use crate::util::{el, text_in};
use penoos_view::{append_child, Renderer, Shared};

/// Table props.
pub struct TableProps {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}
impl TableProps {
    pub fn new(headers: Vec<&str>, rows: Vec<Vec<&str>>) -> Self {
        Self {
            headers: headers.into_iter().map(str::to_owned).collect(),
            rows: rows
                .into_iter()
                .map(|row| row.into_iter().map(str::to_owned).collect())
                .collect(),
        }
    }
}

/// Builds a semantic table.
pub fn table<R: Renderer>(r: &Shared<R>, props: TableProps) -> R::Node {
    let table = el(r, "table", &[("class", "penoos-table")]);
    let thead = el(r, "thead", &[]);
    let tr = el(r, "tr", &[]);
    for h in props.headers {
        let th = el(r, "th", &[("scope", "col")]);
        text_in(r, &th, &h);
        append_child(r, &tr, &th)
    }
    append_child(r, &thead, &tr);
    append_child(r, &table, &thead);
    let tbody = el(r, "tbody", &[]);
    for row in props.rows {
        let tr = el(r, "tr", &[]);
        for cell in row {
            let td = el(r, "td", &[]);
            text_in(r, &td, &cell);
            append_child(r, &tr, &td)
        }
        append_child(r, &tbody, &tr)
    }
    append_child(r, &table, &tbody);
    table
}
