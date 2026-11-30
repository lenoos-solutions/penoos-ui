//! Bottom navigation: a row of destinations at the bottom of a screen, one of them selected.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `active` | required | A `Model<usize>`: the index of the selected item. Reactive both ways. |
//! | `items` | required | One button per label. |
//!
//! Behavior: a click selects an item. The selected item has the `is-active` class. Keyboard: each
//! item is a native button in the tab order, and Enter or Space selects it. Arrow keys are not
//! handled, because a navigation landmark keeps the Tab order.
//!
//! Accessibility: a `nav` labelled "Bottom navigation". The selected item has
//! `aria-current="page"`.

use penoos_view::{add_listener, append_child, Model, Renderer, Shared};

use crate::util::{bind, bind_attr, el, text_in};

/// Builds a bottom navigation bar bound to `active`.
pub fn bottom_navigation<R: Renderer>(
    r: &Shared<R>,
    active: Model<usize>,
    items: &[&str],
) -> R::Node {
    let nav = el(r, "nav", &[("aria-label", "Bottom navigation")]);
    for (i, label) in items.iter().enumerate() {
        let item = el(
            r,
            "button",
            &[("type", "button"), ("class", "penoos-bottom-nav-item")],
        );
        text_in(r, &item, label);
        bind_attr(r, &item, "aria-current", move || {
            (active.get() == i).then(|| "page".to_owned())
        });
        bind(r, &item, move |r, node| {
            penoos_view::set_class(r, node, "is-active", active.get() == i);
        });
        add_listener(r, &item, "click", Box::new(move || active.set(i)));
        append_child(r, &nav, &item);
    }
    nav
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_reactive::Signal;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    type R = RecordingRenderer;

    fn fixture(selected: usize) -> (Mounted<R>, Model<usize>) {
        let active = Model::new(Signal::new(selected));
        let m = mount(
            |r| bottom_navigation(r, active, &["Home", "Search", "Profile"]),
            RecordingRenderer::new(),
        );
        (m, active)
    }

    fn item(m: &Mounted<R>, i: usize) -> RecordedNode {
        m.renderer.borrow().children(m.root)[i]
    }

    #[test]
    fn selected_item_is_the_current_page() {
        let (m, _) = fixture(1);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "aria-label"), Some("Bottom navigation"));
        assert_eq!(r.attr(item(&m, 1), "aria-current"), Some("page"));
        assert_eq!(r.attr(item(&m, 0), "aria-current"), None);
        assert!(r.has_class(item(&m, 1), "is-active"));
        assert!(!r.has_class(item(&m, 2), "is-active"));
    }

    #[test]
    fn click_selects_an_item() {
        let (m, active) = fixture(0);
        RecordingRenderer::fire(&m.renderer, item(&m, 2), "click");
        assert_eq!(active.get(), 2);
        assert_eq!(
            m.renderer.borrow().attr(item(&m, 2), "aria-current"),
            Some("page")
        );
        assert_eq!(m.renderer.borrow().attr(item(&m, 0), "aria-current"), None);
    }

    #[test]
    fn model_change_moves_the_selection() {
        let (m, active) = fixture(0);
        active.set(1);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(item(&m, 1), "aria-current"), Some("page"));
        assert!(r.has_class(item(&m, 1), "is-active"));
        assert!(!r.has_class(item(&m, 0), "is-active"));
    }
}
