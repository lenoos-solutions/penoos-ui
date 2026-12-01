//! Pagination: moves between numbered pages with previous and next buttons.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `page` | required | A `Model<usize>`: the current page, numbered from 1. Reactive both ways. A value outside `1..=total` is shown clamped. |
//! | `total` | required | The number of pages. `0` shows no page numbers. |
//!
//! Behavior: a page number selects that page. Previous and Next move one page and are disabled
//! at the first and last page. A long list shows the first and last pages and the pages around
//! the current one, with an ellipsis for each gap. A gap of a single page shows that page instead.
//! Left and Right arrow keys on a control move one page, and focus moves to the new current
//! page's number.
//!
//! [`PaginationProps`] adds the options, and [`pagination`] keeps the plain markup:
//! - `page_sizes` adds a select of page sizes bound to a `Model<usize>`.
//! - `jump_input` adds a number input and a Go button. The number is clamped to the page range.
//! - `links` renders each control as an anchor to `base?page=n`, so the list works without
//!   script. With script, a click still moves the page in place.
//! - `live_region` adds a polite status line that reads "Page n of m" after each change.
//!
//! Accessibility: a `nav` labelled "Pagination". The current page has `aria-current="page"`.
//! Disabled buttons leave the tab order. Keyboard: Tab moves between the controls, and Enter or
//! Space presses one.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use penoos_view::{
    add_key_listener, add_listener, add_listener_with, append_child, create_text, focus, for_each,
    set_attribute, set_text, KeyEvent, ListenerOptions, Model, Renderer, Shared,
};

use crate::util::{aria_bool, bind, bind_attr, el, html_bool, text_in};

/// One entry of the page list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Item {
    Page {
        number: usize,
    },
    /// Pages before `next` are hidden here.
    Gap {
        next: usize,
    },
}

/// The props of [`pagination_with`].
pub struct PaginationProps {
    page: Model<usize>,
    total: usize,
    page_sizes: Option<(Vec<usize>, Model<usize>)>,
    jump: bool,
    links: Option<String>,
    live_region: bool,
}

impl PaginationProps {
    /// Props for pagination of `total` pages, bound to `page`.
    pub fn new(page: Model<usize>, total: usize) -> Self {
        Self {
            page,
            total,
            page_sizes: None,
            jump: false,
            links: None,
            live_region: false,
        }
    }

    /// Adds a select of page sizes, with one option per entry of `sizes`, bound to `size`.
    #[must_use]
    pub fn page_sizes(mut self, sizes: &[usize], size: Model<usize>) -> Self {
        self.page_sizes = Some((sizes.to_vec(), size));
        self
    }

    /// Adds a number input and a Go button that move to a typed page. The number is clamped to
    /// the page range. Enter in the input also goes.
    #[must_use]
    pub fn jump_input(mut self) -> Self {
        self.jump = true;
        self
    }

    /// Renders each control as an anchor to `base?page=n`, so the list works without script.
    /// Previous and Next on the first and last page have no `href`, and `aria-disabled`.
    #[must_use]
    pub fn links(mut self, base: &str) -> Self {
        self.links = Some(base.to_owned());
        self
    }

    /// Adds a polite status line that reads "Page n of m" after each change.
    #[must_use]
    pub fn live_region(mut self) -> Self {
        self.live_region = true;
        self
    }
}

/// The state that the controls of one pagination share.
struct Nav<R: Renderer> {
    page: Model<usize>,
    total: usize,
    /// The page-number controls, so focus can move to the new current page.
    pages: Rc<RefCell<HashMap<usize, R::Node>>>,
    links: Option<Rc<str>>,
}

impl<R: Renderer> Clone for Nav<R> {
    fn clone(&self) -> Self {
        Self {
            page: self.page,
            total: self.total,
            pages: Rc::clone(&self.pages),
            links: self.links.clone(),
        }
    }
}

impl<R: Renderer> Nav<R> {
    fn current(&self) -> usize {
        clamp_page(self.page.get(), self.total)
    }

