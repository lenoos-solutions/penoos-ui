//! Context menu: a region that opens a menu of actions on right-click or the context-menu key.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Prefixes the id of the menu. |
//! | `label` | required | The accessible name of the menu. |
//! | `entries` | required | [`MenuEntry`] values: items, checkbox items, and separators. |
//! | `open` | closed | A `Model<bool>`. Bind it to read or control the open state. |
//! | `trigger` | empty | The content of the region that the menu belongs to (a [`Slot`]). |
//! | `pointer` | none | Through the pointer port: the menu opens at the press that preceded the right-click, and a press outside the menu closes it. |
//!
//! Opening: a right-click (`contextmenu`) opens the menu and suppresses the browser's own menu.
//! With `pointer`, the menu's top-left corner is the press position, in viewport pixels. The
//! ContextMenu key and Shift+F10 open it from the keyboard, where the menu sits at the CSS place.
//! Once open, the keys match
//! [`dropdown_menu`](crate::dropdown_menu): ArrowDown and ArrowUp move through the enabled items,
//! Home and End jump to the ends, a letter jumps to a matching item, Enter and Space activate the
//! active item, and Escape and Tab close the menu.
//!
//! Focus: a keyboard open focuses the first item. A pointer open does not, because the APG moves
//! focus only for keyboard opens. That is intentional, so a mouse user keeps the pointer's place.
//!
//! Accessibility: `role="menu"` with `menuitem`, `menuitemcheckbox`, and `separator` rows. The
//! menu is named by `label`. The active item holds DOM focus.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_platform::{Pointer, PointerPress};
use penoos_ui_reactive::{Signal, on_cleanup};
use penoos_ui_view::{
    KeyEvent, ListenerOptions, Model, Renderer, Shared, Slot, add_key_listener, add_listener_with,
    append_child, set_style,
};

use crate::dialog::{SharedClose, close_on_outside_press};
use crate::dropdown_menu::{MenuEntry, MenuState, Open, menu_panel};
use crate::util::el;

/// The props of [`context_menu`]. `N` is the backend's node handle, which the pointer port needs.
pub struct ContextMenuProps<N = ()> {
    id: String,
    label: String,
    entries: Vec<MenuEntry>,
    open: Option<Model<bool>>,
    pointer: Option<Rc<dyn Pointer<Target = N>>>,
}

impl<N: Clone + 'static> ContextMenuProps<N> {
    /// Props for a menu with `id`, an accessible `label`, and its `entries`.
    pub fn new(id: &str, label: &str, entries: Vec<MenuEntry>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            entries,
            open: None,
            pointer: None,
        }
    }

    /// Binds the open state to the parent's model.
    #[must_use]
    pub fn open(mut self, open: Model<bool>) -> Self {
        self.open = Some(open);
        self
    }

    /// Uses the `pointer` port for two things. A press on the trigger records its position, and a
    /// right-click opens the menu there. A press outside the menu closes it.
    #[must_use]
    pub fn pointer(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.pointer = Some(pointer);
        self
    }
}

/// Builds a context menu around `trigger`.
pub fn context_menu<R: Renderer>(
    r: &Shared<R>,
    props: ContextMenuProps<R::Node>,
    trigger: &Slot<R>,
) -> R::Node {
    let ContextMenuProps {
        id,
        label,
        entries,
        open,
        pointer,
    } = props;
    let open = open.unwrap_or_else(|| Model::new(Signal::new(false)));
    let state = MenuState::new(Open::from_model(open), entries);
    let menu_id = format!("{id}-menu");

    let wrapper = el(r, "div", &[("class", "penoos-context-menu")]);
    let region = el(
        r,
        "div",
        &[("class", "penoos-context-menu__region"), ("tabindex", "-1")],
    );
    let (focus_r, focus_region) = (Shared::clone(r), region.clone());
    state.set_trigger_focus(move || penoos_ui_view::focus(&focus_r, &focus_region));
    if let Some(content) = trigger.render(r) {
        append_child(r, &region, &content);
    }
    append_child(r, &wrapper, &region);

    let panel = menu_panel(r, &state, &menu_id, None);
    penoos_ui_view::set_attribute(r, &panel, "aria-label", &label);
    append_child(r, &wrapper, &panel);

    // The press position that the next right-click opens the menu at. `None` when there is none.
    let press_at: Rc<Cell<Option<(f64, f64)>>> = Rc::default();
    if let Some(pointer) = pointer {
        let (record, press_region, checker) =
            (Rc::clone(&press_at), region.clone(), Rc::clone(&pointer));
        let press = pointer.listen(Box::new(move |press: &PointerPress<R::Node>| {
            if checker.contains(&press_region, &press.target) {
                record.set(Some((press.x, press.y)));
            }
        }));
        let close_state = state.clone();
        let close: SharedClose = Rc::new(RefCell::new(Box::new(move || close_state.close())));
        close_on_outside_press(&wrapper, open.prop(), Rc::clone(&pointer), close);
        let _ = on_cleanup(move || pointer.unlisten(press));
    }

    let open_state = state.clone();
    let (place_r, place_panel, placement) = (Shared::clone(r), panel.clone(), press_at);
    add_listener_with(
        r,
        &wrapper,
        "contextmenu",
        Box::new(move || {
            place_menu(&place_r, &place_panel, placement.take());
            open_state.show();
        }),
        ListenerOptions {
            prevent_default: true,
            ..ListenerOptions::default()
        },
    );
    let (key_r, key_panel) = (Shared::clone(r), panel);
    add_key_listener(r, &wrapper, move |event| {
        if state.is_open() {
            state.key(event);
        } else if is_context_menu_key(event) {
            place_menu(&key_r, &key_panel, None);
            state.open_at_edge(true);
            event.prevent_default();
        }
    });
    wrapper
}

