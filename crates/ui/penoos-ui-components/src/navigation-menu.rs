//! Navigation menu: a site navigation bar whose entries are links or panels of links.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Prefixes the ids of the panels and their triggers. |
//! | `entries` | required | [`NavigationEntry`] values: a link, or a panel that holds links. |
//!
//! Each entry is a list item. A link is an `<a>`. A panel is a `<button>` that shows or hides a
//! panel of links. Only one panel is open at a time, and clicking a link closes the open panel.
//!
//! Keyboard: ArrowRight and ArrowLeft move focus between the top-level entries, stopping at the
//! ends. Enter and Space on a panel trigger toggle its panel (the browser sends a click). ArrowDown
//! on a panel trigger opens its panel and moves focus to the first link. Escape closes the open
//! panel from anywhere in the bar and returns focus to its trigger.
//!
//! Accessibility: the bar is a `<nav>` landmark. Each trigger carries `aria-expanded` and
//! `aria-controls`, and a closed panel is `hidden`.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_platform::Pointer;
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Renderer, Shared, add_key_listener, add_listener, append_child};

use crate::dialog::close_when_outside;
use crate::util::{bind_attr, el, html_bool, text_in};

/// A link in a navigation bar or in one of its panels.
pub struct NavLink {
    label: String,
    href: String,
}

impl NavLink {
    /// A link with `label` that goes to `href`.
    pub fn new(label: &str, href: &str) -> Self {
        Self {
            label: label.to_owned(),
            href: href.to_owned(),
        }
    }
}

/// One entry of a navigation bar.
pub enum NavigationEntry {
    /// A link that is always visible.
    Link(NavLink),
    /// A button that shows a panel of links.
    Panel {
        /// The text of the trigger.
        label: String,
        /// The links shown when the panel is open.
        links: Vec<NavLink>,
    },
}

impl NavigationEntry {
    /// A link entry.
    pub fn link(label: &str, href: &str) -> Self {
        Self::Link(NavLink::new(label, href))
    }

    /// A panel entry that shows `links` when its trigger is opened.
    pub fn panel(label: &str, links: Vec<NavLink>) -> Self {
        Self::Panel {
            label: label.to_owned(),
            links,
        }
    }
}

/// The props of [`navigation_menu`]. `N` is the backend's node type; it is inferred from
/// [`navigation_menu`].
pub struct NavigationMenuProps<N = ()> {
    id: String,
    entries: Vec<NavigationEntry>,
    hover: bool,
    outside: Option<Rc<dyn Pointer<Target = N>>>,
}

impl<N: Clone + 'static> NavigationMenuProps<N> {
    /// Props for a navigation bar with `id` and its `entries`, in order.
    pub fn new(id: &str, entries: Vec<NavigationEntry>) -> Self {
        Self {
            id: id.to_owned(),
            entries,
            hover: false,
            outside: None,
        }
    }

    /// Opens a panel when the pointer enters its trigger, and closes it when the pointer leaves
    /// the entry. A click still opens and closes it too.
    #[must_use]
    pub fn hover_open(mut self) -> Self {
        self.hover = true;
        self
    }

    /// Closes the open panel when a press lands outside the bar, or when focus moves outside it,
    /// through the `pointer` port. Focus is not moved.
    #[must_use]
    pub fn close_on_outside_press(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.outside = Some(pointer);
        self
    }
}

/// The focus call of each top-level entry, by entry index. A panel's entry focuses its trigger.
type TopFocus = Rc<RefCell<Vec<Rc<dyn Fn()>>>>;

