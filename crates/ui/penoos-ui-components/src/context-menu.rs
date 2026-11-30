//! Context menu: a region that opens a menu of actions on right-click or the context-menu key.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Prefixes the id of the menu. |
//! | `label` | required | The accessible name of the menu. |
//! | `entries` | required | [`MenuEntry`] values: items, checkbox items, and separators. |
//! | `open` | closed | A `Model<bool>`. Bind it to read or control the open state. |
//! | `trigger` | empty | The content of the region that the menu belongs to (a [`Slot`]). |
//!
//! Opening: a right-click (`contextmenu`) opens the menu and suppresses the browser's own menu.
//! The ContextMenu key and Shift+F10 open it from the keyboard. Once open, the keys match
//! [`dropdown_menu`](crate::dropdown_menu): ArrowDown and ArrowUp move through the enabled items,
//! Home and End jump to the ends, a letter jumps to a matching item, Enter and Space activate the
//! active item, and Escape and Tab close the menu.
//!
//! Accessibility: `role="menu"` with `menuitem`, `menuitemcheckbox`, and `separator` rows. The
//! menu is named by `label`. The active item holds DOM focus.

use penoos_reactive::Signal;
use penoos_view::{
    add_key_listener, add_listener_with, append_child, KeyEvent, ListenerOptions, Model, Renderer,
    Shared, Slot,
};

use crate::dropdown_menu::{menu_panel, MenuEntry, MenuState, Open};
use crate::util::el;

/// The props of [`context_menu`].
pub struct ContextMenuProps {
    id: String,
    label: String,
    entries: Vec<MenuEntry>,
    open: Option<Model<bool>>,
}

impl ContextMenuProps {
    /// Props for a menu with `id`, an accessible `label`, and its `entries`.
    pub fn new(id: &str, label: &str, entries: Vec<MenuEntry>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            entries,
            open: None,
        }
    }

    /// Binds the open state to the parent's model.
    #[must_use]
    pub fn open(mut self, open: Model<bool>) -> Self {
        self.open = Some(open);
        self
    }
}

/// Builds a context menu around `trigger`.
pub fn context_menu<R: Renderer>(
    r: &Shared<R>,
    props: ContextMenuProps,
    trigger: &Slot<R>,
) -> R::Node {
    let ContextMenuProps {
        id,
        label,
        entries,
        open,
    } = props;
    let state = MenuState::new(
        Open::from_model(open.unwrap_or_else(|| Model::new(Signal::new(false)))),
        entries,
    );
    let menu_id = format!("{id}-menu");

    let wrapper = el(r, "div", &[("class", "penoos-context-menu")]);
    let region = el(
        r,
        "div",
        &[("class", "penoos-context-menu__region"), ("tabindex", "-1")],
    );
    let (focus_r, focus_region) = (Shared::clone(r), region.clone());
    state.set_trigger_focus(move || penoos_view::focus(&focus_r, &focus_region));
    if let Some(content) = trigger.render(r) {
        append_child(r, &region, &content);
    }
    append_child(r, &wrapper, &region);

    let panel = menu_panel(r, &state, &menu_id, None);
    penoos_view::set_attribute(r, &panel, "aria-label", &label);
    append_child(r, &wrapper, &panel);

    let pointer = state.clone();
    add_listener_with(
        r,
        &wrapper,
        "contextmenu",
        Box::new(move || pointer.show()),
        ListenerOptions {
            prevent_default: true,
            ..ListenerOptions::default()
        },
    );
    add_key_listener(r, &wrapper, move |event| {
        if state.is_open() {
            state.key(event);
        } else if is_context_menu_key(event) {
            state.open_at_edge(true);
            event.prevent_default();
        }
    });
    wrapper
}

