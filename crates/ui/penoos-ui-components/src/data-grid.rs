//! Data grid: a table of typed rows with ARIA grid navigation, a text filter, and pagination.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `columns` | required | [`DataColumn`]s from the data table: a header and the text of each cell. |
//! | `rows` | required | Typed rows. |
//! | `caption` | none | Names the grid for assistive technology. |
//! | `filter` | empty | A `Model<String>`. Keeps the rows where any cell contains the query, ignoring case. Changing it returns to the first page. |
//! | `page` | first page | A `Model<usize>`, zero-based. It is clamped to the last page. |
//! | `page_size` | `10` | Rows per page. Values below 1 are read as 1. |
//!
//! Navigation: the grid is `role="grid"` with `row`, `columnheader`, and `gridcell` roles. One
//! cell is in the tab order (roving `tabindex`). Arrow keys move one cell, Home and End move to the
//! first and last column of the row, and moves stop at the edges. Moving focus to a cell focuses it.
//!
//! Pagination: "Previous page" and "Next page" buttons are disabled at the ends. A status line
//! reads "Page x of y".

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use penoos_ui_platform::{Drag, Pointer, PointerListenerId, PointerPress};
use penoos_ui_reactive::{Signal, effect, on_cleanup, untrack};
use penoos_ui_view::{
    KeyEvent, Model, Renderer, Shared, add_key_listener, add_listener, append_child, create_text,
    focus, remove_attribute, remove_child, set_attribute, set_class, set_style, set_text,
};

/// Marks a leading column that stays in view while the grid scrolls sideways.
const FROZEN_CLASS: &str = "penoos-data-grid__frozen";
/// The width a column header uses before the user resizes it.
const RESIZE_BASE: f64 = 120.0;
/// How far one arrow-key press moves a column edge, in pixels.
const RESIZE_STEP: f64 = 8.0;
/// The narrowest a resized column can be, in pixels.
const RESIZE_MIN: f64 = 40.0;

use crate::data_table::{DataColumn, Sort, SortDirection, aria_sort, next_sort};
use crate::field::{InputKind, TextFieldProps, text_field};
use crate::select::{SelectOption, SelectProps, select};
use crate::util::{el, text_in};

/// The props of [`data_grid`].
pub struct DataGridProps<T, N> {
    caption: Option<String>,
    columns: Vec<DataColumn<T>>,
    rows: Vec<T>,
    filter: Option<Model<String>>,
    page: Option<Model<usize>>,
    page_size: usize,
    page_sizes: Vec<usize>,
    id: String,
    frozen: usize,
    resizable: bool,
    pointer: Option<Rc<dyn Pointer<Target = N>>>,
    virtual_rows: Option<VirtualRows>,
    on_edit: Option<EditHandler>,
    sort: Option<Model<Option<Sort>>>,
    multi: Option<Model<Vec<Sort>>>,
    selection: Option<Model<Vec<usize>>>,
    feed: Option<RowFeed<T>>,
    on_end: Option<EndHandler>,
}

impl<T: 'static, N: Clone + 'static> DataGridProps<T, N> {
    /// Props for a grid with `columns` and typed `rows`. It shows 10 rows per page.
    pub fn new(columns: Vec<DataColumn<T>>, rows: Vec<T>) -> Self {
        Self {
            caption: None,
            columns,
            rows,
            filter: None,
            page: None,
            page_size: 10,
            sort: None,
            multi: None,
            selection: None,
            page_sizes: Vec::new(),
            id: "data-grid".to_owned(),
            frozen: 0,
            resizable: false,
            pointer: None,
            virtual_rows: None,
            on_edit: None,
            feed: None,
            on_end: None,
        }
    }

    /// Binds the sort state to the parent's model. A sortable column header sorts on click.
    #[must_use]
    pub fn sort(mut self, sort: Model<Option<Sort>>) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Binds a list of sort keys, primary first, for sorting by several columns. Clicking a
    /// sortable header adds its column as the last key, then cycles it ascending, descending, and
    /// off. A "Clear sorts" button empties the list. When set, this replaces [`DataGridProps::sort`].
    #[must_use]
    pub fn multi_sort(mut self, keys: Model<Vec<Sort>>) -> Self {
        self.multi = Some(keys);
        self
    }

    /// Adds a checkbox to each row and a select-all checkbox to the header. The model holds the
    /// positions in `rows` of the selected rows, in ascending order.
    #[must_use]
    pub fn selection(mut self, selection: Model<Vec<usize>>) -> Self {
        self.selection = Some(selection);
        self
    }

    /// Sets the caption that names the grid.
    #[must_use]
    pub fn caption(mut self, caption: &str) -> Self {
        self.caption = Some(caption.to_owned());
        self
    }

    /// Binds the filter query to the parent's model.
    #[must_use]
    pub fn filter(mut self, query: Model<String>) -> Self {
        self.filter = Some(query);
        self
    }

    /// Binds the current page, zero-based, to the parent's model.
    #[must_use]
    pub fn page(mut self, page: Model<usize>) -> Self {
        self.page = Some(page);
        self
    }

    /// Sets the number of rows per page. Values below 1 are read as 1.
    #[must_use]
    pub fn page_size(mut self, size: usize) -> Self {
        self.page_size = size;
        self
    }

    /// Offers these page sizes in a "Rows per page" select. The first page is shown again when the
    /// size changes.
    #[must_use]
    pub fn page_sizes(mut self, sizes: &[usize]) -> Self {
        self.page_sizes = sizes.to_vec();
        self
    }

    /// Sets the id prefix of the grid's own controls, so two grids on one page do not clash.
    #[must_use]
    pub fn frozen_columns(mut self, count: usize) -> Self {
        self.frozen = count;
        self
    }

    /// Adds a resize handle to each column header. Focus a handle and press ArrowLeft or
    /// ArrowRight to narrow or widen its column. With [`DataGridProps::pointer`], a press on a
    /// handle and a drag resize the column too.
    #[must_use]
    pub fn resizable(mut self) -> Self {
        self.resizable = true;
        self
    }

    /// Renders only the rows of the page that are in view, with `overscan` rows beyond each edge.
    /// Heights are in pixels: `row_height` for one row and `viewport_height` for the scroll area.
    /// `scroll_top` holds the scroll position of the grid's scroll container, which the host sets
    /// from the scroll event. The grid's root becomes the scroll container with that height.
    /// Scrolling rebuilds the rendered rows, so keyboard focus moves back to the first cell.
    #[must_use]
    pub fn virtualized(
        mut self,
        row_height: f64,
        viewport_height: f64,
        scroll_top: Signal<f64>,
    ) -> Self {
        self.virtual_rows = Some(VirtualRows {
            row_height,
            viewport: viewport_height,
            scroll_top,
        });
        self
    }

    /// Runs when an edit is committed with Enter, with the row's position in the rows given to the
    /// grid, the data column, and the new text. Escape cancels an edit without calling it.
    #[must_use]
    pub fn on_edit(mut self, handler: impl FnMut(usize, usize, &str) + 'static) -> Self {
        self.on_edit = Some(Rc::new(RefCell::new(Box::new(handler))));
        self
    }

    /// Takes the rows from `feed`, so the host can append rows to them. The `rows` given to
    /// [`DataGridProps::new`] are then ignored.
    #[must_use]
    pub fn feed(mut self, feed: RowFeed<T>) -> Self {
        self.feed = Some(feed);
        self
    }

    /// Runs when the rendered rows reach the end of the rows: on the last page, at the bottom of
    /// the rendered window. It runs once per change in the number of rows, and not again until
    /// the rows grow. It runs while the grid is updating, so it only requests the next batch (for
    /// example by starting a fetch). The host appends the rows to the [`RowFeed`] later, from its
    /// own task.
    #[must_use]
    pub fn on_end(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_end = Some(Rc::new(RefCell::new(Box::new(handler))));
        self
    }

    /// Lets a pointer drag on a resize handle change its column's width, through the `pointer`
    /// port. The grid stops following the drag when the pointer is released.
    #[must_use]
    pub fn pointer(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.pointer = Some(pointer);
        self
    }

    /// Sets the id prefix of the grid's own controls, so two grids on one page do not clash.
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        self.id = id.to_owned();
        self
    }
}

/// Which rows of a filtered set a page shows, after the page is clamped to the last page.
#[derive(Debug, PartialEq, Eq)]
struct PageWindow {
    page: usize,
    count: usize,
    range: Range<usize>,
}

/// The positions in `rows` of the rows that match `query`. An empty query matches every row.
fn matching_rows<T: 'static>(rows: &[T], columns: &[DataColumn<T>], query: &str) -> Vec<usize> {
    let needle = query.trim().to_lowercase();
    rows.iter()
        .enumerate()
        .filter(|(_, row)| {
            needle.is_empty()
                || columns
                    .iter()
                    .any(|column| column.cell_text(row).to_lowercase().contains(&needle))
        })
        .map(|(index, _)| index)
        .collect()
}

/// The window of `total` rows that `page` shows, with `page_size` rows per page.
fn page_window(total: usize, page_size: usize, page: usize) -> PageWindow {
    let size = page_size.max(1);
    let count = total.div_ceil(size).max(1);
    let page = page.min(count - 1);
    let start = page * size;
    let end = (start + size).min(total);
    PageWindow {
        page,
        count,
        range: start..end,
    }
}

