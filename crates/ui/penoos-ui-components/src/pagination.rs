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
//!
//! Accessibility: a `nav` labelled "Pagination". The current page has `aria-current="page"`.
//! Disabled buttons leave the tab order. Keyboard: Tab moves between the buttons, and Enter or
//! Space presses one.

use std::collections::BTreeSet;

use penoos_reactive::untrack;
use penoos_view::{add_listener, append_child, for_each, set_attribute, Model, Renderer, Shared};

use crate::util::{bind_attr, el, html_bool, text_in};

/// One entry of the page list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Item {
    Page {
        number: usize,
        current: bool,
    },
    /// Pages before `next` are hidden here.
    Gap {
        next: usize,
    },
}

/// Builds pagination bound to `page`.
pub fn pagination<R: Renderer>(r: &Shared<R>, page: Model<usize>, total: usize) -> R::Node {
    let nav = el(r, "nav", &[("aria-label", "Pagination")]);
    let current = move || clamp_page(page.get(), total);

    let prev = el(
        r,
        "button",
        &[
            ("type", "button"),
            ("class", "penoos-page penoos-page--prev"),
        ],
    );
    text_in(r, &prev, "Previous");
    bind_attr(r, &prev, "disabled", move || html_bool(current() <= 1));
    add_listener(
        r,
        &prev,
        "click",
        Box::new(move || {
            let c = untrack(current);
            if c > 1 {
                page.set(c - 1);
            }
        }),
    );
    append_child(r, &nav, &prev);

    for_each(
        r,
        &nav,
        move || page_items(current(), total),
        |item: &Item| *item,
        move |r: &Shared<R>, item: &Item| match *item {
            Item::Page { number, current } => {
                let node = el(r, "button", &[("type", "button"), ("class", "penoos-page")]);
                text_in(r, &node, &number.to_string());
                if current {
                    set_attribute(r, &node, "aria-current", "page");
                }
                add_listener(r, &node, "click", Box::new(move || page.set(number)));
                node
            }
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

    let next = el(
        r,
        "button",
        &[
            ("type", "button"),
            ("class", "penoos-page penoos-page--next"),
        ],
    );
    text_in(r, &next, "Next");
    bind_attr(r, &next, "disabled", move || html_bool(current() >= total));
    add_listener(
        r,
        &next,
        "click",
        Box::new(move || {
            let c = untrack(current);
            if c < total {
                page.set(c + 1);
            }
        }),
    );
    append_child(r, &nav, &next);
    nav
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
            Some(p) if page - p == 2 => items.push(Item::Page {
                number: p + 1,
                current: false,
            }),
            Some(p) if page - p > 2 => items.push(Item::Gap { next: page }),
            _ => {}
        }
        items.push(Item::Page {
            number: page,
            current: page == current,
        });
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
}
