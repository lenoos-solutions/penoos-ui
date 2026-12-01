//! Breadcrumb: the trail from the top of the site to the current page.
//!
//! | Param | Notes |
//! |-------|-------|
//! | `items` | Labels from the top level down. The last item is the current page. An empty list shows an empty trail. |
//!
//! Behavior: static. Each item is text, and a "/" separator sits between items.
//!
//! Accessibility: a `nav` labelled "Breadcrumb" over an `ol`. The last item has
//! `aria-current="page"`. Separators are hidden from assistive technology.

use penoos_view::{append_child, set_attribute, Renderer, Shared};

use crate::util::{el, text_in};

/// Builds a breadcrumb trail. The last item is the current page.
pub fn breadcrumb<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    breadcrumb_with_current(r, items, items.len().saturating_sub(1))
}

/// Builds a breadcrumb trail whose `current` index is the current page.
///
/// Use this when the current page is not the last item, for example a trail that ends in a
/// child page of the current one. An index past the end marks no item.
pub fn breadcrumb_with_current<R: Renderer>(
    r: &Shared<R>,
    items: &[&str],
    current: usize,
) -> R::Node {
    let nav = el(
        r,
        "nav",
        &[("aria-label", "Breadcrumb"), ("class", "penoos-breadcrumb")],
    );
    let list = el(r, "ol", &[]);
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            let separator = el(
                r,
                "li",
                &[
                    ("class", "penoos-breadcrumb__separator"),
                    ("aria-hidden", "true"),
                ],
            );
            text_in(r, &separator, "/");
            append_child(r, &list, &separator);
        }
        let entry = el(r, "li", &[]);
        if i == current {
            set_attribute(r, &entry, "aria-current", "page");
        }
        text_in(r, &entry, item);
        append_child(r, &list, &entry);
    }
    append_child(r, &nav, &list);
    nav
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    type R = RecordingRenderer;

    fn mount_trail(items: &'static [&'static str]) -> Mounted<R> {
        mount(|r| breadcrumb(r, items), RecordingRenderer::new())
    }

    /// The `li` nodes of the trail, separators included.
    fn list_items(m: &Mounted<R>) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        let list = r.children(m.root)[0];
        r.children(list).to_vec()
    }

    #[test]
    fn trail_is_a_labelled_nav_over_a_list() {
        let m = mount_trail(&["Home"]);
        let r = m.renderer.borrow();
        assert_eq!(r.tag(m.root), Some("nav"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Breadcrumb"));
        assert_eq!(r.tag(r.children(m.root)[0]), Some("ol"));
    }

    #[test]
    fn last_item_is_the_current_page() {
        let m = mount_trail(&["Home", "Docs", "Page"]);
        let r = m.renderer.borrow();
        let items = list_items(&m);
        assert_eq!(items.len(), 5);
        assert_eq!(r.attr(items[4], "aria-current"), Some("page"));
        assert_eq!(r.attr(items[2], "aria-current"), None);
        assert_eq!(r.text(r.children(items[4])[0]), Some("Page"));
    }

    #[test]
    fn separators_sit_between_items_and_are_hidden() {
        let m = mount_trail(&["Home", "Docs", "Page"]);
        let r = m.renderer.borrow();
        let items = list_items(&m);
        for index in [1, 3] {
            assert_eq!(r.attr(items[index], "aria-hidden"), Some("true"));
            assert_eq!(r.text(r.children(items[index])[0]), Some("/"));
        }
    }

    #[test]
    fn single_item_has_no_separator() {
        let m = mount_trail(&["Home"]);
        let r = m.renderer.borrow();
        let items = list_items(&m);
        assert_eq!(items.len(), 1);
        assert_eq!(r.attr(items[0], "aria-current"), Some("page"));
    }

    #[test]
    fn current_flag_can_sit_on_an_item_before_the_last() {
        let m = mount(
            |r| breadcrumb_with_current(r, &["Home", "Docs", "Page"], 1),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let items = list_items(&m);
        assert_eq!(r.attr(items[2], "aria-current"), Some("page"));
        assert_eq!(r.attr(items[4], "aria-current"), None);
    }
}
