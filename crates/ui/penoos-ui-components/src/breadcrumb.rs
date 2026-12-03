//! Breadcrumb: the trail from the top of the site to the current page.
//!
//! | Param | Notes |
//! |-------|-------|
//! | `items` | Labels from the top level down. The last item is the current page. An empty list shows an empty trail. |
//!
//! Behavior: a static list by default. Each item is a list item. [`BreadcrumbProps::max_items`]
//! collapses the middle of a deep trail behind an ellipsis button, and the button shows all of it.
//! Separators are hidden from assistive technology.
//!
//! Accessibility: a `nav` labelled "Breadcrumb" over an `ol`. The last item has
//! `aria-current="page"`. Separators are hidden from assistive technology.

use penoos_ui_reactive::Signal;
use penoos_ui_view::{Renderer, Shared, add_listener, append_child, set_attribute};

use crate::util::{bind_attr, el, html_bool, text_in};

/// One level of a trail: its label, and an `href` when the level links to a page.
pub struct BreadcrumbItem {
    label: String,
    href: Option<String>,
}

impl BreadcrumbItem {
    /// A level with no link, such as the current page.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            href: None,
        }
    }

    /// A level that links to `href`.
    pub fn link(label: &str, href: &str) -> Self {
        Self {
            label: label.to_owned(),
            href: Some(href.to_owned()),
        }
    }
}

/// The props of [`breadcrumb_with`]. Start from [`BreadcrumbProps::new`] and add options.
pub struct BreadcrumbProps {
    items: Vec<BreadcrumbItem>,
    current: usize,
    separator: String,
    max_items: Option<usize>,
}

impl BreadcrumbProps {
    /// Props for a trail of `items`, whose last item is the current page.
    pub fn new(items: Vec<BreadcrumbItem>) -> Self {
        let current = items.len().saturating_sub(1);
        Self {
            items,
            current,
            separator: "/".to_owned(),
            max_items: None,
        }
    }

    /// Marks the item at `index` as the current page. An index past the end marks none.
    #[must_use]
    pub fn current(mut self, index: usize) -> Self {
        self.current = index;
        self
    }

    /// Sets the text between two levels, such as a chevron icon. It is hidden from assistive
    /// technology.
    #[must_use]
    pub fn separator(mut self, text: &str) -> Self {
        self.separator = text.to_owned();
        self
    }

    /// Shows at most `count` levels. A deeper trail shows the first level, an ellipsis button,
    /// and the last levels. The button shows the whole trail. A `count` below two counts as two.
    #[must_use]
    pub fn max_items(mut self, count: usize) -> Self {
        self.max_items = Some(count);
        self
    }
}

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
    let props = BreadcrumbProps::new(items.iter().map(|item| BreadcrumbItem::new(item)).collect())
        .current(current);
    breadcrumb_with(r, props)
}

/// The first index of the collapsed tail of a trail of `len` levels, or `None` when the trail
/// fits in `max` levels. Levels before the tail are hidden, except the first. The tail keeps at
/// least the last level.
fn collapse_start(len: usize, max: Option<usize>) -> Option<usize> {
    let max = max?.max(2);
    if len <= max {
        return None;
    }
    let tail = (max - 2).max(1);
    Some(len - tail)
}

