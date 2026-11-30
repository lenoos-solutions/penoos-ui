//! Data Table component.

use super::table::{table, TableProps};
use penoos_view::{Renderer, Shared};

pub fn data_table<R: Renderer>(r: &Shared<R>, headers: &[&str], rows: &[&[&str]]) -> R::Node {
    table(
        r,
        TableProps::new(
            headers.to_vec(),
            rows.iter().map(|row| row.to_vec()).collect(),
        ),
    )
}
