//! Data table: a semantic table with typed rows, sortable columns, and an empty-state row.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `columns` | required | [`DataColumn`]s: header text, a cell renderer, and an optional comparison that makes the column sortable. |
//! | `rows` | required | Typed rows. Each column renders one cell from a row. |
//! | `caption` | none | Names the table for assistive technology. |
//! | `sort` | internal | A `Model<Option<Sort>>`. Reactive: changing it re-orders the rows and updates `aria-sort`. |
//! | `empty_message` | `No results.` | Shown in one row spanning every column when `rows` is empty. |
//!
//! Sorting: pressing a sortable header's button sorts ascending; pressing it again sorts
//! descending. Choosing another column starts ascending there. The sort is stable. Escape on the
//! button of the sorted column clears the sort, which returns the rows to their original order.
//!
//! Accessibility: header cells are `scope="col"`. A sortable header holds a real `<button>`, so
//! Enter and Space sort it, and its `<th>` carries `aria-sort` (`ascending`, `descending`, or
//! `none`). The arrow glyph is hidden from assistive technology.
//!
//! Out of scope: filtering, column visibility, row selection, pagination, and sorting by several
//! columns. [`data_grid`](crate::data_grid) covers them, so this table stays a simple sortable list.

use std::cmp::Ordering;
use std::rc::Rc;

use penoos_reactive::{effect, Signal};
use penoos_view::{
    add_key_listener, add_listener, append_child, create_text, remove_child, set_text, KeyEvent,
    Model, Renderer, Shared,
};

use crate::util::{bind, bind_attr, el, text_in};

/// The direction of a sorted column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// The active sort: which column, and which way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    /// The index of the sorted column in `columns`.
    pub column: usize,
    /// The direction of the sort.
    pub direction: SortDirection,
}

type Compare<T> = Box<dyn Fn(&T, &T) -> Ordering>;
type Setter<T> = Box<dyn Fn(&mut T, &str)>;
type Check = Box<dyn Fn(&str) -> Result<(), String>>;

/// One column: its header, how to render a row's cell, and how to order rows by it.
pub struct DataColumn<T> {
    header: String,
    cell: Box<dyn Fn(&T) -> String>,
    compare: Option<Compare<T>>,
    setter: Option<Setter<T>>,
    check: Option<Check>,
}

impl<T: 'static> DataColumn<T> {
    /// A column with a `header` whose cells come from `cell`.
    pub fn new(header: &str, cell: impl Fn(&T) -> String + 'static) -> Self {
        Self {
            header: header.to_owned(),
            cell: Box::new(cell),
            compare: None,
            setter: None,
            check: None,
        }
    }

    /// Makes the column editable: `setter` writes the edited text back into the row.
    #[must_use]
    pub fn editable(mut self, setter: impl Fn(&mut T, &str) + 'static) -> Self {
        self.setter = Some(Box::new(setter));
        self
    }

    /// Checks an edited text before it is written. `Err` keeps the editor open and shows the
    /// message next to the cell. A column without a check accepts any text.
    #[must_use]
    pub fn validated(mut self, check: impl Fn(&str) -> Result<(), String> + 'static) -> Self {
        self.check = Some(Box::new(check));
        self
    }

    /// The first problem with `text`, if a check rejects it.
    pub(crate) fn validate(&self, text: &str) -> Result<(), String> {
        match &self.check {
            Some(check) => check(text),
            None => Ok(()),
        }
    }

    /// Whether the column can be edited.
    pub(crate) fn is_editable(&self) -> bool {
        self.setter.is_some()
    }

    /// Writes `text` into `row` through the column's setter. A column that is not editable
    /// leaves the row unchanged.
    pub(crate) fn set_text(&self, row: &mut T, text: &str) {
        if let Some(setter) = &self.setter {
            setter(row, text);
        }
    }

    /// Whether the column can be sorted.
    pub(crate) fn is_sortable(&self) -> bool {
        self.compare.is_some()
    }

    /// Orders two rows by this column, or `None` when the column is not sortable.
    pub(crate) fn order(&self, a: &T, b: &T) -> Option<Ordering> {
        self.compare.as_ref().map(|compare| compare(a, b))
    }

    /// The column's header text.
    pub(crate) fn header(&self) -> &str {
        &self.header
    }

    /// The text this column shows for `row`.
    pub(crate) fn cell_text(&self, row: &T) -> String {
        (self.cell)(row)
    }

    /// Makes the column sortable by `compare`, which orders two rows ascending.
    #[must_use]
    pub fn sortable(mut self, compare: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.compare = Some(Box::new(compare));
        self
    }
}