/// Builds a breadcrumb trail from `props`.
pub fn breadcrumb_with<R: Renderer>(r: &Shared<R>, props: BreadcrumbProps) -> R::Node {
    let BreadcrumbProps {
        items,
        current,
        separator,
        max_items,
    } = props;
    let len = items.len();
    let nav = el(
        r,
        "nav",
        &[("aria-label", "Breadcrumb"), ("class", "penoos-breadcrumb")],
    );
    let list = el(r, "ol", &[]);
    let collapse = collapse_start(len, max_items);
    let expanded = Signal::new(false);
    // Whether the level at `index` is hidden by the collapsed trail.
    let hidden_level = move |index: usize| {
        collapse.is_some_and(|start| !expanded.get() && (1..start).contains(&index))
    };
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            let separator_node = el(
                r,
                "li",
                &[
                    ("class", "penoos-breadcrumb__separator"),
                    ("aria-hidden", "true"),
                ],
            );
            text_in(r, &separator_node, &separator);
            if collapse.is_some() {
                bind_attr(r, &separator_node, "hidden", move || {
                    html_bool(
                        collapse.is_some_and(|start| !expanded.get() && (2..start).contains(&i)),
                    )
                });
            }
            append_child(r, &list, &separator_node);
        }
        if i == 1 && collapse.is_some() {
            let ellipsis = el(r, "li", &[("class", "penoos-breadcrumb__ellipsis")]);
            let button = el(
                r,
                "button",
                &[
                    ("type", "button"),
                    ("class", "penoos-breadcrumb__more"),
                    ("aria-label", &format!("Show all {len} levels")),
                ],
            );
            text_in(r, &button, "…");
            add_listener(r, &button, "click", Box::new(move || expanded.set(true)));
            bind_attr(r, &ellipsis, "hidden", move || html_bool(expanded.get()));
            append_child(r, &ellipsis, &button);
            append_child(r, &list, &ellipsis);
        }
        let entry = el(r, "li", &[]);
        if i == current {
            set_attribute(r, &entry, "aria-current", "page");
        }
        if let Some(href) = &item.href {
            let link = el(r, "a", &[("href", href)]);
            text_in(r, &link, &item.label);
            append_child(r, &entry, &link);
        } else {
            text_in(r, &entry, &item.label);
        }
        if collapse.is_some() {
            bind_attr(r, &entry, "hidden", move || html_bool(hidden_level(i)));
        }
        append_child(r, &list, &entry);
    }
    append_child(r, &nav, &list);
    nav
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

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

    #[test]
    fn link_items_render_anchors_with_hrefs() {
        let m = mount(
            |r| {
                breadcrumb_with(
                    r,
                    BreadcrumbProps::new(vec![
                        BreadcrumbItem::link("Home", "/"),
                        BreadcrumbItem::new("Page"),
                    ]),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let items = list_items(&m);
        let link = r.children(items[0])[0];
        assert_eq!(r.tag(link), Some("a"));
        assert_eq!(r.attr(link, "href"), Some("/"));
        assert_eq!(r.text(r.children(link)[0]), Some("Home"));
    }

    #[test]
    fn separator_text_is_customizable() {
        let m = mount(
            |r| {
                breadcrumb_with(
                    r,
                    BreadcrumbProps::new(vec![BreadcrumbItem::new("A"), BreadcrumbItem::new("B")])
                        .separator("›"),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let items = list_items(&m);
        assert_eq!(r.text(r.children(items[1])[0]), Some("›"));
    }

    fn hidden(m: &Mounted<R>, node: RecordedNode) -> bool {
        m.renderer.borrow().attr(node, "hidden").is_some()
    }

    #[test]
    fn deep_trail_collapses_the_middle_and_an_ellipsis_expands_it() {
        let m = mount(
            |r| {
                breadcrumb_with(
                    r,
                    BreadcrumbProps::new(
                        ["A", "B", "C", "D", "E"]
                            .into_iter()
                            .map(BreadcrumbItem::new)
                            .collect(),
                    )
                    .max_items(3),
                )
            },
            RecordingRenderer::new(),
        );
        // Order: A, sep, ellipsis, B, sep, C, sep, D, sep, E.
        let items = list_items(&m);
        assert_eq!(items.len(), 10);
        assert!(hidden(&m, items[3]) && hidden(&m, items[5]) && hidden(&m, items[7]));
        assert!(!hidden(&m, items[1]), "the separator after A stays");
        assert!(!hidden(&m, items[2]), "the ellipsis is shown");
        assert!(hidden(&m, items[4]) && hidden(&m, items[6]));
        assert!(
            !hidden(&m, items[8]) && !hidden(&m, items[9]),
            "the tail stays"
        );

        let button = m.renderer.borrow().children(items[2])[0];
        RecordingRenderer::fire(&m.renderer, button, "click");
        let items = list_items(&m);
        assert!(!hidden(&m, items[3]) && !hidden(&m, items[5]) && !hidden(&m, items[7]));
        assert!(
            hidden(&m, items[2]),
            "the ellipsis goes once the trail is open"
        );
    }
}