/// Builds a navigation menu.
pub fn navigation_menu<R: Renderer>(r: &Shared<R>, props: NavigationMenuProps<R::Node>) -> R::Node {
    let NavigationMenuProps {
        id,
        entries,
        hover,
        outside,
    } = props;
    let open: Signal<Option<usize>> = Signal::new(None);
    let top: TopFocus = Rc::new(RefCell::new(Vec::new()));

    let nav = el(
        r,
        "nav",
        &[("id", &id), ("class", "penoos-navigation-menu")],
    );
    let list = el(r, "ul", &[("class", "penoos-navigation-menu__list")]);
    for (index, entry) in entries.into_iter().enumerate() {
        let item = el(r, "li", &[]);
        match entry {
            NavigationEntry::Link(link) => {
                let anchor = link_node(r, &link, None);
                top_level_keys(r, &anchor, index, &top);
                register_focus(r, &top, &anchor);
                append_child(r, &item, &anchor);
            }
            NavigationEntry::Panel { label, links } => {
                panel_entry(r, &item, &id, index, &label, links, open, &top, hover);
            }
        }
        append_child(r, &list, &item);
    }
    append_child(r, &nav, &list);

    let top_for_escape = Rc::clone(&top);
    add_key_listener(r, &nav, move |event| {
        if event.key == "Escape"
            && let Some(index) = open.get()
        {
            open.set(None);
            if let Some(focus) = top_for_escape.borrow().get(index).cloned() {
                focus();
            }
        }
    });
    if let Some(pointer) = outside {
        close_when_outside(
            &nav,
            pointer,
            move || open.get().is_some(),
            move || open.set(None),
        );
    }
    nav
}

/// Records how to focus `node` as the next top-level entry.
fn register_focus<R: Renderer>(r: &Shared<R>, top: &TopFocus, node: &R::Node) {
    let (r, node) = (Shared::clone(r), node.clone());
    top.borrow_mut()
        .push(Rc::new(move || penoos_ui_view::focus(&r, &node)));
}