/// The props of [`data_table`].
pub struct DataTableProps<T> {
    caption: Option<String>,
    columns: Vec<DataColumn<T>>,
    rows: Vec<T>,
    sort: Option<Model<Option<Sort>>>,
    empty_message: String,
}

impl<T: 'static> DataTableProps<T> {
    /// Props for a table with `columns` and typed `rows`.
    pub fn new(columns: Vec<DataColumn<T>>, rows: Vec<T>) -> Self {
        Self {
            caption: None,
            columns,
            rows,
            sort: None,
            empty_message: "No results.".to_owned(),
        }
    }

    /// Sets the caption that names the table.
    #[must_use]
    pub fn caption(mut self, caption: &str) -> Self {
        self.caption = Some(caption.to_owned());
        self
    }

    /// Binds the sort state to the parent's model.
    #[must_use]
    pub fn sort(mut self, sort: Model<Option<Sort>>) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Sets the message shown when there are no rows.
    #[must_use]
    pub fn empty_message(mut self, message: &str) -> Self {
        self.empty_message = message.to_owned();
        self
    }
}

/// Builds a data table.
pub fn data_table<R: Renderer, T: 'static>(r: &Shared<R>, props: DataTableProps<T>) -> R::Node {
    let DataTableProps {
        caption,
        columns,
        rows,
        sort,
        empty_message,
    } = props;
    let sort = sort.unwrap_or_else(|| Model::new(Signal::new(None)));
    let table = el(r, "table", &[("class", "penoos-table penoos-data-table")]);
    if let Some(caption) = &caption {
        let node = el(r, "caption", &[]);
        text_in(r, &node, caption);
        append_child(r, &table, &node);
    }

    let thead = el(r, "thead", &[]);
    let head_row = el(r, "tr", &[]);
    let span = columns.len().max(1).to_string();
    let mut cells = Vec::with_capacity(columns.len());
    let mut compares = Vec::with_capacity(columns.len());
    for (index, column) in columns.into_iter().enumerate() {
        let DataColumn {
            header,
            cell,
            compare,
            ..
        } = column;
        let th = el(r, "th", &[("scope", "col")]);
        if compare.is_some() {
            let button = el(
                r,
                "button",
                &[("type", "button"), ("class", "penoos-data-table__sort")],
            );
            text_in(r, &button, &header);
            let arrow = el(r, "span", &[("aria-hidden", "true")]);
            let arrow_text = create_text(r, "");
            append_child(r, &arrow, &arrow_text);
            append_child(r, &button, &arrow);
            append_child(r, &th, &button);

            let (sort_for_aria, sort_for_arrow, sort_for_click, sort_for_key) =
                (sort, sort, sort, sort);
            bind_attr(r, &th, "aria-sort", move || {
                Some(aria_sort(active_direction(sort_for_aria.get(), index)).to_owned())
            });
            bind(r, &arrow_text, move |r, node| {
                set_text(
                    r,
                    node,
                    arrow_glyph(active_direction(sort_for_arrow.get(), index)),
                );
            });
            add_listener(
                r,
                &button,
                "click",
                Box::new(move || {
                    let current = sort_for_click.get();
                    sort_for_click.set(next_sort(current, index));
                }),
            );
            add_key_listener(r, &button, move |event: &KeyEvent| {
                if event.key == "Escape" && active_direction(sort_for_key.get(), index).is_some() {
                    event.prevent_default();
                    sort_for_key.set(None);
                }
            });
        } else {
            text_in(r, &th, &header);
        }
        append_child(r, &head_row, &th);
        cells.push(cell);
        compares.push(compare);
    }
    append_child(r, &thead, &head_row);
    append_child(r, &table, &thead);

    let tbody = el(r, "tbody", &[]);
    if rows.is_empty() {
        let tr = el(r, "tr", &[]);
        let td = el(
            r,
            "td",
            &[("class", "penoos-data-table__empty"), ("colspan", &span)],
        );
        text_in(r, &td, &empty_message);
        append_child(r, &tr, &td);
        append_child(r, &tbody, &tr);
    } else {
        let rows = Rc::new(rows);
        let row_nodes: Vec<R::Node> = rows
            .iter()
            .map(|row| {
                let tr = el(r, "tr", &[]);
                for cell in &cells {
                    let td = el(r, "td", &[]);
                    text_in(r, &td, &cell(row));
                    append_child(r, &tr, &td);
                }
                tr
            })
            .collect();
        for node in &row_nodes {
            append_child(r, &tbody, node);
        }
        let (shared, body) = (Shared::clone(r), tbody.clone());
        effect(move || {
            let order = sorted_order(&rows, &compares, sort.get());
            for node in &row_nodes {
                remove_child(&shared, &body, node);
            }
            for index in order {
                append_child(&shared, &body, &row_nodes[index]);
            }
        });
    }
    append_child(r, &table, &tbody);
    table
}