    /// A control that moves to the page `target` returns, or does nothing when it returns `None`.
    /// It is a button, or an anchor when links are on.
    fn control(
        &self,
        r: &Shared<R>,
        class: &str,
        target: impl Fn() -> Option<usize> + Clone + 'static,
    ) -> R::Node {
        let node = match self.links {
            Some(_) => el(r, "a", &[("class", class)]),
            None => el(r, "button", &[("type", "button"), ("class", class)]),
        };
        let page = self.page;
        match &self.links {
            Some(base) => {
                let (base, href_target) = (Rc::clone(base), target.clone());
                bind_attr(r, &node, "href", move || {
                    href_target().map(|p| format!("{base}?page={p}"))
                });
                let aria_target = target.clone();
                bind_attr(r, &node, "aria-disabled", move || {
                    aria_bool(aria_target().is_none())
                });
                let click_target = target.clone();
                add_listener_with(
                    r,
                    &node,
                    "click",
                    Box::new(move || {
                        if let Some(p) = click_target() {
                            page.set(p);
                        }
                    }),
                    ListenerOptions {
                        prevent_default: true,
                        ..ListenerOptions::default()
                    },
                );
            }
            None => {
                let disabled_target = target.clone();
                bind_attr(r, &node, "disabled", move || {
                    html_bool(disabled_target().is_none())
                });
                let click_target = target.clone();
                add_listener(
                    r,
                    &node,
                    "click",
                    Box::new(move || {
                        if let Some(p) = click_target() {
                            page.set(p);
                        }
                    }),
                );
            }
        }

        let (nav, key_r) = (self.clone(), Shared::clone(r));
        add_key_listener(r, &node, move |event: &KeyEvent| {
            if event.alt || event.ctrl || event.meta {
                return;
            }
            let Some(next) = arrow_target(&event.key, nav.current(), nav.total) else {
                return;
            };
            event.prevent_default();
            nav.page.set(next);
            let new_current = nav.pages.borrow().get(&next).cloned();
            if let Some(new_current) = new_current {
                focus(&key_r, &new_current);
            }
        });
        node
    }

    /// The control for page `number`. It is marked `aria-current` while it is the current page.
    fn page_node(&self, r: &Shared<R>, number: usize) -> R::Node {
        let node = self.control(r, "penoos-page", move || Some(number));
        text_in(r, &node, &number.to_string());
        let nav = self.clone();
        bind_attr(r, &node, "aria-current", move || {
            (nav.current() == number).then(|| "page".to_owned())
        });
        self.pages.borrow_mut().insert(number, node.clone());
        node
    }
}

/// Builds pagination bound to `page`, with the plain markup. See [`pagination_with`] for the
/// options.
pub fn pagination<R: Renderer>(r: &Shared<R>, page: Model<usize>, total: usize) -> R::Node {
    pagination_with(r, PaginationProps::new(page, total))
}

/// Builds pagination from `props`.
pub fn pagination_with<R: Renderer>(r: &Shared<R>, props: PaginationProps) -> R::Node {
    let PaginationProps {
        page,
        total,
        page_sizes,
        jump,
        links,
        live_region,
    } = props;
    let nav_el = el(r, "nav", &[("aria-label", "Pagination")]);
    let nav: Nav<R> = Nav {
        page,
        total,
        pages: Rc::new(RefCell::new(HashMap::new())),
        links: links.map(Rc::from),
    };
    let current = {
        let nav = nav.clone();
        move || nav.current()
    };

    let prev = nav.control(r, "penoos-page penoos-page--prev", {
        let nav = nav.clone();
        move || {
            let now = nav.current();
            (now > 1).then(|| now - 1)
        }
    });
    text_in(r, &prev, "Previous");
    append_child(r, &nav_el, &prev);

    let items_nav = nav.clone();
    for_each(
        r,
        &nav_el,
        move || page_items(current(), total),
        |item: &Item| *item,
        move |r: &Shared<R>, item: &Item| match *item {
            Item::Page { number } => items_nav.page_node(r, number),
            Item::Gap { .. } => {
                let node = el(
                    r,
                    "span",
                    &[("class", "penoos-page-gap"), ("aria-hidden", "true")],
                );
                text_in(r, &node, "…");
                node
            }
        },
    );

    let next = nav.control(r, "penoos-page penoos-page--next", {
        let nav = nav.clone();
        move || {
            let now = nav.current();
            (now < total).then(|| now + 1)
        }
    });
    text_in(r, &next, "Next");
    append_child(r, &nav_el, &next);

    if jump {
        append_child(r, &nav_el, &jump_group(r, page, total));
    }
    if let Some((sizes, size)) = page_sizes {
        append_child(r, &nav_el, &size_select(r, &sizes, size));
    }
    if live_region {
        let status = el(
            r,
            "span",
            &[("role", "status"), ("class", "penoos-page-status")],
        );
        let text = create_text(r, "");
        append_child(r, &status, &text);
        let status_nav = nav.clone();
        bind(r, &text, move |r, node| {
            let now = status_nav.current();
            let message = if total == 0 {
                String::new()
            } else {
                format!("Page {now} of {total}")
            };
            set_text(r, node, &message);
        });
        append_child(r, &nav_el, &status);
    }
    nav_el
}