/// Moves focus to the top-level entry next to `index` when ArrowLeft or ArrowRight is pressed.
fn top_level_keys<R: Renderer>(r: &Shared<R>, node: &R::Node, index: usize, top: &TopFocus) {
    let top = Rc::clone(top);
    add_key_listener(r, node, move |event| {
        let delta: isize = match event.key.as_str() {
            "ArrowRight" => 1,
            "ArrowLeft" => -1,
            _ => return,
        };
        event.prevent_default();
        let target = index.checked_add_signed(delta);
        let focus = target.and_then(|target| top.borrow().get(target).cloned());
        if let Some(focus) = focus {
            focus();
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn panel_entry<R: Renderer>(
    r: &Shared<R>,
    item: &R::Node,
    id: &str,
    index: usize,
    label: &str,
    links: Vec<NavLink>,
    open: Signal<Option<usize>>,
    top: &TopFocus,
    hover: bool,
) {
    let (trigger_id, panel_id) = (
        format!("{id}-trigger-{index}"),
        format!("{id}-panel-{index}"),
    );
    let trigger = el(
        r,
        "button",
        &[
            ("type", "button"),
            ("id", &trigger_id),
            ("class", "penoos-navigation-menu__trigger"),
            ("aria-controls", &panel_id),
        ],
    );
    text_in(r, &trigger, label);
    if hover {
        add_listener(
            r,
            &trigger,
            "pointerenter",
            Box::new(move || open.set(Some(index))),
        );
        add_listener(
            r,
            item,
            "pointerleave",
            Box::new(move || {
                if open.get() == Some(index) {
                    open.set(None);
                }
            }),
        );
    }
    bind_attr(r, &trigger, "aria-expanded", move || {
        Some(
            if open.get() == Some(index) {
                "true"
            } else {
                "false"
            }
            .to_owned(),
        )
    });
    add_listener(
        r,
        &trigger,
        "click",
        Box::new(move || {
            let next = if open.get() == Some(index) {
                None
            } else {
                Some(index)
            };
            open.set(next);
        }),
    );
    top_level_keys(r, &trigger, index, top);
    register_focus(r, top, &trigger);

    let panel = el(
        r,
        "div",
        &[
            ("id", &panel_id),
            ("class", "penoos-navigation-menu__panel"),
        ],
    );
    bind_attr(r, &panel, "hidden", move || {
        html_bool(open.get() != Some(index))
    });
    let panel_list = el(r, "ul", &[("class", "penoos-navigation-menu__links")]);
    let mut first_link = None;
    for link in &links {
        let row = el(r, "li", &[]);
        let anchor = link_node(r, link, Some(open));
        if first_link.is_none() {
            first_link = Some(anchor.clone());
        }
        append_child(r, &row, &anchor);
        append_child(r, &panel_list, &row);
    }
    append_child(r, &panel, &panel_list);

    if let Some(first) = first_link {
        let (focus_r, focus_first) = (Shared::clone(r), first);
        add_key_listener(r, &trigger, move |event| {
            if event.key == "ArrowDown" {
                event.prevent_default();
                open.set(Some(index));
                penoos_ui_view::focus(&focus_r, &focus_first);
            }
        });
    }

    append_child(r, item, &trigger);
    append_child(r, item, &panel);
}

/// Builds a link. A link inside a panel closes the panel when it is clicked.
fn link_node<R: Renderer>(
    r: &Shared<R>,
    link: &NavLink,
    close: Option<Signal<Option<usize>>>,
) -> R::Node {
    let anchor = el(r, "a", &[("href", &link.href), ("class", "penoos-link")]);
    text_in(r, &anchor, &link.label);
    if let Some(open) = close {
        add_listener(r, &anchor, "click", Box::new(move || open.set(None)));
    }
    anchor
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{KeyEvent, Mounted, mount};

    fn fire(m: &Mounted<RecordingRenderer>, node: RecordedNode, event: &str) {
        RecordingRenderer::fire(&m.renderer, node, event);
    }

    fn attr(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> Option<String> {
        m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    /// Presses `name` on `node` and returns whether a handler prevented its default action.
    fn press(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> bool {
        let event = KeyEvent::new(name);
        RecordingRenderer::fire_key_event(&m.renderer, node, &event);
        event.is_default_prevented()
    }

    /// The list item at `index`, as its child nodes: `[link]` or `[trigger, panel]`.
    fn entry(m: &Mounted<RecordingRenderer>, index: usize) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        let list = r.children(m.root)[0];
        r.children(r.children(list)[index]).to_vec()
    }

    /// The trigger and panel of the panel entry at `index`.
    fn trigger_and_panel(
        m: &Mounted<RecordingRenderer>,
        index: usize,
    ) -> (RecordedNode, RecordedNode) {
        let children = entry(m, index);
        (children[0], children[1])
    }

    fn bar() -> Mounted<RecordingRenderer> {
        mount(
            |r| {
                let entries = vec![
                    NavigationEntry::link("Home", "/"),
                    NavigationEntry::panel(
                        "Products",
                        vec![
                            NavLink::new("Tools", "/tools"),
                            NavLink::new("Parts", "/parts"),
                        ],
                    ),
                    NavigationEntry::panel("Docs", vec![NavLink::new("Guide", "/guide")]),
                ];
                navigation_menu(r, NavigationMenuProps::new("main", entries))
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn bar_is_a_nav_landmark_with_links_and_panel_triggers() {
        let m = bar();
        assert_eq!(m.renderer.borrow().tag(m.root), Some("nav"));
        let (trigger, panel) = trigger_and_panel(&m, 1);
        assert_eq!(attr(&m, trigger, "aria-expanded").as_deref(), Some("false"));
        assert_eq!(
            attr(&m, trigger, "aria-controls").as_deref(),
            Some("main-panel-1")
        );
        assert!(attr(&m, panel, "hidden").is_some());
        let home = entry(&m, 0)[0];
        assert_eq!(m.renderer.borrow().attr(home, "href"), Some("/"));
    }

    #[test]
    fn clicking_a_panel_trigger_toggles_it_and_closes_the_other() {
        let m = bar();
        let (first, first_panel) = trigger_and_panel(&m, 1);
        let (second, second_panel) = trigger_and_panel(&m, 2);
        fire(&m, first, "click");
        assert_eq!(attr(&m, first, "aria-expanded").as_deref(), Some("true"));
        assert!(attr(&m, first_panel, "hidden").is_none());
        fire(&m, second, "click");
        assert!(attr(&m, first_panel, "hidden").is_some());
        assert!(attr(&m, second_panel, "hidden").is_none());
        fire(&m, second, "click");
        assert!(attr(&m, second_panel, "hidden").is_some());
    }

    #[test]
    fn arrow_down_opens_the_panel_and_focuses_its_first_link() {
        let m = bar();
        let (trigger, panel) = trigger_and_panel(&m, 1);
        let first_row = m
            .renderer
            .borrow()
            .children(m.renderer.borrow().children(panel)[0])[0];
        let first_link = m.renderer.borrow().children(first_row)[0];
        assert!(press(&m, trigger, "ArrowDown"));
        assert!(attr(&m, panel, "hidden").is_none());
        assert_eq!(m.renderer.borrow().focused(), Some(first_link));
    }

    #[test]
    fn arrow_keys_move_focus_between_top_level_entries_without_wrapping() {
        let m = bar();
        let home = entry(&m, 0)[0];
        let (products, _) = trigger_and_panel(&m, 1);
        let (docs, _) = trigger_and_panel(&m, 2);
        assert!(press(&m, home, "ArrowRight"));
        assert_eq!(m.renderer.borrow().focused(), Some(products));
        press(&m, products, "ArrowRight");
        assert_eq!(m.renderer.borrow().focused(), Some(docs));
        press(&m, docs, "ArrowRight");
        assert_eq!(m.renderer.borrow().focused(), Some(docs));
        press(&m, docs, "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), Some(products));
        press(&m, products, "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), Some(home));
        press(&m, home, "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), Some(home));
    }

    #[test]
    fn escape_closes_the_open_panel_and_returns_focus_to_its_trigger() {
        let m = bar();
        let (trigger, panel) = trigger_and_panel(&m, 1);
        fire(&m, trigger, "click");
        assert!(!press(&m, m.root, "Escape"));
        assert!(attr(&m, panel, "hidden").is_some());
        assert_eq!(m.renderer.borrow().focused(), Some(trigger));
    }

    #[test]
    fn clicking_a_link_in_a_panel_closes_it() {
        let m = bar();
        let (trigger, panel) = trigger_and_panel(&m, 1);
        fire(&m, trigger, "click");
        let list = m.renderer.borrow().children(panel)[0];
        let row = m.renderer.borrow().children(list)[0];
        let link = m.renderer.borrow().children(row)[0];
        fire(&m, link, "click");
        assert!(attr(&m, panel, "hidden").is_some());
    }

    fn item_of(m: &Mounted<RecordingRenderer>, index: usize) -> RecordedNode {
        let r = m.renderer.borrow();
        r.children(r.children(m.root)[0])[index]
    }

    fn trigger_of(m: &Mounted<RecordingRenderer>, index: usize) -> RecordedNode {
        let r = m.renderer.borrow();
        r.children(item_of(m, index))[0]
    }

    fn expanded(m: &Mounted<RecordingRenderer>, index: usize) -> Option<String> {
        m.renderer
            .borrow()
            .attr(trigger_of(m, index), "aria-expanded")
            .map(str::to_owned)
    }

    fn panel_entries() -> Vec<NavigationEntry> {
        vec![NavigationEntry::panel(
            "Products",
            vec![NavLink::new("Tools", "/tools")],
        )]
    }

    #[test]
    fn hovering_a_panel_opens_it_and_leaving_the_entry_closes_it() {
        let m = mount(
            |r| {
                navigation_menu(
                    r,
                    NavigationMenuProps::new("nav", panel_entries()).hover_open(),
                )
            },
            RecordingRenderer::new(),
        );
        fire(&m, trigger_of(&m, 0), "pointerenter");
        assert_eq!(expanded(&m, 0).as_deref(), Some("true"));
        fire(&m, item_of(&m, 0), "pointerleave");
        assert_eq!(expanded(&m, 0).as_deref(), Some("false"));
    }

    #[test]
    fn hovering_does_nothing_unless_hover_open_is_set() {
        let m = mount(
            |r| navigation_menu(r, NavigationMenuProps::new("nav", panel_entries())),
            RecordingRenderer::new(),
        );
        fire(&m, trigger_of(&m, 0), "pointerenter");
        assert_eq!(expanded(&m, 0).as_deref(), Some("false"));
    }

    #[test]
    fn a_press_outside_the_bar_closes_the_open_panel() {
        use penoos_ui_platform::fake::FakePointer;

        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let m = mount(
            |r| {
                navigation_menu(
                    r,
                    NavigationMenuProps::new("nav", panel_entries())
                        .close_on_outside_press(pointer.clone()),
                )
            },
            RecordingRenderer::new(),
        );
        fire(&m, trigger_of(&m, 0), "click");
        assert_eq!(expanded(&m, 0).as_deref(), Some("true"));
        let outside = m.renderer.borrow_mut().create_element("div");
        pointer.press(0.0, 0.0, outside);
        assert_eq!(expanded(&m, 0).as_deref(), Some("false"));
    }
}