fn is_context_menu_key(event: &KeyEvent) -> bool {
    event.key == "ContextMenu" || (event.key == "F10" && event.shift)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dropdown_menu::MenuItem;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    fn key(m: &Mounted<RecordingRenderer>, node: RecordedNode, key: &str) {
        RecordingRenderer::fire_key(&m.renderer, node, key);
    }

    fn attr(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> Option<String> {
        m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    fn panel(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[1]
    }

    fn region(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[0]
    }

    fn menu(picked: Signal<usize>) -> Mounted<RecordingRenderer> {
        mount(
            |r| {
                let trigger = Slot::new(|r| penoos_view::create_text(r, "Canvas"));
                let entries = vec![
                    MenuEntry::Item(MenuItem::new("Copy").on_select(move || picked.set(1))),
                    MenuEntry::Separator,
                    MenuEntry::Item(MenuItem::new("Paste").on_select(move || picked.set(2))),
                ];
                context_menu(
                    r,
                    ContextMenuProps::new("canvas", "Canvas actions", entries),
                    &trigger,
                )
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn right_click_opens_menu_and_suppresses_browser_menu() {
        let m = menu(Signal::new(0));
        assert!(attr(&m, panel(&m), "hidden").is_some());
        RecordingRenderer::fire(&m.renderer, m.root, "contextmenu");
        assert!(attr(&m, panel(&m), "hidden").is_none());
        let options = m.renderer.borrow().listener_options(m.root, "contextmenu");
        assert_eq!(options.map(|o| o.prevent_default), Some(true));
    }

    #[test]
    fn context_menu_key_and_shift_f10_open_but_arrows_do_not() {
        let m = menu(Signal::new(0));
        key(&m, m.root, "ArrowDown");
        assert!(attr(&m, panel(&m), "hidden").is_some());
        key(&m, m.root, "ContextMenu");
        assert!(attr(&m, panel(&m), "hidden").is_none());
        key(&m, m.root, "Escape");
        let mut shift_f10 = penoos_view::KeyEvent::new("F10");
        shift_f10.shift = true;
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &shift_f10);
        assert!(attr(&m, panel(&m), "hidden").is_none());
    }

    #[test]
    fn arrows_move_focus_over_items_and_enter_selects_then_closes() {
        let picked = Signal::new(0);
        let m = menu(picked);
        let items = m.renderer.borrow().children(panel(&m)).to_vec();
        RecordingRenderer::fire(&m.renderer, m.root, "contextmenu");
        assert_eq!(m.renderer.borrow().focused(), None);
        key(&m, m.root, "ArrowDown");
        assert_eq!(m.renderer.borrow().focused(), Some(items[0]));
        key(&m, m.root, "ArrowDown");
        assert_eq!(m.renderer.borrow().focused(), Some(items[2]));
        key(&m, m.root, "Enter");
        assert_eq!(picked.get(), 2);
        assert!(attr(&m, panel(&m), "hidden").is_some());
        assert_eq!(m.renderer.borrow().focused(), Some(region(&m)));
    }

    #[test]
    fn keyboard_open_focuses_first_item_and_prevents_default() {
        let m = menu(Signal::new(0));
        let items = m.renderer.borrow().children(panel(&m)).to_vec();
        let event = penoos_view::KeyEvent::new("ContextMenu");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &event);
        assert!(event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(items[0]));
    }

    #[test]
    fn escape_returns_focus_to_the_region() {
        let m = menu(Signal::new(0));
        RecordingRenderer::fire(&m.renderer, m.root, "contextmenu");
        key(&m, m.root, "ArrowDown");
        key(&m, m.root, "Escape");
        assert_eq!(m.renderer.borrow().focused(), Some(region(&m)));
    }

    #[test]
    fn menu_is_named_and_region_keeps_trigger_content() {
        let m = menu(Signal::new(0));
        assert_eq!(
            attr(&m, panel(&m), "aria-label").as_deref(),
            Some("Canvas actions")
        );
        let region = m.renderer.borrow().children(m.root)[0];
        let text = m
            .renderer
            .borrow()
            .text(m.renderer.borrow().children(region)[0])
            .map(str::to_owned);
        assert_eq!(text.as_deref(), Some("Canvas"));
    }
}