/// Places the menu at the viewport position `at`, or clears the placement so the CSS places it.
fn place_menu<R: Renderer>(r: &Shared<R>, panel: &R::Node, at: Option<(f64, f64)>) {
    match at {
        Some((x, y)) => {
            set_style(r, panel, "position", "fixed");
            set_style(r, panel, "left", &format!("{x}px"));
            set_style(r, panel, "top", &format!("{y}px"));
        }
        None => {
            for property in ["position", "left", "top"] {
                set_style(r, panel, property, "");
            }
        }
    }
}

fn is_context_menu_key(event: &KeyEvent) -> bool {
    event.key == "ContextMenu" || (event.key == "F10" && event.shift)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dropdown_menu::MenuItem;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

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
                let trigger = Slot::new(|r| penoos_ui_view::create_text(r, "Canvas"));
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
        let mut shift_f10 = penoos_ui_view::KeyEvent::new("F10");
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
        let event = penoos_ui_view::KeyEvent::new("ContextMenu");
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

    /// A context menu wired to a fake pointer, with its open state exposed.
    fn pointer_menu(
        open: Signal<bool>,
    ) -> (
        Mounted<RecordingRenderer>,
        Rc<penoos_ui_platform::fake::FakePointer<RecordedNode>>,
    ) {
        use penoos_ui_platform::fake::FakePointer;
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let shared = Rc::clone(&pointer);
        let m = mount(
            move |r| {
                let trigger = Slot::new(|r| penoos_ui_view::create_text(r, "Canvas"));
                let entries = vec![MenuEntry::Item(MenuItem::new("Copy"))];
                let props = ContextMenuProps::new("canvas", "Canvas actions", entries)
                    .open(Model::new(open))
                    .pointer(shared.clone());
                context_menu(r, props, &trigger)
            },
            RecordingRenderer::new(),
        );
        (m, pointer)
    }

    #[test]
    fn right_click_places_the_menu_at_the_press_on_the_trigger() {
        let (m, pointer) = pointer_menu(Signal::new(false));
        let region = region(&m);
        pointer.press(120.0, 80.0, region);
        RecordingRenderer::fire(&m.renderer, m.root, "contextmenu");
        let r = m.renderer.borrow();
        let panel = r.children(m.root)[1];
        assert_eq!(r.style(panel, "position"), Some("fixed"));
        assert_eq!(r.style(panel, "left"), Some("120px"));
        assert_eq!(r.style(panel, "top"), Some("80px"));
    }

    #[test]
    fn a_keyboard_open_uses_the_css_placement_not_an_old_press() {
        let (m, pointer) = pointer_menu(Signal::new(false));
        pointer.press(120.0, 80.0, region(&m));
        RecordingRenderer::fire(&m.renderer, m.root, "contextmenu");
        RecordingRenderer::fire_key(&m.renderer, m.root, "Escape");
        RecordingRenderer::fire_key(&m.renderer, m.root, "ContextMenu");
        let r = m.renderer.borrow();
        let panel = r.children(m.root)[1];
        assert_eq!(r.style(panel, "left"), None);
        assert_eq!(r.style(panel, "position"), None);
    }

    #[test]
    fn a_press_outside_the_menu_closes_it_and_a_press_inside_does_not() {
        let open = Signal::new(false);
        let (m, pointer) = pointer_menu(open);
        let region = region(&m);
        pointer.attach(region, m.root);
        RecordingRenderer::fire(&m.renderer, m.root, "contextmenu");
        assert!(open.get());

        pointer.press(0.0, 0.0, region);
        assert!(open.get(), "a press on the trigger keeps the menu open");
        let outside = m.renderer.borrow_mut().create_element("div");
        pointer.press(0.0, 0.0, outside);
        assert!(!open.get());
    }
}