/// The page to move to for an arrow key from `current`: one page back for Left, one forward for
/// Right, within `1..=total`. `None` for other keys and at the ends.
fn arrow_target(key: &str, current: usize, total: usize) -> Option<usize> {
    match key {
        "ArrowLeft" => (current > 1).then(|| current - 1),
        "ArrowRight" => (current < total).then(|| current + 1),
        _ => None,
    }
}

/// A number input and a Go button. Go, or Enter in the input, moves to the typed page, clamped
/// to `1..=total`.
fn jump_group<R: Renderer>(r: &Shared<R>, page: Model<usize>, total: usize) -> R::Node {
    let group = el(r, "span", &[("class", "penoos-page-jump")]);
    let input = el(
        r,
        "input",
        &[
            ("type", "number"),
            ("class", "penoos-page-jump__input"),
            ("min", "1"),
            ("aria-label", "Go to page"),
        ],
    );
    if total > 0 {
        set_attribute(r, &input, "max", &total.to_string());
    }
    let go = el(
        r,
        "button",
        &[("type", "button"), ("class", "penoos-page-jump__go")],
    );
    text_in(r, &go, "Go");

    let go_to: Rc<dyn Fn()> = {
        let (shared, input) = (Shared::clone(r), input.clone());
        Rc::new(move || {
            let raw = shared.borrow().read_value(&input);
            if let (Ok(typed), true) = (raw.trim().parse::<i64>(), total > 0) {
                page.set(typed.clamp(1, total as i64) as usize);
            }
        })
    };
    let click_go = Rc::clone(&go_to);
    add_listener(r, &go, "click", Box::new(move || click_go()));
    add_key_listener(r, &input, move |event: &KeyEvent| {
        if event.key == "Enter" {
            event.prevent_default();
            go_to();
        }
    });

    append_child(r, &group, &input);
    append_child(r, &group, &go);
    group
}

/// A select with one option per page size. Choosing one writes the size to `size`.
fn size_select<R: Renderer>(r: &Shared<R>, sizes: &[usize], size: Model<usize>) -> R::Node {
    let select = el(
        r,
        "select",
        &[
            ("class", "penoos-page-size"),
            ("aria-label", "Items per page"),
        ],
    );
    for option_size in sizes {
        let option = el(r, "option", &[("value", &option_size.to_string())]);
        text_in(r, &option, &option_size.to_string());
        append_child(r, &select, &option);
    }
    bind(r, &select, move |r, node| {
        let text = size.get().to_string();
        if r.borrow().read_value(node) != text {
            r.borrow_mut().write_value(node, &text);
        }
    });
    let (shared, node) = (Shared::clone(r), select.clone());
    add_listener(
        r,
        &select,
        "change",
        Box::new(move || {
            let raw = shared.borrow().read_value(&node);
            if let Ok(chosen) = raw.parse::<usize>() {
                if chosen > 0 {
                    size.set(chosen);
                }
            }
        }),
    );
    select
}

fn clamp_page(page: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        page.clamp(1, total)
    }
}

