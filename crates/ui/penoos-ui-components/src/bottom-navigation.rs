//! Bottom navigation: a row of destinations at the bottom of a screen, one of them selected.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `active` | required | A `Model<usize>`: the index of the selected item. Reactive both ways. |
//! | `items` | required | One button per label. |
//! | `badge` | none | A count on an item, such as unread messages. Named "n new" for assistive technology. |
//! | `icon` | none | A decorative glyph before an item's label. Hidden from assistive technology. |
//! | `hide_when` | none | A `Signal<bool>`. When true the bar gets the `hidden` attribute, for example while the on-screen keyboard is open. |
//!
//! Behavior: a click selects an item. The selected item has the `is-active` class. Keyboard: each
//! item is a native button in the tab order, and Enter or Space selects it. Arrow keys are not
//! handled, because a navigation landmark keeps the Tab order.
//!
//! Accessibility: a `nav` labelled "Bottom navigation". The selected item has
//! `aria-current="page"`. A polite status line after the items repeats the selected label, for
//! screen readers that do not announce `aria-current`.

use std::rc::Rc;

use penoos_reactive::Signal;
use penoos_view::{
    add_listener, append_child, create_text, set_attribute, set_text, Model, Prop, Renderer, Shared,
};

use crate::util::{bind, bind_attr, el, html_bool, text_in};

/// The props of [`bottom_navigation_with`]. Start from [`BottomNavigationProps::new`].
pub struct BottomNavigationProps {
    active: Model<usize>,
    items: Vec<String>,
    icons: Vec<Option<String>>,
    badges: Vec<Option<usize>>,
    hide_when: Option<Prop<bool>>,
}

impl BottomNavigationProps {
    /// Props for a bar with one item per label, whose selection is `active`.
    pub fn new(active: Model<usize>, items: &[&str]) -> Self {
        Self {
            active,
            items: items.iter().map(|item| (*item).to_owned()).collect(),
            icons: Vec::new(),
            badges: Vec::new(),
            hide_when: None,
        }
    }

    /// Shows `count` on item `index`, read as "count new" by assistive technology.
    #[must_use]
    pub fn badge(mut self, index: usize, count: usize) -> Self {
        if self.badges.len() <= index {
            self.badges.resize(index + 1, None);
        }
        self.badges[index] = Some(count);
        self
    }

    /// Shows `text`, such as a glyph, before the label of item `index`. The glyph is decorative:
    /// the label is the item's name.
    #[must_use]
    pub fn icon(mut self, index: usize, text: &str) -> Self {
        if self.icons.len() <= index {
            self.icons.resize(index + 1, None);
        }
        self.icons[index] = Some(text.to_owned());
        self
    }

    /// Hides the bar while `hidden` is true.
    #[must_use]
    pub fn hide_when(mut self, hidden: Signal<bool>) -> Self {
        self.hide_when = Some(Prop::new(hidden));
        self
    }
}

/// Builds a bottom navigation bar bound to `active`.
pub fn bottom_navigation<R: Renderer>(
    r: &Shared<R>,
    active: Model<usize>,
    items: &[&str],
) -> R::Node {
    bottom_navigation_with(r, BottomNavigationProps::new(active, items))
}

/// Builds a bottom navigation bar from `props`.
pub fn bottom_navigation_with<R: Renderer>(r: &Shared<R>, props: BottomNavigationProps) -> R::Node {
    let BottomNavigationProps {
        active,
        items,
        icons,
        badges,
        hide_when,
    } = props;
    let nav = el(r, "nav", &[("aria-label", "Bottom navigation")]);
    if let Some(hidden) = hide_when {
        bind_attr(r, &nav, "hidden", move || html_bool(hidden.get()));
    }
    for (i, label) in items.iter().enumerate() {
        let item = el(
            r,
            "button",
            &[("type", "button"), ("class", "penoos-bottom-nav-item")],
        );
        if let Some(Some(glyph)) = icons.get(i) {
            let icon = el(
                r,
                "span",
                &[("class", "penoos-bottom-nav-icon"), ("aria-hidden", "true")],
            );
            text_in(r, &icon, glyph);
            append_child(r, &item, &icon);
        }
        text_in(r, &item, label);
        if let Some(Some(count)) = badges.get(i) {
            let badge = el(
                r,
                "span",
                &[
                    ("class", "penoos-bottom-nav-badge"),
                    ("role", "img"),
                    ("aria-label", &format!("{count} new")),
                ],
            );
            text_in(r, &badge, &count.to_string());
            append_child(r, &item, &badge);
        }
        bind_attr(r, &item, "aria-current", move || {
            (active.get() == i).then(|| "page".to_owned())
        });
        bind(r, &item, move |r, node| {
            penoos_view::set_class(r, node, "is-active", active.get() == i);
        });
        add_listener(r, &item, "click", Box::new(move || active.set(i)));
        append_child(r, &nav, &item);
    }

    let labels = Rc::new(items);
    let status = el(
        r,
        "span",
        &[("role", "status"), ("class", "penoos-sr-only")],
    );
    let text = create_text(r, "");
    append_child(r, &status, &text);
    bind(r, &text, move |r, node| {
        let selected = labels.get(active.get()).map_or("", String::as_str);
        set_text(r, node, selected);
    });
    append_child(r, &nav, &status);
    set_attribute(r, &status, "aria-atomic", "true");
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

    #[test]
    fn badge_reads_as_a_count_with_an_accessible_name() {
        let active = Model::new(Signal::new(0));
        let m = mount(
            |r| {
                bottom_navigation_with(
                    r,
                    BottomNavigationProps::new(active, &["Home", "Messages"]).badge(1, 3),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let badge = r.children(item(&m, 1))[1];
        assert_eq!(r.attr(badge, "aria-label"), Some("3 new"));
        assert_eq!(r.text(r.children(badge)[0]), Some("3"));
        assert_eq!(r.children(item(&m, 0)).len(), 1, "no badge without a count");
    }

    #[test]
    fn icon_is_decorative_and_comes_before_the_label() {
        let active = Model::new(Signal::new(0));
        let m = mount(
            |r| {
                bottom_navigation_with(
                    r,
                    BottomNavigationProps::new(active, &["Home"]).icon(0, "⌂"),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let icon = r.children(item(&m, 0))[0];
        assert_eq!(r.attr(icon, "aria-hidden"), Some("true"));
        assert_eq!(r.text(r.children(icon)[0]), Some("⌂"));
        assert_eq!(r.text(r.children(item(&m, 0))[1]), Some("Home"));
    }

    #[test]
    fn hide_when_sets_the_hidden_attribute_on_the_bar() {
        let hidden = Signal::new(false);
        let active = Model::new(Signal::new(0));
        let m = mount(
            |r| {
                bottom_navigation_with(
                    r,
                    BottomNavigationProps::new(active, &["Home"]).hide_when(hidden),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), None);
        hidden.set(true);
        assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), Some(""));
    }

    #[test]
    fn status_line_names_the_selected_item() {
        let (m, active) = fixture(0);
        let status = m.renderer.borrow().children(m.root)[3];
        let text = |m: &Mounted<R>| {
            let r = m.renderer.borrow();
            r.text(r.children(status)[0]).unwrap_or_default().to_owned()
        };
        assert_eq!(text(&m), "Home");
        active.set(2);
        assert_eq!(text(&m), "Profile");
        assert_eq!(m.renderer.borrow().attr(status, "role"), Some("status"));
    }
}