/// The positions of `matches` in the order the sort keys ask for. The first key is the primary
/// one, and later keys break its ties. Keys on columns that cannot be sorted are skipped. The sort
/// is stable, and descending reverses its key's comparison.
fn sorted_positions<T: 'static>(
    rows: &[T],
    columns: &[DataColumn<T>],
    mut matches: Vec<usize>,
    keys: &[Sort],
) -> Vec<usize> {
    let usable: Vec<(&DataColumn<T>, SortDirection)> = keys
        .iter()
        .filter_map(|key| {
            let column = columns.get(key.column)?;
            column.is_sortable().then_some((column, key.direction))
        })
        .collect();
    if usable.is_empty() {
        return matches;
    }
    matches.sort_by(|&a, &b| {
        for (column, direction) in &usable {
            let ordering = column
                .order(&rows[a], &rows[b])
                .unwrap_or(std::cmp::Ordering::Equal);
            let ordering = match direction {
                SortDirection::Ascending => ordering,
                SortDirection::Descending => ordering.reverse(),
            };
            if ordering != std::cmp::Ordering::Equal {
                return ordering;
            }
        }
        std::cmp::Ordering::Equal
    });
    matches
}

/// The sort keys after a click on `column`. A column with no key gets an ascending key at the end.
/// Its key then turns descending in place, and the next click removes it.
fn cycle_sort(keys: &[Sort], column: usize) -> Vec<Sort> {
    let mut next = keys.to_vec();
    match keys.iter().position(|key| key.column == column) {
        None => next.push(Sort {
            column,
            direction: SortDirection::Ascending,
        }),
        Some(at) if keys[at].direction == SortDirection::Ascending => {
            next[at].direction = SortDirection::Descending;
        }
        Some(at) => {
            next.remove(at);
        }
    }
    next
}

/// The direction of `column` in the sort keys, if it has a key.
fn direction_in(keys: &[Sort], column: usize) -> Option<SortDirection> {
    keys.iter()
        .find(|key| key.column == column)
        .map(|key| key.direction)
}

/// A click on a sortable header, in single-sort or multi-sort mode.
fn click_sort(multi: Option<Model<Vec<Sort>>>, single: Model<Option<Sort>>, column: usize) {
    match multi {
        Some(keys) => keys.set(cycle_sort(&keys.get(), column)),
        None => single.set(next_sort(single.get(), column)),
    }
}

/// The cell that a navigation key moves to from `current`, or `None` for other keys and for a grid
/// with no cells. `current` is clamped to the grid first.
fn step(current: (usize, usize), key: &str, rows: usize, columns: usize) -> Option<(usize, usize)> {
    if rows == 0 || columns == 0 {
        return None;
    }
    let (row, column) = (current.0.min(rows - 1), current.1.min(columns - 1));
    match key {
        "ArrowLeft" => Some((row, column.saturating_sub(1))),
        "ArrowRight" => Some((row, (column + 1).min(columns - 1))),
        "ArrowUp" => Some((row.saturating_sub(1), column)),
        "ArrowDown" => Some(((row + 1).min(rows - 1), column)),
        "Home" => Some((row, 0)),
        "End" => Some((row, columns - 1)),
        _ => None,
    }
}

/// Rows the host can append to while a grid shows them, for infinite loading. Clones share the
/// same rows.
pub struct RowFeed<T> {
    rows: Rc<RefCell<Vec<T>>>,
    revision: Signal<u64>,
}

impl<T> Clone for RowFeed<T> {
    fn clone(&self) -> Self {
        Self {
            rows: Rc::clone(&self.rows),
            revision: self.revision,
        }
    }
}

impl<T> RowFeed<T> {
    /// A feed that starts with `rows`.
    pub fn new(rows: Vec<T>) -> Self {
        Self {
            rows: Rc::new(RefCell::new(rows)),
            revision: Signal::new(0),
        }
    }

    /// Adds `more` after the rows already in the feed and rebuilds the grid.
    pub fn append(&self, more: Vec<T>) {
        self.rows.borrow_mut().extend(more);
        self.revision.set(self.revision.get() + 1);
    }

    /// The number of rows in the feed.
    pub fn len(&self) -> usize {
        self.rows.borrow().len()
    }

    /// Whether the feed has no rows.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Rows rendered beyond each edge of the viewport, so a fast scroll does not show blank space.
const OVERSCAN: usize = 3;

/// Pixel geometry for a virtualized grid, and the scroll offset the host keeps up to date.
#[derive(Clone)]
struct VirtualRows {
    row_height: f64,
    viewport: f64,
    scroll_top: Signal<f64>,
}

/// The scroll offset that brings `row` fully into the viewport. The offset stays put when the row
/// is already visible.
fn scroll_to_show(row: usize, geometry: &VirtualRows) -> f64 {
    let top = row as f64 * geometry.row_height;
    let bottom = top + geometry.row_height;
    let current = geometry.scroll_top.get();
    if top < current {
        top
    } else if bottom > current + geometry.viewport {
        bottom - geometry.viewport
    } else {
        current
    }
}

/// The rows of a page that fall in the viewport at `scroll_top`, plus `overscan` rows on each side.
/// The range is always inside `0..total`, and it holds at least one row when `total` is not zero.
fn visible_window(
    total: usize,
    row_height: f64,
    viewport: f64,
    scroll_top: f64,
    overscan: usize,
) -> Range<usize> {
    if total == 0 {
        return 0..0;
    }
    let height = row_height.max(1.0);
    let top = scroll_top.max(0.0);
    let first = ((top / height).floor() as usize).min(total - 1);
    let last = ((top + viewport.max(0.0)) / height).ceil() as usize;
    let start = first.saturating_sub(overscan);
    let end = (last.max(first + 1) + overscan).min(total);
    start..end.max(start)
}

/// Called with the row's position in the rows given to the grid, the data column, and the new text.
type EditHandler = Rc<RefCell<Box<dyn FnMut(usize, usize, &str)>>>;
type EndHandler = Rc<RefCell<Box<dyn FnMut()>>>;

/// The text node of each rendered cell, row by row. A selection checkbox has none.
type CellTexts<N> = Vec<Vec<Option<N>>>;

/// Nodes keyed by the row or column position they belong to.
type Indexed<N> = Vec<(usize, N)>;

/// Resizes a column while a pointer drag starts on its handle. A press on a handle starts a drag
/// from the column's current width. Moves change the width, and the release ends the drag. Only one
/// drag runs at a time.
fn resize_by_drag<N: Clone + 'static>(
    pointer: Rc<dyn Pointer<Target = N>>,
    splitters: Rc<RefCell<Indexed<N>>>,
    widths: Signal<Vec<Option<f64>>>,
) {
    let active: Rc<RefCell<Option<PointerListenerId>>> = Rc::default();
    let press_pointer = Rc::clone(&pointer);
    let press_active = Rc::clone(&active);
    let press_id = pointer.listen(Box::new(move |press: &PointerPress<N>| {
        let hit = splitters
            .borrow()
            .iter()
            .find(|(_, handle)| press_pointer.contains(handle, &press.target))
            .map(|(index, _)| *index);
        let Some(index) = hit else {
            return;
        };
        if let Some(previous) = press_active.borrow_mut().take() {
            press_pointer.unlisten(previous);
        }
        let start_x = press.x;
        let base = widths.get()[index].unwrap_or(RESIZE_BASE);
        let (drag_pointer, drag_active) = (Rc::clone(&press_pointer), Rc::clone(&press_active));
        let id = press_pointer.listen_drag(Box::new(move |event: &Drag| match *event {
            Drag::Move { x, .. } => {
                let mut all = widths.get();
                all[index] = Some((base + (x - start_x)).max(RESIZE_MIN));
                widths.set(all);
            }
            Drag::End { .. } => {
                if let Some(id) = drag_active.borrow_mut().take() {
                    drag_pointer.unlisten(id);
                }
            }
        }));
        *press_active.borrow_mut() = Some(id);
    }));
    let _ = on_cleanup(move || {
        if let Some(id) = active.take() {
            pointer.unlisten(id);
        }
        pointer.unlisten(press_id);
    });
}