/// The page numbers to show for `current` (already clamped), with gaps between them.
fn page_items(current: usize, total: usize) -> Vec<Item> {
    if total == 0 {
        return Vec::new();
    }
    let mut shown = BTreeSet::from([1, total]);
    shown.extend(current.saturating_sub(1).max(1)..=(current + 1).min(total));

    let mut items = Vec::new();
    let mut previous: Option<usize> = None;
    for page in shown {
        match previous {
            Some(p) if page - p == 2 => items.push(Item::Page { number: p + 1 }),
            Some(p) if page - p > 2 => items.push(Item::Gap { next: page }),
            _ => {}
        }
        items.push(Item::Page { number: page });
        previous = Some(page);
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_reactive::Signal;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    type R = RecordingRenderer;

    fn fixture(page: usize, total: usize) -> (Mounted<R>, Model<usize>) {
        let model = Model::new(Signal::new(page));
        let m = mount(|r| pagination(r, model, total), RecordingRenderer::new());
        (m, model)
    }

    fn buttons(m: &Mounted<R>) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        r.children(m.root).to_vec()
    }

    fn text_of(m: &Mounted<R>, node: RecordedNode) -> String {
        let r = m.renderer.borrow();
        let mut out = String::new();
        let mut stack = vec![node];
        while let Some(n) = stack.pop() {
            if let Some(t) = r.text(n) {
                out.push_str(t);
            }
            stack.extend(r.children(n).iter().rev());
        }
        out
    }

    /// The visible entries of the nav, in order. Skips the empty marker that `for_each` leaves.
    fn labels(m: &Mounted<R>) -> Vec<String> {
        buttons(m)
            .into_iter()
            .map(|n| text_of(m, n))
            .filter(|label| !label.is_empty())
            .collect()
    }

    fn entry(m: &Mounted<R>, label: &str) -> RecordedNode {
        buttons(m)
            .into_iter()
            .find(|n| text_of(m, *n) == label)
            .expect("entry with label")
    }

    fn disabled(m: &Mounted<R>, label: &str) -> bool {
        m.renderer
            .borrow()
            .attr(entry(m, label), "disabled")
            .is_some()
    }

    #[test]
    fn long_list_shows_edges_window_and_ellipses() {
        let (m, _) = fixture(5, 10);
        assert_eq!(
            labels(&m),
            ["Previous", "1", "…", "4", "5", "6", "…", "10", "Next"]
        );
    }

    #[test]
    fn single_page_gap_shows_the_missing_page() {
        let (m, _) = fixture(1, 4);
        assert_eq!(labels(&m), ["Previous", "1", "2", "3", "4", "Next"]);
    }

    #[test]
    fn current_page_has_aria_current() {
        let (m, _) = fixture(5, 10);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(entry(&m, "5"), "aria-current"), Some("page"));
        assert_eq!(r.attr(entry(&m, "4"), "aria-current"), None);
    }

    #[test]
    fn previous_and_next_are_disabled_at_the_ends() {
        let (first, _) = fixture(1, 4);
        assert!(disabled(&first, "Previous"));
        assert!(!disabled(&first, "Next"));
        let (last, _) = fixture(4, 4);
        assert!(!disabled(&last, "Previous"));
        assert!(disabled(&last, "Next"));
    }

    #[test]
    fn previous_and_next_move_one_page_within_the_bounds() {
        let (m, page) = fixture(1, 3);
        RecordingRenderer::fire(&m.renderer, entry(&m, "Previous"), "click");
        assert_eq!(page.get(), 1);
        RecordingRenderer::fire(&m.renderer, entry(&m, "Next"), "click");
        assert_eq!(page.get(), 2);
        RecordingRenderer::fire(&m.renderer, entry(&m, "Next"), "click");
        RecordingRenderer::fire(&m.renderer, entry(&m, "Next"), "click");
        assert_eq!(page.get(), 3);
    }

    #[test]
    fn page_number_selects_that_page() {
        let (m, page) = fixture(1, 10);
        RecordingRenderer::fire(&m.renderer, entry(&m, "2"), "click");
        assert_eq!(page.get(), 2);
        assert_eq!(
            m.renderer.borrow().attr(entry(&m, "2"), "aria-current"),
            Some("page")
        );
    }

    #[test]
    fn model_change_redraws_the_page_list() {
        let (m, page) = fixture(1, 10);
        page.set(10);
        assert_eq!(labels(&m), ["Previous", "1", "…", "9", "10", "Next"]);
        assert_eq!(
            m.renderer.borrow().attr(entry(&m, "10"), "aria-current"),
            Some("page")
        );
        assert!(disabled(&m, "Next"));
    }

    #[test]
    fn out_of_range_page_is_clamped_for_display() {
        let (m, _) = fixture(99, 3);
        assert_eq!(
            m.renderer.borrow().attr(entry(&m, "3"), "aria-current"),
            Some("page")
        );
        assert!(disabled(&m, "Next"));
    }

    #[test]
    fn zero_pages_show_no_numbers_and_no_moves() {
        let (m, page) = fixture(1, 0);
        assert_eq!(labels(&m), ["Previous", "Next"]);
        assert!(disabled(&m, "Previous"));
        assert!(disabled(&m, "Next"));
        RecordingRenderer::fire(&m.renderer, entry(&m, "Next"), "click");
        assert_eq!(page.get(), 1);
    }

    fn built(
        page: usize,
        total: usize,
        configure: impl FnOnce(PaginationProps) -> PaginationProps,
    ) -> (Mounted<R>, Model<usize>) {
        let model = Model::new(Signal::new(page));
        let props = configure(PaginationProps::new(model, total));
        (
            mount(|r| pagination_with(r, props), RecordingRenderer::new()),
            model,
        )
    }

    fn find_tag(
        m: &Mounted<R>,
        node: RecordedNode,
        tag: &str,
        class: &str,
    ) -> Option<RecordedNode> {
        let children = {
            let r = m.renderer.borrow();
            if r.tag(node) == Some(tag) && crate::util::has_class_attr(&r, node, class) {
                return Some(node);
            }
            r.children(node).to_vec()
        };
        children
            .into_iter()
            .find_map(|child| find_tag(m, child, tag, class))
    }

    fn type_value(m: &Mounted<R>, node: RecordedNode, value: &str) {
        penoos_view::set_attribute(&m.renderer, &node, "value", value);
    }

    #[test]
    fn page_size_select_writes_the_chosen_size() {
        let size = Model::new(Signal::new(10usize));
        let page = Model::new(Signal::new(1));
        let props = PaginationProps::new(page, 5).page_sizes(&[10, 25, 50], size);
        let m = mount(|r| pagination_with(r, props), RecordingRenderer::new());
        let select = find_tag(&m, m.root, "select", "penoos-page-size").unwrap();
        assert_eq!(m.renderer.borrow().read_value(&select), "10");
        type_value(&m, select, "25");
        RecordingRenderer::fire(&m.renderer, select, "change");
        assert_eq!(size.get(), 25);
    }

    #[test]
    fn jump_input_moves_to_the_typed_page_clamped_to_the_range() {
        let (m, page) = built(1, 4, PaginationProps::jump_input);
        let input = find_tag(&m, m.root, "input", "penoos-page-jump__input").unwrap();
        let go = find_tag(&m, m.root, "button", "penoos-page-jump__go").unwrap();
        type_value(&m, input, "3");
        RecordingRenderer::fire(&m.renderer, go, "click");
        assert_eq!(page.get(), 3);
        type_value(&m, input, "99");
        RecordingRenderer::fire(&m.renderer, go, "click");
        assert_eq!(
            page.get(),
            4,
            "a page past the end is clamped to the last page"
        );
        type_value(&m, input, "-2");
        RecordingRenderer::fire_key(&m.renderer, input, "Enter");
        assert_eq!(
            page.get(),
            1,
            "Enter goes too, and a page before the start is clamped"
        );
    }

    #[test]
    fn links_render_anchors_with_hrefs_and_disable_the_ends() {
        let (m, page) = built(1, 3, |p| p.links("/docs"));
        let next = entry(&m, "Next");
        {
            let r = m.renderer.borrow();
            assert_eq!(r.tag(next), Some("a"));
            assert_eq!(r.attr(next, "href"), Some("/docs?page=2"));
            assert_eq!(r.attr(entry(&m, "1"), "href"), Some("/docs?page=1"));
        }
        let previous = entry(&m, "Previous");
        assert_eq!(m.renderer.borrow().attr(previous, "href"), None);
        assert_eq!(
            m.renderer.borrow().attr(previous, "aria-disabled"),
            Some("true")
        );
        let options = m.renderer.borrow().listener_options(next, "click");
        assert!(
            options.is_some_and(|o| o.prevent_default),
            "script keeps the page in place"
        );
        RecordingRenderer::fire(&m.renderer, next, "click");
        assert_eq!(page.get(), 2);
    }

    #[test]
    fn arrow_keys_move_the_page_and_focus_the_new_current_page() {
        let (m, page) = built(1, 5, |p| p);
        RecordingRenderer::fire_key(&m.renderer, entry(&m, "1"), "ArrowRight");
        assert_eq!(page.get(), 2);
        assert_eq!(m.renderer.borrow().focused(), Some(entry(&m, "2")));
        RecordingRenderer::fire_key(&m.renderer, entry(&m, "2"), "ArrowLeft");
        assert_eq!(page.get(), 1);
        assert_eq!(m.renderer.borrow().focused(), Some(entry(&m, "1")));
        RecordingRenderer::fire_key(&m.renderer, entry(&m, "1"), "ArrowLeft");
        assert_eq!(page.get(), 1, "no move before the first page");
    }

    #[test]
    fn live_region_announces_the_current_page() {
        let (m, page) = built(2, 4, PaginationProps::live_region);
        let status = find_tag(&m, m.root, "span", "penoos-page-status").unwrap();
        assert_eq!(m.renderer.borrow().attr(status, "role"), Some("status"));
        assert_eq!(text_of(&m, status), "Page 2 of 4");
        page.set(3);
        assert_eq!(text_of(&m, status), "Page 3 of 4");
    }
}