pub(crate) fn active_direction(current: Option<Sort>, column: usize) -> Option<SortDirection> {
    current
        .filter(|sort| sort.column == column)
        .map(|sort| sort.direction)
}

pub(crate) fn next_sort(current: Option<Sort>, column: usize) -> Option<Sort> {
    let direction = match active_direction(current, column) {
        Some(SortDirection::Ascending) => SortDirection::Descending,
        _ => SortDirection::Ascending,
    };
    Some(Sort { column, direction })
}

pub(crate) fn aria_sort(direction: Option<SortDirection>) -> &'static str {
    match direction {
        Some(SortDirection::Ascending) => "ascending",
        Some(SortDirection::Descending) => "descending",
        None => "none",
    }
}

fn arrow_glyph(direction: Option<SortDirection>) -> &'static str {
    match direction {
        Some(SortDirection::Ascending) => "▲",
        Some(SortDirection::Descending) => "▼",
        None => "",
    }
}

/// The row indices in display order: the original order, or the sorted order when a column is
/// sorted.
fn sorted_order<T>(rows: &[T], compares: &[Option<Compare<T>>], sort: Option<Sort>) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    if let Some(Sort { column, direction }) = sort {
        if let Some(Some(compare)) = compares.get(column) {
            order.sort_by(|&a, &b| {
                let ordering = compare(&rows[a], &rows[b]);
                match direction {
                    SortDirection::Ascending => ordering,
                    SortDirection::Descending => ordering.reverse(),
                }
            });
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::mount;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};

    struct Person {
        name: &'static str,
        age: u32,
    }

    fn people() -> Vec<Person> {
        vec![
            Person {
                name: "Cy",
                age: 30,
            },
            Person {
                name: "Ada",
                age: 41,
            },
            Person {
                name: "Bo",
                age: 19,
            },
        ]
    }

    fn columns() -> Vec<DataColumn<Person>> {
        vec![
            DataColumn::new("Name", |p: &Person| p.name.to_owned())
                .sortable(|a, b| a.name.cmp(b.name)),
            DataColumn::new("Age", |p: &Person| p.age.to_string())
                .sortable(|a, b| a.age.cmp(&b.age)),
            DataColumn::new("Role", |_: &Person| "member".to_owned()),
        ]
    }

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

    fn child_with_tag(r: &RecordingRenderer, node: RecordedNode, tag: &str) -> RecordedNode {
        *r.children(node)
            .iter()
            .find(|child| r.tag(**child) == Some(tag))
            .expect("child with tag")
    }

    fn header_cells(r: &RecordingRenderer, table: RecordedNode) -> Vec<RecordedNode> {
        let head_row = r.children(child_with_tag(r, table, "thead"))[0];
        r.children(head_row).to_vec()
    }

    fn body_names(r: &RecordingRenderer, table: RecordedNode) -> Vec<String> {
        let tbody = child_with_tag(r, table, "tbody");
        r.children(tbody)
            .iter()
            .map(|row| text(r, r.children(*row)[0]))
            .collect()
    }

    fn sort_button(r: &RecordingRenderer, th: RecordedNode) -> RecordedNode {
        r.children(th)[0]
    }

    fn has_class(r: &RecordingRenderer, node: RecordedNode, class: &str) -> bool {
        r.attr(node, "class")
            .is_some_and(|list| list.split_whitespace().any(|name| name == class))
    }

    #[test]
    fn sortable_headers_have_a_button_and_aria_sort_and_others_do_not() {
        let m = mount(
            |r| data_table(r, DataTableProps::new(columns(), people())),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let headers = header_cells(&r, m.root);
        assert_eq!(r.attr(headers[0], "scope"), Some("col"));
        assert_eq!(r.attr(headers[0], "aria-sort"), Some("none"));
        assert_eq!(r.tag(sort_button(&r, headers[0])), Some("button"));
        assert_eq!(r.attr(headers[2], "aria-sort"), None);
        assert_eq!(text(&r, headers[2]), "Role");
    }

    #[test]
    fn pressing_a_sortable_header_sorts_ascending_then_descending() {
        let m = mount(
            |r| data_table(r, DataTableProps::new(columns(), people())),
            RecordingRenderer::new(),
        );
        assert_eq!(
            body_names(&m.renderer.borrow(), m.root),
            ["Cy", "Ada", "Bo"]
        );

        let button = sort_button(
            &m.renderer.borrow(),
            header_cells(&m.renderer.borrow(), m.root)[0],
        );
        RecordingRenderer::fire(&m.renderer, button, "click");
        {
            let r = m.renderer.borrow();
            assert_eq!(body_names(&r, m.root), ["Ada", "Bo", "Cy"]);
            let th = header_cells(&r, m.root)[0];
            assert_eq!(r.attr(th, "aria-sort"), Some("ascending"));
        }

        RecordingRenderer::fire(&m.renderer, button, "click");
        let r = m.renderer.borrow();
        assert_eq!(body_names(&r, m.root), ["Cy", "Bo", "Ada"]);
        assert_eq!(
            r.attr(header_cells(&r, m.root)[0], "aria-sort"),
            Some("descending")
        );
    }

    #[test]
    fn choosing_another_column_sorts_it_ascending_and_clears_the_first() {
        let m = mount(
            |r| data_table(r, DataTableProps::new(columns(), people())),
            RecordingRenderer::new(),
        );
        let name_button = sort_button(
            &m.renderer.borrow(),
            header_cells(&m.renderer.borrow(), m.root)[0],
        );
        RecordingRenderer::fire(&m.renderer, name_button, "click");
        let age_button = sort_button(
            &m.renderer.borrow(),
            header_cells(&m.renderer.borrow(), m.root)[1],
        );
        RecordingRenderer::fire(&m.renderer, age_button, "click");

        let r = m.renderer.borrow();
        assert_eq!(body_names(&r, m.root), ["Bo", "Cy", "Ada"]);
        let headers = header_cells(&r, m.root);
        assert_eq!(r.attr(headers[0], "aria-sort"), Some("none"));
        assert_eq!(r.attr(headers[1], "aria-sort"), Some("ascending"));
    }

    #[test]
    fn external_sort_model_reorders_rows_reactively() {
        let state = Signal::new(None);
        let model = Model::new(state);
        let m = mount(
            |r| {
                let props = DataTableProps::new(columns(), people()).sort(model);
                data_table(r, props)
            },
            RecordingRenderer::new(),
        );
        state.set(Some(Sort {
            column: 1,
            direction: SortDirection::Descending,
        }));
        let r = m.renderer.borrow();
        assert_eq!(body_names(&r, m.root), ["Ada", "Cy", "Bo"]);
        assert_eq!(
            r.attr(header_cells(&r, m.root)[1], "aria-sort"),
            Some("descending")
        );
    }

    #[test]
    fn empty_rows_show_one_message_row_spanning_every_column() {
        let m = mount(
            |r| {
                let props =
                    DataTableProps::new(columns(), Vec::new()).empty_message("Nothing here");
                data_table(r, props)
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let tbody = child_with_tag(&r, m.root, "tbody");
        let row = r.children(tbody)[0];
        let cell = r.children(row)[0];
        assert_eq!(r.attr(cell, "colspan"), Some("3"));
        assert!(has_class(&r, cell, "penoos-data-table__empty"));
        assert_eq!(text(&r, cell), "Nothing here");
    }

    #[test]
    fn caption_names_the_table_as_its_first_child() {
        let m = mount(
            |r| {
                data_table(
                    r,
                    DataTableProps::new(columns(), people()).caption("People"),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let first = r.children(m.root)[0];
        assert_eq!(r.tag(first), Some("caption"));
        assert_eq!(text(&r, first), "People");
    }

    #[test]
    fn escape_on_a_sorted_header_clears_the_sort() {
        let sort = Model::new(Signal::new(None));
        let m = mount(
            |r| data_table(r, DataTableProps::new(columns(), people()).sort(sort)),
            RecordingRenderer::new(),
        );
        let button = sort_button(
            &m.renderer.borrow(),
            header_cells(&m.renderer.borrow(), m.root)[0],
        );
        RecordingRenderer::fire(&m.renderer, button, "click");
        assert!(sort.get().is_some());
        let escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, button, &escape);
        assert!(escape.is_default_prevented());
        assert_eq!(sort.get(), None);
        assert_eq!(
            body_names(&m.renderer.borrow(), m.root),
            ["Cy", "Ada", "Bo"]
        );
    }

    #[test]
    fn escape_on_an_unsorted_header_is_left_alone() {
        let sort = Model::new(Signal::new(None));
        let m = mount(
            |r| data_table(r, DataTableProps::new(columns(), people()).sort(sort)),
            RecordingRenderer::new(),
        );
        let button = sort_button(
            &m.renderer.borrow(),
            header_cells(&m.renderer.borrow(), m.root)[0],
        );
        let escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, button, &escape);
        assert!(!escape.is_default_prevented());
    }
}