/// Builds a data grid.
pub fn data_grid<R: Renderer, T: 'static>(
    r: &Shared<R>,
    props: DataGridProps<T, R::Node>,
) -> R::Node {
    let DataGridProps {
        caption,
        columns,
        rows,
        filter,
        page,
        page_size,
        page_sizes,
        id,
        frozen,
        resizable,
        pointer,
        virtual_rows,
        on_edit,
        sort,
        multi,
        selection,
        feed,
        on_end,
    } = props;
    let size = Signal::new(page_size.max(1));
    let filter = filter.unwrap_or_else(|| Model::new(Signal::new(String::new())));
    let page = page.unwrap_or_else(|| Model::new(Signal::new(0)));
    let sort = sort.unwrap_or_else(|| Model::new(Signal::new(None)));
    let keys: Rc<dyn Fn() -> Vec<Sort>> = match multi {
        Some(keys) => Rc::new(move || keys.get()),
        None => Rc::new(move || sort.get().into_iter().collect()),
    };
    let selectable = selection.is_some();
    let selection = selection.unwrap_or_else(|| Model::new(Signal::new(Vec::new())));
    let columns = Rc::new(columns);
    let (rows, revision) = match feed {
        Some(feed) => (feed.rows, feed.revision),
        None => (Rc::new(RefCell::new(rows)), Signal::new(0u64)),
    };
    let cells: Rc<RefCell<Vec<Vec<R::Node>>>> = Rc::default();
    let active = Signal::new((0usize, 0usize));
    let visible: Rc<RefCell<Vec<usize>>> = Rc::default();
    // Cell positions (`active`, `editing`, `restore`) are page positions. `cells` holds only the
    // rendered rows, which start at this page position.
    let first_rendered: Rc<Cell<usize>> = Rc::default();
    // The row count `on_end` last ran for, so it runs once per change in the number of rows.
    let requested_rows: Rc<Cell<usize>> = Rc::new(Cell::new(usize::MAX));
    let row_checks: Rc<RefCell<Indexed<R::Node>>> = Rc::default();
    let sort_headers: Rc<RefCell<Indexed<R::Node>>> = Rc::default();
    let header_cells: Rc<RefCell<Indexed<R::Node>>> = Rc::default();
    let splitters: Rc<RefCell<Indexed<R::Node>>> = Rc::default();
    // Bumped to rebuild the rows after an edit. The edit itself is written to `rows` first.
    let editing: Signal<Option<(usize, usize)>> = Signal::new(None);
    // Set by the editor when it handles a key, so the same key does not also reach the grid.
    let just_closed = Rc::new(Cell::new(false));
    // The cell to focus after the next rebuild, set when an edit ends.
    let restore: Rc<Cell<Option<(usize, usize)>>> = Rc::default();
    // Per rendered row, the text node of each cell (None for the selection checkbox), and the
    // rows' positions in `rows`.
    let texts: Rc<RefCell<CellTexts<R::Node>>> = Rc::default();
    let rendered_rows: Rc<RefCell<Vec<usize>>> = Rc::default();
    // Each committed edit: the row's position in the rows, the data column, and the text it
    // replaced. Ctrl+Z restores the most recent one.
    let history: Rc<RefCell<Vec<(usize, usize, String)>>> = Rc::default();
    let widths = Signal::new(vec![None::<f64>; columns.len()]);

    let root = el(r, "div", &[("class", "penoos-data-grid")]);
    if let Some(geometry) = &virtual_rows {
        set_style(r, &root, "overflow-y", "auto");
        set_style(
            r,
            &root,
            "max-block-size",
            &format!("{}px", geometry.viewport),
        );
    }
    let table = el(
        r,
        "table",
        &[
            ("role", "grid"),
            ("class", "penoos-table penoos-data-grid__table"),
        ],
    );
    if let Some(caption) = &caption {
        let node = el(r, "caption", &[]);
        text_in(r, &node, caption);
        append_child(r, &table, &node);
    }
    let head = el(r, "thead", &[]);
    let head_row = el(r, "tr", &[("role", "row")]);
    let select_all = selectable.then(|| {
        let th = el(r, "th", &[("role", "columnheader"), ("scope", "col")]);
        let check = el(
            r,
            "button",
            &[
                ("type", "button"),
                ("role", "checkbox"),
                ("aria-label", "Select all rows on this page"),
                ("aria-checked", "false"),
            ],
        );
        append_child(r, &th, &check);
        append_child(r, &head_row, &th);
        add_listener(
            r,
            &check,
            "click",
            Box::new({
                let visible = Rc::clone(&visible);
                move || toggle_all(selection, &visible.borrow())
            }),
        );
        check
    });
    for (index, column) in columns.iter().enumerate() {
        let th = el(r, "th", &[("role", "columnheader"), ("scope", "col")]);
        if column.is_sortable() {
            let button = el(r, "button", &[("type", "button")]);
            text_in(r, &button, column.header());
            append_child(r, &th, &button);
            add_listener(
                r,
                &button,
                "click",
                Box::new(move || click_sort(multi, sort, index)),
            );
            sort_headers.borrow_mut().push((index, th.clone()));
        } else {
            text_in(r, &th, column.header());
        }
        if index < frozen {
            set_class(r, &th, FROZEN_CLASS, true);
        }
        if resizable {
            let handle = el(
                r,
                "span",
                &[
                    ("role", "separator"),
                    ("tabindex", "0"),
                    ("aria-orientation", "vertical"),
                    ("aria-label", &format!("Resize {}", column.header())),
                    ("class", "penoos-data-grid__splitter"),
                ],
            );
            add_key_listener(r, &handle, move |event: &KeyEvent| {
                let step = match event.key.as_str() {
                    "ArrowLeft" => -RESIZE_STEP,
                    "ArrowRight" => RESIZE_STEP,
                    _ => return,
                };
                event.prevent_default();
                let mut all = widths.get();
                let base = all[index].unwrap_or(RESIZE_BASE);
                all[index] = Some((base + step).max(RESIZE_MIN));
                widths.set(all);
            });
            splitters.borrow_mut().push((index, handle.clone()));
            append_child(r, &th, &handle);
        }
        header_cells.borrow_mut().push((index, th.clone()));
        append_child(r, &head_row, &th);
    }
    append_child(r, &head, &head_row);
    append_child(r, &table, &head);
    let body = el(r, "tbody", &[]);
    append_child(r, &table, &body);
    append_child(r, &root, &table);
    if let Some(pointer) = pointer {
        resize_by_drag(pointer, Rc::clone(&splitters), widths);
    }
    {
        let (r, cells) = (Shared::clone(r), Rc::clone(&header_cells));
        effect(move || {
            let all = widths.get();
            for (index, th) in cells.borrow().iter() {
                match all.get(*index).copied().flatten() {
                    Some(px) => set_style(&r, th, "inline-size", &format!("{px}px")),
                    None => set_style(&r, th, "inline-size", ""),
                }
            }
        });
    }

    let pager = el(r, "div", &[("class", "penoos-data-grid__pager")]);
    let previous = el(
        r,
        "button",
        &[("type", "button"), ("aria-label", "Previous page")],
    );
    text_in(r, &previous, "Previous");
    let status = el(
        r,
        "span",
        &[
            ("class", "penoos-data-grid__status"),
            ("aria-live", "polite"),
        ],
    );
    let status_text = create_text(r, "");
    append_child(r, &status, &status_text);
    let next = el(
        r,
        "button",
        &[("type", "button"), ("aria-label", "Next page")],
    );
    text_in(r, &next, "Next");
    append_child(r, &pager, &previous);
    append_child(r, &pager, &status);
    append_child(r, &pager, &next);
    if !page_sizes.is_empty() {
        let choices = page_sizes
            .iter()
            .map(|size| SelectOption::new(&size.to_string(), &size.to_string()))
            .collect();
        let chosen = Model::new(Signal::new(size.get().to_string()));
        let picker = select(
            r,
            SelectProps::new(&format!("{id}-page-size"), "Rows per page", chosen).options(choices),
        );
        append_child(r, &pager, &picker);
        effect(move || {
            if let Ok(wanted) = chosen.get().parse::<usize>() {
                let wanted = wanted.max(1);
                if untrack(|| size.get()) != wanted {
                    size.set(wanted);
                    page.set(0);
                }
            }
        });
    }
    let jump = Model::new(Signal::new(String::new()));
    let jump_field = text_field(
        r,
        TextFieldProps::new(&format!("{id}-jump"), "Page number", jump).kind(InputKind::Number),
    );
    append_child(r, &pager, &jump_field);
    let go = el(r, "button", &[("type", "button")]);
    text_in(r, &go, "Go");
    append_child(r, &pager, &go);
    if let Some(sort_keys) = multi {
        let clear = el(r, "button", &[("type", "button")]);
        text_in(r, &clear, "Clear sorts");
        append_child(r, &pager, &clear);
        add_listener(
            r,
            &clear,
            "click",
            Box::new(move || sort_keys.set(Vec::new())),
        );
    }
    add_listener(
        r,
        &go,
        "click",
        Box::new(move || {
            if let Ok(number) = jump.get().trim().parse::<usize>() {
                page.set(number.saturating_sub(1));
            }
        }),
    );
    append_child(r, &root, &pager);

    // A new query starts again on the first page.
    let query_for_reset = filter;
    let page_for_reset = page;
    effect(move || {
        let _ = query_for_reset.get();
        page_for_reset.set(0);
    });

    let keyed = Shared::clone(r);
    let offset = usize::from(selectable);
    let handle_key: Rc<dyn Fn(&KeyEvent)> = {
        let (cells, columns, rows, texts, rendered_rows, restore, just_closed, on_edit, history) = (
            Rc::clone(&cells),
            Rc::clone(&columns),
            Rc::clone(&rows),
            Rc::clone(&texts),
            Rc::clone(&rendered_rows),
            Rc::clone(&restore),
            Rc::clone(&just_closed),
            on_edit.clone(),
            Rc::clone(&history),
        );
        let (first, visible, geometry) = (
            Rc::clone(&first_rendered),
            Rc::clone(&visible),
            virtual_rows.clone(),
        );
        let handler: Rc<dyn Fn(&KeyEvent)> = Rc::new(move |event: &KeyEvent| {
            // The key that closed an editor also reaches the grid while bubbling. Skip it once.
            if editing.get().is_none()
                && (event.ctrl || event.meta)
                && !event.shift
                && event.key.eq_ignore_ascii_case("z")
            {
                event.prevent_default();
                if let Some((index, data_column, text)) = history.borrow_mut().pop() {
                    if let Some(column) = columns.get(data_column) {
                        column.set_text(&mut rows.borrow_mut()[index], &text);
                    }
                    if let Some(handler) = &on_edit {
                        (handler.borrow_mut())(index, data_column, &text);
                    }
                    revision.set(revision.get() + 1);
                }
                return;
            }
            if just_closed.replace(false) || editing.get().is_some() {
                return;
            }
            let (row, col) = active.get();
            if event.key == "Enter" {
                let Some(data_column) = col.checked_sub(offset) else {
                    return;
                };
                let Some(column) = columns.get(data_column) else {
                    return;
                };
                if !column.is_editable() {
                    return;
                }
                let Some(rel) = row.checked_sub(first.get()) else {
                    return;
                };
                let Some(index) = rendered_rows.borrow().get(rel).copied() else {
                    return;
                };
                let cell_parts = (
                    cells
                        .borrow()
                        .get(rel)
                        .and_then(|cells| cells.get(col))
                        .cloned(),
                    texts
                        .borrow()
                        .get(rel)
                        .and_then(|cells| cells.get(col))
                        .cloned()
                        .flatten(),
                );
                let (Some(td), Some(text)) = cell_parts else {
                    return;
                };
                event.prevent_default();
                let current = column.cell_text(&rows.borrow()[index]);
                remove_child(&keyed, &td, &text);
                let input = el(
                    &keyed,
                    "input",
                    &[
                        ("type", "text"),
                        ("class", "penoos-data-grid__editor"),
                        ("aria-label", column.header()),
                    ],
                );
                keyed.borrow_mut().write_value(&input, &current);
                append_child(&keyed, &td, &input);
                editing.set(Some((row, col)));

                let (rows, columns, on_edit) =
                    (Rc::clone(&rows), Rc::clone(&columns), on_edit.clone());
                let (restore, closed, editor, history) = (
                    Rc::clone(&restore),
                    Rc::clone(&just_closed),
                    Shared::clone(&keyed),
                    Rc::clone(&history),
                );
                let input_node = input.clone();
                let cell = td.clone();
                let mut problem: Option<R::Node> = None;
                add_key_listener(&keyed, &input, move |key: &KeyEvent| {
                    if key.key != "Enter" && key.key != "Escape" {
                        return;
                    }
                    key.prevent_default();
                    closed.set(true);
                    if key.key == "Enter" {
                        let value = editor.borrow().read_value(&input_node);
                        if let Err(message) = columns[data_column].validate(&value) {
                            set_attribute(&editor, &input_node, "aria-invalid", "true");
                            show_problem(&editor, &cell, &mut problem, &message);
                            return;
                        }
                        let previous = columns[data_column].cell_text(&rows.borrow()[index]);
                        history.borrow_mut().push((index, data_column, previous));
                        columns[data_column].set_text(&mut rows.borrow_mut()[index], &value);
                        if let Some(handler) = &on_edit {
                            (handler.borrow_mut())(index, data_column, &value);
                        }
                    }
                    editing.set(None);
                    restore.set(Some((row, col)));
                    revision.set(revision.get() + 1);
                });
                focus(&keyed, &input);
                return;
            }
            let row_count = visible.borrow().len();
            let column_count = offset + columns.len();
            let Some(next) = step(active.get(), &event.key, row_count, column_count) else {
                return;
            };
            event.prevent_default();
            active.set(next);
            let grid = cells.borrow();
            if let Some(rel) = next
                .0
                .checked_sub(first.get())
                .filter(|rel| *rel < grid.len())
            {
                for (row_index, row) in grid.iter().enumerate() {
                    for (column_index, cell) in row.iter().enumerate() {
                        let tab = if (row_index, column_index) == (rel, next.1) {
                            "0"
                        } else {
                            "-1"
                        };
                        set_attribute(&keyed, cell, "tabindex", tab);
                    }
                }
                if let Some(cell) = grid[rel].get(next.1) {
                    focus(&keyed, cell);
                }
                return;
            }
            drop(grid);
            // The target row is not rendered. Scrolling to it rebuilds the rows and focuses it.
            if let Some(geometry) = &geometry {
                restore.set(Some(next));
                geometry.scroll_top.set(scroll_to_show(next.0, geometry));
            }
        });
        handler
    };

    let rendered: Rc<RefCell<Vec<R::Node>>> = Rc::default();
    {
        let (r, body, cells, columns, rows) = (
            Shared::clone(r),
            body.clone(),
            Rc::clone(&cells),
            Rc::clone(&columns),
            Rc::clone(&rows),
        );
        let (previous, next, status_text, rendered) = (
            previous.clone(),
            next.clone(),
            status_text.clone(),
            Rc::clone(&rendered),
        );
        let (texts, rendered_rows, restore) = (
            Rc::clone(&texts),
            Rc::clone(&rendered_rows),
            Rc::clone(&restore),
        );
        let (row_checks, visible, keys_for_rows) = (
            Rc::clone(&row_checks),
            Rc::clone(&visible),
            Rc::clone(&keys),
        );
        let open_editor = Rc::clone(&handle_key);
        let (on_end, requested_rows, first_rendered) = (
            on_end.clone(),
            Rc::clone(&requested_rows),
            Rc::clone(&first_rendered),
        );
        effect(move || {
            let _ = revision.get();
            let rows_now = rows.borrow();
            let query = filter.get();
            let matches = matching_rows(&rows_now, &columns, &query);
            let found = matches.len();
            let ordered = sorted_positions(&rows_now, &columns, matches, &keys_for_rows());
            let window = page_window(ordered.len(), size.get(), page.get());
            if window.page != page.get() {
                page.set(window.page);
            }
            for row in rendered.borrow_mut().drain(..) {
                remove_child(&r, &body, &row);
            }
            cells.borrow_mut().clear();
            texts.borrow_mut().clear();
            rendered_rows.borrow_mut().clear();
            row_checks.borrow_mut().clear();
            let page_rows: Vec<usize> = ordered[window.range.clone()].to_vec();
            // Selection changes update the checkboxes in place. A rebuild would lose focus.
            let chosen = untrack(|| selection.get());
            let shown = match &virtual_rows {
                Some(geometry) => visible_window(
                    page_rows.len(),
                    geometry.row_height,
                    geometry.viewport,
                    geometry.scroll_top.get(),
                    OVERSCAN,
                ),
                None => 0..page_rows.len(),
            };
            if let Some(geometry) = &virtual_rows {
                set_attribute(
                    &r,
                    &table,
                    "aria-rowcount",
                    &(page_rows.len() + 1).to_string(),
                );
                let spacer = spacer_row(&r, shown.start, geometry.row_height);
                append_child(&r, &body, &spacer);
                rendered.borrow_mut().push(spacer);
            }
            for (page_pos, &index) in page_rows
                .iter()
                .enumerate()
                .take(shown.end)
                .skip(shown.start)
            {
                let tr = el(
                    &r,
                    "tr",
                    &[
                        ("role", "row"),
                        ("aria-rowindex", &(page_pos + 2).to_string()),
                    ],
                );
                let mut row_cells = Vec::with_capacity(columns.len() + 1);
                let mut row_texts: Vec<Option<R::Node>> = Vec::with_capacity(columns.len() + 1);
                if selectable {
                    let td = el(&r, "td", &[("role", "gridcell"), ("tabindex", "-1")]);
                    let check = el(
                        &r,
                        "button",
                        &[
                            ("type", "button"),
                            ("role", "checkbox"),
                            ("aria-label", &format!("Select row {}", index + 1)),
                            ("aria-checked", checked_word(chosen.contains(&index))),
                        ],
                    );
                    add_listener(
                        &r,
                        &check,
                        "click",
                        Box::new(move || toggle_row(selection, index)),
                    );
                    append_child(&r, &td, &check);
                    append_child(&r, &tr, &td);
                    row_checks.borrow_mut().push((index, check));
                    row_cells.push(td);
                    row_texts.push(None);
                }
                for (position, column) in columns.iter().enumerate() {
                    let td = el(&r, "td", &[("role", "gridcell"), ("tabindex", "-1")]);
                    if position < frozen {
                        set_class(&r, &td, FROZEN_CLASS, true);
                    }
                    let text = create_text(&r, &column.cell_text(&rows_now[index]));
                    append_child(&r, &td, &text);
                    let (row_pos, col_pos) = (page_pos, position + offset);
                    let (open, target) = (Rc::clone(&open_editor), active);
                    add_listener(
                        &r,
                        &td,
                        "dblclick",
                        Box::new(move || {
                            target.set((row_pos, col_pos));
                            open(&KeyEvent::new("Enter"));
                        }),
                    );
                    append_child(&r, &tr, &td);
                    row_cells.push(td);
                    row_texts.push(Some(text));
                }
                append_child(&r, &body, &tr);
                rendered.borrow_mut().push(tr);
                cells.borrow_mut().push(row_cells);
                texts.borrow_mut().push(row_texts);
                rendered_rows.borrow_mut().push(index);
            }
            if let Some(geometry) = &virtual_rows {
                let below = page_rows.len() - shown.end;
                let spacer = spacer_row(&r, below, geometry.row_height);
                append_child(&r, &body, &spacer);
                rendered.borrow_mut().push(spacer);
            }
            *visible.borrow_mut() = page_rows;
            first_rendered.set(shown.start);
            let restored = restore.take().filter(|(row, col)| {
                row.checked_sub(shown.start)
                    .and_then(|rel| {
                        cells
                            .borrow()
                            .get(rel)
                            .map(|cells| cells.get(*col).is_some())
                    })
                    .unwrap_or(false)
            });
            let column_count = offset + columns.len();
            let current = restored.unwrap_or_else(|| untrack(|| active.get()));
            let rendered_rows_now = cells.borrow().len();
            let target_rel = (
                current
                    .0
                    .saturating_sub(shown.start)
                    .min(rendered_rows_now.saturating_sub(1)),
                current.1.min(column_count.saturating_sub(1)),
            );
            let target = (shown.start + target_rel.0, target_rel.1);
            for (row_index, row) in cells.borrow().iter().enumerate() {
                for (column_index, cell) in row.iter().enumerate() {
                    let tab = if (row_index, column_index) == target_rel {
                        "0"
                    } else {
                        "-1"
                    };
                    set_attribute(&r, cell, "tabindex", tab);
                }
            }
            active.set(target);
            if restored.is_some() {
                focus(&r, &cells.borrow()[target_rel.0][target_rel.1]);
            }
            let page_label = format!("Page {} of {}", window.page + 1, window.count);
            let status = if query.trim().is_empty() {
                page_label
            } else {
                format!("{page_label}, {found} rows match")
            };
            set_text(&r, &status_text, &status);
            set_disabled(&r, &previous, window.page == 0);
            set_disabled(&r, &next, window.page + 1 >= window.count);
            let total = rows_now.len();
            drop(rows_now);
            let at_end = shown.end == visible.borrow().len() && window.page + 1 >= window.count;
            if at_end && on_end.is_some() && requested_rows.get() != total {
                requested_rows.set(total);
                if let Some(handler) = &on_end {
                    (handler.borrow_mut())();
                }
            }
        });
    }

    if let Some(select_all) = select_all {
        let (r, row_checks, visible) = (
            Shared::clone(r),
            Rc::clone(&row_checks),
            Rc::clone(&visible),
        );
        effect(move || {
            let chosen = selection.get();
            for (index, check) in row_checks.borrow().iter() {
                set_attribute(
                    &r,
                    check,
                    "aria-checked",
                    checked_word(chosen.contains(index)),
                );
            }
            let page = visible.borrow();
            let all = !page.is_empty() && page.iter().all(|index| chosen.contains(index));
            set_attribute(&r, &select_all, "aria-checked", checked_word(all));
        });
    }
    {
        let (r, sort_headers) = (Shared::clone(r), Rc::clone(&sort_headers));
        let keys = Rc::clone(&keys);
        effect(move || {
            let current = keys();
            for (column, th) in sort_headers.borrow().iter() {
                let direction = direction_in(&current, *column);
                set_attribute(&r, th, "aria-sort", aria_sort(direction));
            }
        });
    }

    add_listener(
        r,
        &previous,
        "click",
        Box::new(move || page.set(page.get().saturating_sub(1))),
    );
    {
        let (rows, columns) = (Rc::clone(&rows), Rc::clone(&columns));
        add_listener(
            r,
            &next,
            "click",
            Box::new(move || {
                let matches = matching_rows(&rows.borrow(), &columns, &filter.get());
                let window = page_window(matches.len(), size.get(), page.get());
                page.set((window.page + 1).min(window.count - 1));
            }),
        );
    }

    add_key_listener(r, &root, {
        let handle = Rc::clone(&handle_key);
        move |event: &KeyEvent| handle(event)
    });

    root
}

/// A hidden, empty row that holds the place of `rows` rows that are not rendered.
fn spacer_row<R: Renderer>(r: &Shared<R>, rows: usize, row_height: f64) -> R::Node {
    let spacer = el(r, "tr", &[("aria-hidden", "true")]);
    set_style(
        r,
        &spacer,
        "height",
        &format!("{}px", rows as f64 * row_height.max(1.0)),
    );
    spacer
}

/// Shows an editor's validation message after its cell. A message from an earlier attempt is
/// replaced.
fn show_problem<R: Renderer>(
    r: &Shared<R>,
    cell: &R::Node,
    slot: &mut Option<R::Node>,
    message: &str,
) {
    if let Some(old) = slot.take() {
        remove_child(r, cell, &old);
    }
    let note = el(
        r,
        "span",
        &[("role", "alert"), ("class", "penoos-data-grid__error")],
    );
    text_in(r, &note, message);
    append_child(r, cell, &note);
    *slot = Some(note);
}

fn set_disabled<R: Renderer>(r: &Shared<R>, button: &R::Node, disabled: bool) {
    if disabled {
        set_attribute(r, button, "disabled", "");
    } else {
        remove_attribute(r, button, "disabled");
    }
}

/// The `aria-checked` value for a selection checkbox.
fn checked_word(on: bool) -> &'static str {
    if on { "true" } else { "false" }
}

/// Selects the row at `index` if it is not selected, and deselects it if it is.
fn toggle_row(selection: Model<Vec<usize>>, index: usize) {
    let mut chosen = selection.get();
    match chosen.binary_search(&index) {
        Ok(position) => {
            chosen.remove(position);
        }
        Err(position) => chosen.insert(position, index),
    }
    selection.set(chosen);
}

/// Selects every row on the page, or clears them when they are all selected already.
fn toggle_all(selection: Model<Vec<usize>>, page: &[usize]) {
    let mut chosen = selection.get();
    let all = !page.is_empty() && page.iter().all(|index| chosen.contains(index));
    if all {
        chosen.retain(|index| !page.contains(index));
    } else {
        for &index in page {
            if let Err(position) = chosen.binary_search(&index) {
                chosen.insert(position, index);
            }
        }
    }
    selection.set(chosen);
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_platform::fake::FakePointer;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    type R = RecordingRenderer;

    struct Person {
        name: &'static str,
        city: &'static str,
    }

    fn people(count: usize) -> Vec<Person> {
        let names = ["Ann", "Ben", "Cara", "Dev", "Eve"];
        (0..count)
            .map(|i| Person {
                name: names[i % names.len()],
                city: if i % 2 == 0 { "Paris" } else { "Tehran" },
            })
            .collect()
    }

    fn columns() -> Vec<DataColumn<Person>> {
        vec![
            DataColumn::new("Name", |p: &Person| p.name.to_owned()),
            DataColumn::new("City", |p: &Person| p.city.to_owned()),
        ]
    }

    fn mount_grid(
        count: usize,
        filter: Option<Model<String>>,
        page: Option<Model<usize>>,
    ) -> Mounted<R> {
        mount(
            move |r| {
                let mut props = DataGridProps::new(columns(), people(count)).page_size(10);
                if let Some(filter) = filter {
                    props = props.filter(filter);
                }
                if let Some(page) = page {
                    props = props.page(page);
                }
                data_grid(r, props)
            },
            RecordingRenderer::new(),
        )
    }

    /// The body cells, one inner vector per row, in document order.
    fn body_cells(m: &Mounted<R>) -> Vec<Vec<RecordedNode>> {
        let r = m.renderer.borrow();
        let table = r.children(m.root)[0];
        let body = *r
            .children(table)
            .iter()
            .find(|n| r.tag(**n) == Some("tbody"))
            .expect("a tbody");
        r.children(body)
            .iter()
            .map(|row| r.children(*row).to_vec())
            .collect()
    }

    fn button(m: &Mounted<R>, label: &str) -> RecordedNode {
        let r = m.renderer.borrow();
        let mut pending = vec![m.root];
        while let Some(node) = pending.pop() {
            if r.attr(node, "aria-label") == Some(label) {
                return node;
            }
            pending.extend_from_slice(r.children(node));
        }
        panic!("no button named {label}");
    }

    #[test]
    fn matching_is_case_insensitive_across_columns_and_trims_the_query() {
        let rows = people(5);
        let cols = columns();
        assert_eq!(matching_rows(&rows, &cols, "  ANN "), [0]);
        assert_eq!(matching_rows(&rows, &cols, "tehran"), [1, 3]);
        assert_eq!(matching_rows(&rows, &cols, "").len(), 5);
        assert!(matching_rows(&rows, &cols, "zzz").is_empty());
    }

    #[test]
    fn page_window_clamps_the_page_and_handles_an_empty_set() {
        assert_eq!(
            page_window(25, 10, 2),
            PageWindow {
                page: 2,
                count: 3,
                range: 20..25
            }
        );
        assert_eq!(
            page_window(25, 10, 9),
            PageWindow {
                page: 2,
                count: 3,
                range: 20..25
            }
        );
        assert_eq!(
            page_window(0, 10, 4),
            PageWindow {
                page: 0,
                count: 1,
                range: 0..0
            }
        );
        assert_eq!(page_window(3, 0, 0).range, 0..1, "a zero size reads as one");
    }

    #[test]
    fn step_moves_one_cell_and_stops_at_the_edges() {
        assert_eq!(step((1, 1), "ArrowLeft", 3, 2), Some((1, 0)));
        assert_eq!(step((1, 0), "ArrowLeft", 3, 2), Some((1, 0)));
        assert_eq!(step((1, 0), "ArrowRight", 3, 2), Some((1, 1)));
        assert_eq!(step((0, 0), "ArrowUp", 3, 2), Some((0, 0)));
        assert_eq!(step((2, 0), "ArrowDown", 3, 2), Some((2, 0)));
        assert_eq!(step((2, 0), "End", 3, 2), Some((2, 1)));
        assert_eq!(step((2, 1), "Home", 3, 2), Some((2, 0)));
        assert_eq!(step((0, 0), "Enter", 3, 2), None);
        assert_eq!(step((0, 0), "ArrowDown", 0, 2), None);
    }

    #[test]
    fn grid_has_grid_row_columnheader_and_gridcell_roles() {
        let m = mount_grid(3, None, None);
        let r = m.renderer.borrow();
        let table = r.children(m.root)[0];
        assert_eq!(r.attr(table, "role"), Some("grid"));
        assert_eq!(body_cells(&m).len(), 3);
        for row in body_cells(&m) {
            assert_eq!(row.len(), 2);
            for cell in row {
                assert_eq!(r.attr(cell, "role"), Some("gridcell"));
            }
        }
    }

    #[test]
    fn pages_show_their_rows_and_the_buttons_stop_at_the_ends() {
        let page = Model::new(Signal::new(0));
        let m = mount_grid(25, None, Some(page));
        assert_eq!(body_cells(&m).len(), 10);
        assert_eq!(
            m.renderer
                .borrow()
                .attr(button(&m, "Previous page"), "disabled"),
            Some("")
        );

        RecordingRenderer::fire(&m.renderer, button(&m, "Next page"), "click");
        assert_eq!(body_cells(&m).len(), 10);
        RecordingRenderer::fire(&m.renderer, button(&m, "Next page"), "click");
        assert_eq!(body_cells(&m).len(), 5);
        assert_eq!(
            m.renderer
                .borrow()
                .attr(button(&m, "Next page"), "disabled"),
            Some("")
        );
        assert_eq!(page.get(), 2);
    }

    #[test]
    fn a_filter_keeps_matching_rows_and_returns_to_the_first_page() {
        let query = Model::new(Signal::new(String::new()));
        let page = Model::new(Signal::new(0));
        let m = mount_grid(25, Some(query), Some(page));
        RecordingRenderer::fire(&m.renderer, button(&m, "Next page"), "click");
        assert_eq!(page.get(), 1);

        query.set("ben".to_owned());
        assert_eq!(page.get(), 0, "a new query starts on the first page");
        let shown = body_cells(&m);
        assert_eq!(shown.len(), 5);
        let r = m.renderer.borrow();
        for row in shown {
            assert_eq!(r.text(r.children(row[0])[0]), Some("Ben"));
        }
    }

    #[test]
    fn arrow_keys_and_home_end_move_the_active_cell_with_roving_tabindex() {
        let m = mount_grid(3, None, None);
        let cells = body_cells(&m);
        let first = cells[0][0];
        assert_eq!(m.renderer.borrow().attr(first, "tabindex"), Some("0"));
        assert_eq!(
            m.renderer.borrow().attr(cells[0][1], "tabindex"),
            Some("-1")
        );

        RecordingRenderer::fire_key(&m.renderer, m.root, "ArrowRight");
        assert_eq!(m.renderer.borrow().focused(), Some(cells[0][1]));
        assert_eq!(m.renderer.borrow().attr(cells[0][1], "tabindex"), Some("0"));
        assert_eq!(m.renderer.borrow().attr(first, "tabindex"), Some("-1"));

        RecordingRenderer::fire_key(&m.renderer, m.root, "ArrowDown");
        assert_eq!(m.renderer.borrow().focused(), Some(cells[1][1]));

        RecordingRenderer::fire_key(&m.renderer, m.root, "Home");
        assert_eq!(m.renderer.borrow().focused(), Some(cells[1][0]));

        RecordingRenderer::fire_key(&m.renderer, m.root, "End");
        assert_eq!(m.renderer.borrow().focused(), Some(cells[1][1]));
    }

    fn sortable_columns() -> Vec<DataColumn<Person>> {
        vec![
            DataColumn::new("Name", |p: &Person| p.name.to_owned())
                .sortable(|a: &Person, b: &Person| a.name.cmp(b.name)),
            DataColumn::new("City", |p: &Person| p.city.to_owned()),
        ]
    }

    /// A button whose visible text is `text`.
    fn button_text(m: &Mounted<R>, text: &str) -> RecordedNode {
        let r = m.renderer.borrow();
        let mut pending = vec![m.root];
        while let Some(node) = pending.pop() {
            if r.tag(node) == Some("button")
                && r.children(node).iter().any(|c| r.text(*c) == Some(text))
            {
                return node;
            }
            pending.extend_from_slice(r.children(node));
        }
        panic!("no button with text {text}");
    }

    /// The `th` whose button is named `text`.
    fn header_cell(m: &Mounted<R>, text: &str) -> RecordedNode {
        let button = button_text(m, text);
        let r = m.renderer.borrow();
        let mut pending = vec![m.root];
        while let Some(node) = pending.pop() {
            if r.tag(node) == Some("th") && r.children(node).contains(&button) {
                return node;
            }
            pending.extend_from_slice(r.children(node));
        }
        panic!("no header for {text}");
    }

    fn first_name(m: &Mounted<R>) -> &'static str {
        let cells = body_cells(m);
        let r = m.renderer.borrow();
        let text = r.text(r.children(cells[0][0])[0]).unwrap();
        match text {
            "Ann" => "Ann",
            "Ben" => "Ben",
            "Cara" => "Cara",
            "Dev" => "Dev",
            _ => "Eve",
        }
    }

    #[test]
    fn sorted_positions_orders_ascending_descending_and_leaves_unsortable_columns() {
        let rows = people(4);
        let columns = sortable_columns();
        let all: Vec<usize> = (0..4).collect();
        let asc = Sort {
            column: 0,
            direction: crate::data_table::SortDirection::Ascending,
        };
        let desc = Sort {
            column: 0,
            direction: crate::data_table::SortDirection::Descending,
        };
        assert_eq!(
            sorted_positions(&rows, &columns, all.clone(), &[asc]),
            [0, 1, 2, 3]
        );
        assert_eq!(
            sorted_positions(&rows, &columns, all.clone(), &[desc]),
            [3, 2, 1, 0]
        );
        let city = Sort {
            column: 1,
            direction: crate::data_table::SortDirection::Ascending,
        };
        assert_eq!(sorted_positions(&rows, &columns, all.clone(), &[city]), all);
        assert_eq!(sorted_positions(&rows, &columns, all.clone(), &[]), all);

        let by_name_then_city = [
            Sort {
                column: 0,
                direction: crate::data_table::SortDirection::Descending,
            },
            city,
        ];
        assert_eq!(
            sorted_positions(&rows, &columns, all.clone(), &by_name_then_city),
            [3, 2, 1, 0],
            "the first key decides; the later key only breaks ties"
        );
    }

    #[test]
    fn header_click_sorts_then_reverses_and_sets_aria_sort() {
        let sort = Model::new(Signal::new(None));
        let m = mount(
            |r| {
                data_grid(
                    r,
                    DataGridProps::new(sortable_columns(), people(5)).sort(sort),
                )
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(&m.renderer, button_text(&m, "Name"), "click");
        assert_eq!(first_name(&m), "Ann");
        RecordingRenderer::fire(&m.renderer, button_text(&m, "Name"), "click");
        assert_eq!(first_name(&m), "Eve");
        assert_eq!(
            m.renderer
                .borrow()
                .attr(header_cell(&m, "Name"), "aria-sort"),
            Some("descending")
        );
    }

    #[test]
    fn row_checkbox_toggles_its_row_in_the_selection() {
        let selection = Model::new(Signal::new(Vec::new()));
        let m = mount(
            |r| {
                data_grid(
                    r,
                    DataGridProps::new(columns(), people(3)).selection(selection),
                )
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(&m.renderer, button(&m, "Select row 2"), "click");
        assert_eq!(selection.get(), [1]);
        assert_eq!(
            m.renderer
                .borrow()
                .attr(button(&m, "Select row 2"), "aria-checked"),
            Some("true")
        );
        RecordingRenderer::fire(&m.renderer, button(&m, "Select row 2"), "click");
        assert!(selection.get().is_empty());
    }

    #[test]
    fn select_all_selects_the_page_and_clears_it_when_all_are_selected() {
        let selection = Model::new(Signal::new(Vec::new()));
        let m = mount(
            |r| {
                data_grid(
                    r,
                    DataGridProps::new(columns(), people(4)).selection(selection),
                )
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(
            &m.renderer,
            button(&m, "Select all rows on this page"),
            "click",
        );
        assert_eq!(selection.get(), [0, 1, 2, 3]);
        assert_eq!(
            m.renderer
                .borrow()
                .attr(button(&m, "Select all rows on this page"), "aria-checked"),
            Some("true")
        );
        RecordingRenderer::fire(
            &m.renderer,
            button(&m, "Select all rows on this page"),
            "click",
        );
        assert!(selection.get().is_empty());
    }

    /// Every node below `m.root`, in no particular order.
    fn descendants(m: &Mounted<R>, node: RecordedNode) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        let mut out = Vec::new();
        let mut pending = r.children(node).to_vec();
        while let Some(current) = pending.pop() {
            out.push(current);
            pending.extend_from_slice(r.children(current));
        }
        out
    }

    /// The first node below the mounted root with `tag` and `id`.
    fn by_tag_and_id(m: &Mounted<R>, tag: &str, id: &str) -> RecordedNode {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        *nodes
            .iter()
            .find(|n| r.tag(**n) == Some(tag) && r.attr(**n, "id") == Some(id))
            .expect("a control with that tag and id")
    }

    fn shows_text(m: &Mounted<R>, text: &str) -> bool {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        nodes.iter().any(|n| r.text(*n) == Some(text))
    }

    #[test]
    fn page_size_choice_changes_rows_per_page_and_the_first_page_returns() {
        let m = mount(
            |r| {
                let props = DataGridProps::new(columns(), people(25))
                    .page_sizes(&[5, 10])
                    .id("people");
                data_grid(r, props)
            },
            RecordingRenderer::new(),
        );
        assert_eq!(body_cells(&m).len(), 10);
        let picker = by_tag_and_id(&m, "select", "people-page-size");
        m.renderer.borrow_mut().write_value(&picker, "5");
        RecordingRenderer::fire(&m.renderer, picker, "input");
        assert_eq!(body_cells(&m).len(), 5);
        assert!(shows_text(&m, "Page 1 of 5"));
    }

    #[test]
    fn jump_to_page_goes_to_the_typed_page_and_clamps_to_the_last() {
        let m = mount(
            |r| data_grid(r, DataGridProps::new(columns(), people(25)).id("people")),
            RecordingRenderer::new(),
        );
        let jump = by_tag_and_id(&m, "input", "people-jump");
        m.renderer.borrow_mut().write_value(&jump, "2");
        RecordingRenderer::fire(&m.renderer, jump, "input");
        RecordingRenderer::fire(&m.renderer, button_text(&m, "Go"), "click");
        assert!(shows_text(&m, "Page 2 of 3"));

        m.renderer.borrow_mut().write_value(&jump, "99");
        RecordingRenderer::fire(&m.renderer, jump, "input");
        RecordingRenderer::fire(&m.renderer, button_text(&m, "Go"), "click");
        assert!(shows_text(&m, "Page 3 of 3"));
        assert_eq!(body_cells(&m).len(), 5);
    }

    /// The header cell whose own text is `text`.
    fn column_header(m: &Mounted<R>, text: &str) -> RecordedNode {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        *nodes
            .iter()
            .find(|n| {
                r.tag(**n) == Some("th")
                    && r.children(**n).first().and_then(|c| r.text(*c)) == Some(text)
            })
            .expect("a header with that text")
    }

    #[test]
    fn frozen_columns_carry_the_sticky_class_in_headers_and_cells() {
        let m = mount(
            |r| {
                data_grid(
                    r,
                    DataGridProps::new(columns(), people(2)).frozen_columns(1),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert!(r.has_class(column_header(&m, "Name"), FROZEN_CLASS));
        assert!(!r.has_class(column_header(&m, "City"), FROZEN_CLASS));
        drop(r);
        let cells = body_cells(&m);
        let r = m.renderer.borrow();
        assert!(r.has_class(cells[0][0], FROZEN_CLASS));
        assert!(!r.has_class(cells[0][1], FROZEN_CLASS));
    }

    #[test]
    fn arrow_keys_on_a_resize_handle_change_the_column_width_down_to_the_minimum() {
        let m = mount(
            |r| data_grid(r, DataGridProps::new(columns(), people(2)).resizable()),
            RecordingRenderer::new(),
        );
        let handle = button(&m, "Resize Name");
        RecordingRenderer::fire_key(&m.renderer, handle, "ArrowRight");
        assert_eq!(
            m.renderer
                .borrow()
                .style(column_header(&m, "Name"), "inline-size"),
            Some("128px")
        );
        for _ in 0..20 {
            RecordingRenderer::fire_key(&m.renderer, handle, "ArrowLeft");
        }
        assert_eq!(
            m.renderer
                .borrow()
                .style(column_header(&m, "Name"), "inline-size"),
            Some("40px")
        );
        assert_eq!(
            m.renderer
                .borrow()
                .style(column_header(&m, "City"), "inline-size"),
            None,
            "other columns keep their automatic width"
        );
    }

    fn key(column: usize, direction: SortDirection) -> Sort {
        Sort { column, direction }
    }

    #[test]
    fn a_header_click_adds_a_key_then_cycles_it_and_finally_removes_it() {
        let keys = cycle_sort(&[], 1);
        assert_eq!(keys, [key(1, SortDirection::Ascending)]);
        let keys = cycle_sort(&keys, 0);
        assert_eq!(
            keys,
            [
                key(1, SortDirection::Ascending),
                key(0, SortDirection::Ascending)
            ],
            "a new column goes to the end, after the existing primary key"
        );
        let keys = cycle_sort(&keys, 1);
        assert_eq!(
            keys,
            [
                key(1, SortDirection::Descending),
                key(0, SortDirection::Ascending)
            ],
            "a descending key keeps its place"
        );
        let keys = cycle_sort(&keys, 1);
        assert_eq!(keys, [key(0, SortDirection::Ascending)]);
    }

    #[test]
    fn multi_sort_header_clicks_build_the_keys_the_grid_sorts_by() {
        let keys = Model::new(Signal::new(Vec::new()));
        let m = mount(
            |r| {
                let props = DataGridProps::new(sortable_columns(), people(5)).multi_sort(keys);
                data_grid(r, props)
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(&m.renderer, button_text(&m, "Name"), "click");
        RecordingRenderer::fire(&m.renderer, button_text(&m, "Name"), "click");
        assert_eq!(keys.get(), [key(0, SortDirection::Descending)]);
        assert_eq!(
            m.renderer
                .borrow()
                .attr(header_cell(&m, "Name"), "aria-sort"),
            Some("descending")
        );
        assert_eq!(first_name(&m), "Eve");
    }

    #[test]
    fn clear_sorts_empties_the_keys_in_multi_sort_mode() {
        let keys = Model::new(Signal::new(vec![key(0, SortDirection::Ascending)]));
        let m = mount(
            |r| {
                data_grid(
                    r,
                    DataGridProps::new(sortable_columns(), people(3)).multi_sort(keys),
                )
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(&m.renderer, button_text(&m, "Clear sorts"), "click");
        assert!(keys.get().is_empty());
    }

    fn mount_with_pointer(pointer: Rc<FakePointer<RecordedNode>>) -> Mounted<R> {
        mount(
            move |r| {
                let props = DataGridProps::new(columns(), people(2))
                    .resizable()
                    .pointer(pointer);
                data_grid(r, props)
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn a_drag_from_a_resize_handle_sets_the_width_until_the_release() {
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let m = mount_with_pointer(Rc::clone(&pointer));
        let handle = button(&m, "Resize Name");
        pointer.press(100.0, 0.0, handle);
        pointer.move_to(130.0, 0.0);
        assert_eq!(
            m.renderer
                .borrow()
                .style(column_header(&m, "Name"), "inline-size"),
            Some("150px")
        );
        pointer.release_at(130.0, 0.0);
        pointer.move_to(10.0, 0.0);
        assert_eq!(
            m.renderer
                .borrow()
                .style(column_header(&m, "Name"), "inline-size"),
            Some("150px"),
            "moves after the release do not resize the column"
        );
    }

    #[test]
    fn a_press_outside_every_handle_does_not_start_a_resize() {
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let m = mount_with_pointer(Rc::clone(&pointer));
        pointer.press(100.0, 0.0, m.root);
        pointer.move_to(200.0, 0.0);
        assert_eq!(
            m.renderer
                .borrow()
                .style(column_header(&m, "Name"), "inline-size"),
            None
        );
    }

    #[test]
    fn a_drag_cannot_shrink_a_column_below_the_minimum() {
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let m = mount_with_pointer(Rc::clone(&pointer));
        pointer.press(100.0, 0.0, button(&m, "Resize Name"));
        pointer.move_to(-500.0, 0.0);
        assert_eq!(
            m.renderer
                .borrow()
                .style(column_header(&m, "Name"), "inline-size"),
            Some("40px")
        );
    }

    #[test]
    fn visible_window_covers_the_viewport_with_overscan_and_stays_in_range() {
        assert_eq!(visible_window(0, 20.0, 100.0, 0.0, 3), 0..0);
        assert_eq!(visible_window(100, 20.0, 100.0, 0.0, 0), 0..5);
        assert_eq!(visible_window(100, 20.0, 100.0, 0.0, 3), 0..8);
        assert_eq!(visible_window(100, 20.0, 100.0, 200.0, 3), 7..18);
        assert_eq!(visible_window(4, 20.0, 100.0, 10_000.0, 3), 0..4);
        assert_eq!(
            visible_window(100, 20.0, 0.0, 0.0, 0),
            0..1,
            "one row is always shown"
        );
        assert_eq!(
            visible_window(100, 20.0, 100.0, -50.0, 0),
            0..5,
            "a negative offset is the top"
        );
    }

    fn rendered_rows(m: &Mounted<R>) -> Vec<RecordedNode> {
        body_cells(m)
            .into_iter()
            .filter(|row| !row.is_empty())
            .map(|row| row[0])
            .collect()
    }

    #[test]
    fn a_virtualized_grid_renders_only_the_rows_in_view_and_follows_the_scroll() {
        let scroll = Signal::new(0.0);
        let m = mount(
            |r| {
                let props = DataGridProps::new(columns(), people(100))
                    .page_size(100)
                    .virtualized(20.0, 100.0, scroll);
                data_grid(r, props)
            },
            RecordingRenderer::new(),
        );
        let table = m.renderer.borrow().children(m.root)[0];
        assert_eq!(
            m.renderer.borrow().attr(table, "aria-rowcount"),
            Some("101"),
            "the table reports every row, not only the rendered ones"
        );
        assert_eq!(rendered_rows(&m).len(), 8);
        let first = rendered_rows(&m)[0];
        assert_eq!(
            m.renderer
                .borrow()
                .attr(first_row_of(&m, first), "aria-rowindex"),
            Some("2")
        );

        scroll.set(1000.0);
        assert_eq!(rendered_rows(&m).len(), 11);
        let first = rendered_rows(&m)[0];
        assert_eq!(
            m.renderer
                .borrow()
                .attr(first_row_of(&m, first), "aria-rowindex"),
            Some("49"),
            "row 47 of the page is the first one rendered after the scroll"
        );
    }

    #[test]
    fn arrow_down_past_the_rendered_rows_scrolls_the_next_row_into_view() {
        let scroll = Signal::new(0.0);
        let m = mount(
            |r| {
                let props = DataGridProps::new(columns(), people(100))
                    .page_size(100)
                    .virtualized(20.0, 100.0, scroll);
                data_grid(r, props)
            },
            RecordingRenderer::new(),
        );
        for _ in 0..8 {
            RecordingRenderer::fire_key(&m.renderer, m.root, "ArrowDown");
        }
        assert_eq!(
            scroll.get(),
            80.0,
            "row 8 ends at the bottom of the viewport"
        );
        let focused = body_cells(&m)
            .into_iter()
            .flatten()
            .find(|cell| m.renderer.borrow().attr(*cell, "tabindex") == Some("0"))
            .expect("one cell is in the tab order");
        assert_eq!(
            m.renderer
                .borrow()
                .attr(first_row_of(&m, focused), "aria-rowindex"),
            Some("10"),
            "focus lands on page row 8, which was not rendered before the moves"
        );
    }

    #[test]
    fn scroll_to_show_moves_the_offset_only_when_the_row_is_outside_the_viewport() {
        let geometry = |scroll| VirtualRows {
            row_height: 20.0,
            viewport: 100.0,
            scroll_top: Signal::new(scroll),
        };
        assert_eq!(scroll_to_show(3, &geometry(0.0)), 0.0, "already visible");
        assert_eq!(
            scroll_to_show(10, &geometry(0.0)),
            120.0,
            "below the viewport"
        );
        assert_eq!(
            scroll_to_show(2, &geometry(100.0)),
            40.0,
            "above the viewport"
        );
    }

    #[test]
    fn on_end_runs_once_for_the_rows_shown_and_again_when_the_host_appends() {
        let feed = RowFeed::new(people(3));
        let calls = Rc::new(Cell::new(0));
        let m = mount(
            {
                let (feed, calls) = (feed.clone(), Rc::clone(&calls));
                move |r| {
                    let count = Rc::clone(&calls);
                    let props = DataGridProps::new(columns(), Vec::new())
                        .feed(feed.clone())
                        .on_end(move || count.set(count.get() + 1));
                    data_grid(r, props)
                }
            },
            RecordingRenderer::new(),
        );
        assert_eq!(calls.get(), 1, "the three rows are the end of the list");
        feed.append(people(2));
        assert_eq!(calls.get(), 2, "the grown list has a new end");
        assert_eq!(rendered_rows(&m).len(), 5);
    }

    #[test]
    fn on_end_waits_until_the_last_page_is_shown() {
        let calls = Rc::new(Cell::new(0));
        let m = mount(
            {
                let calls = Rc::clone(&calls);
                move |r| {
                    let count = Rc::clone(&calls);
                    let props = DataGridProps::new(columns(), people(25))
                        .page_size(10)
                        .on_end(move || count.set(count.get() + 1));
                    data_grid(r, props)
                }
            },
            RecordingRenderer::new(),
        );
        assert_eq!(calls.get(), 0, "the first of three pages is not the end");
        drop(m);
    }

    /// The `tr` that holds the cell `cell`.
    fn first_row_of(m: &Mounted<R>, cell: RecordedNode) -> RecordedNode {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        *nodes
            .iter()
            .find(|n| r.tag(**n) == Some("tr") && r.children(**n).contains(&cell))
            .expect("the row that holds this cell")
    }

    struct Note {
        text: String,
        pinned: bool,
    }

    fn note_grid(edits: Rc<RefCell<Vec<(usize, usize, String)>>>) -> Mounted<R> {
        mount(
            move |r| {
                let columns = vec![
                    DataColumn::new("Text", |n: &Note| n.text.clone())
                        .editable(|n: &mut Note, v: &str| n.text = v.to_owned()),
                    DataColumn::new("Pinned", |n: &Note| n.pinned.to_string()),
                ];
                let notes = vec![
                    Note {
                        text: "first".to_owned(),
                        pinned: true,
                    },
                    Note {
                        text: "second".to_owned(),
                        pinned: false,
                    },
                ];
                let props = DataGridProps::new(columns, notes).on_edit(move |row, col, text| {
                    edits.borrow_mut().push((row, col, text.to_owned()));
                });
                data_grid(r, props)
            },
            RecordingRenderer::new(),
        )
    }

    /// The editor input, when one is open.
    fn editor(m: &Mounted<R>) -> Option<RecordedNode> {
        let nodes = descendants(m, m.root);
        let r = m.renderer.borrow();
        nodes.into_iter().find(|n| {
            r.tag(*n) == Some("input") && r.attr(*n, "class") == Some("penoos-data-grid__editor")
        })
    }

    fn cell_text(m: &Mounted<R>, row: usize, col: usize) -> String {
        let cells = body_cells(m);
        let r = m.renderer.borrow();
        r.text(r.children(cells[row][col])[0])
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn enter_edits_a_cell_and_enter_commits_it_through_the_setter() {
        let edits = Rc::new(RefCell::new(Vec::new()));
        let m = note_grid(Rc::clone(&edits));
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        let input = editor(&m).expect("Enter opens an editor on an editable cell");
        m.renderer.borrow_mut().write_value(&input, "changed");
        RecordingRenderer::fire_key(&m.renderer, input, "Enter");

        assert_eq!(*edits.borrow(), [(0, 0, "changed".to_owned())]);
        assert_eq!(cell_text(&m, 0, 0), "changed");
        assert!(editor(&m).is_none(), "the editor closes after the commit");
        assert_eq!(
            m.renderer.borrow().focused(),
            Some(body_cells(&m)[0][0]),
            "focus returns to the edited cell"
        );
    }

    #[test]
    fn escape_discards_the_edit_and_does_not_report_it() {
        let edits = Rc::new(RefCell::new(Vec::new()));
        let m = note_grid(Rc::clone(&edits));
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        let input = editor(&m).expect("an editor is open");
        m.renderer.borrow_mut().write_value(&input, "discarded");
        RecordingRenderer::fire_key(&m.renderer, input, "Escape");

        assert!(edits.borrow().is_empty());
        assert_eq!(cell_text(&m, 0, 0), "first");
    }

    #[test]
    fn enter_on_a_column_that_is_not_editable_opens_no_editor() {
        let m = note_grid(Rc::new(RefCell::new(Vec::new())));
        RecordingRenderer::fire_key(&m.renderer, m.root, "ArrowRight");
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        assert!(editor(&m).is_none());
    }

    #[test]
    fn the_status_reports_how_many_rows_a_filter_matches() {
        let query = Model::new(Signal::new(String::new()));
        let m = mount_grid(25, Some(query), None);
        assert!(shows_text(&m, "Page 1 of 3"));
        query.set("ben".to_owned());
        assert!(shows_text(&m, "Page 1 of 1, 5 rows match"));
    }

    fn checked_notes(edits: Rc<RefCell<Vec<(usize, usize, String)>>>) -> Mounted<R> {
        mount(
            move |r| {
                let columns = vec![
                    DataColumn::new("Text", |n: &Note| n.text.clone())
                        .editable(|n: &mut Note, v: &str| n.text = v.to_owned())
                        .validated(|v: &str| {
                            if v.trim().is_empty() {
                                Err("Enter some text".to_owned())
                            } else {
                                Ok(())
                            }
                        }),
                ];
                let notes = vec![Note {
                    text: "first".to_owned(),
                    pinned: false,
                }];
                let props = DataGridProps::new(columns, notes).on_edit(move |row, col, text| {
                    edits.borrow_mut().push((row, col, text.to_owned()));
                });
                data_grid(r, props)
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn a_rejected_edit_keeps_the_editor_open_with_its_message_until_it_is_valid() {
        let edits = Rc::new(RefCell::new(Vec::new()));
        let m = checked_notes(Rc::clone(&edits));
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        let input = editor(&m).expect("an editor is open");
        m.renderer.borrow_mut().write_value(&input, "  ");
        RecordingRenderer::fire_key(&m.renderer, input, "Enter");

        assert!(edits.borrow().is_empty());
        assert_eq!(editor(&m), Some(input), "the same editor stays open");
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-invalid"),
            Some("true")
        );
        assert!(shows_text(&m, "Enter some text"));

        m.renderer.borrow_mut().write_value(&input, "fixed");
        RecordingRenderer::fire_key(&m.renderer, input, "Enter");
        assert_eq!(*edits.borrow(), [(0, 0, "fixed".to_owned())]);
    }

    #[test]
    fn double_clicking_a_cell_opens_its_editor() {
        let m = checked_notes(Rc::new(RefCell::new(Vec::new())));
        let cell = body_cells(&m)[0][0];
        RecordingRenderer::fire(&m.renderer, cell, "dblclick");
        let input = editor(&m).expect("the double-clicked cell opens an editor");
        assert_eq!(m.renderer.borrow().read_value(&input), "first");
    }

    #[test]
    fn ctrl_z_restores_the_text_an_edit_replaced() {
        let edits = Rc::new(RefCell::new(Vec::new()));
        let m = checked_notes(Rc::clone(&edits));
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        let input = editor(&m).expect("an editor is open");
        m.renderer.borrow_mut().write_value(&input, "changed");
        RecordingRenderer::fire_key(&m.renderer, input, "Enter");
        assert_eq!(cell_text(&m, 0, 0), "changed");

        let mut undo = KeyEvent::new("z");
        undo.ctrl = true;
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &undo);
        assert_eq!(cell_text(&m, 0, 0), "first");
        assert_eq!(edits.borrow().last(), Some(&(0, 0, "first".to_owned())));
    }
}
