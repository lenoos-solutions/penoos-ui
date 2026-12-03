//! Menu bar: a horizontal row of menus, each with its own list of actions.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Prefixes the ids of the menus. |
//! | `menus` | required | [`MenubarMenu`] values, one per top-level item, in order. |
//!
//! Keyboard: ArrowRight and ArrowLeft move focus between the top-level items and wrap. While a
//! menu is open they also open the neighboring menu and focus its first item. ArrowDown and
//! ArrowUp open the current menu and focus its first or last item. Inside an open menu the keys
//! match [`dropdown_menu`](crate::dropdown_menu): ArrowDown and ArrowUp move focus through the
//! enabled items, Home and End jump to the ends, a letter jumps to a matching item, Enter and
//! Space activate the active item, and Escape closes the menu and returns focus to its item.
//! Tab closes the menu and leaves focus where the browser puts it.
//!
//! Pointer: a click on a top-level item toggles its menu and closes any other open menu.
//!
//! Accessibility: the bar is `role="menubar"`. Each top-level item is a `menuitem` with
//! `aria-haspopup`, `aria-expanded`, and `aria-controls` naming its menu. Only the current item
//! is in the tab order (roving `tabindex`).

use std::rc::Rc;

use penoos_ui_platform::Pointer;
use penoos_ui_reactive::Signal;
use penoos_ui_view::{KeyEvent, Renderer, Shared, add_key_listener, add_listener, append_child};

use crate::button::{ButtonSize, ButtonVariant};
use crate::dialog::close_when_outside;
use crate::dropdown_menu::{MenuEntry, MenuState, Open, menu_panel};
use crate::util::{bind_attr, classes, el, text_in};

/// One top-level item of a menu bar, with the menu it opens.
pub struct MenubarMenu {
    label: String,
    entries: Vec<MenuEntry>,
}

impl MenubarMenu {
    /// A top-level item with `label` that opens a menu of `entries`.
    pub fn new(label: &str, entries: Vec<MenuEntry>) -> Self {
        Self {
            label: label.to_owned(),
            entries,
        }
    }
}

/// The props of [`menubar`]. `N` is the backend's node type; it is inferred from [`menubar`].
pub struct MenubarProps<N = ()> {
    id: String,
    menus: Vec<MenubarMenu>,
    outside: Option<Rc<dyn Pointer<Target = N>>>,
}

impl<N: Clone + 'static> MenubarProps<N> {
    /// Props for a menu bar with `id` and its `menus`, in order.
    pub fn new(id: &str, menus: Vec<MenubarMenu>) -> Self {
        Self {
            id: id.to_owned(),
            menus,
            outside: None,
        }
    }

    /// Closes the open menu when a press lands outside the bar, or when focus moves outside it,
    /// through the `pointer` port. Focus is not moved.
    #[must_use]
    pub fn close_on_outside_press(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.outside = Some(pointer);
        self
    }
}

/// Moves `index` by `delta` steps through `len` items, wrapping at both ends.
fn step(index: usize, delta: isize, len: usize) -> usize {
    (index as isize + delta).rem_euclid(len as isize) as usize
}

/// Builds a menu bar.
pub fn menubar<R: Renderer>(r: &Shared<R>, props: MenubarProps<R::Node>) -> R::Node {
    let MenubarProps { id, menus, outside } = props;
    // The index of the open menu, and the top-level item that holds the roving tab stop.
    let open_index: Signal<Option<usize>> = Signal::new(None);
    let current: Signal<usize> = Signal::new(0);

    let (labels, states): (Vec<String>, Vec<MenuState>) = menus
        .into_iter()
        .enumerate()
        .map(|(index, menu)| {
            let open = Open::new(
                move || open_index.get() == Some(index),
                move |is_open| {
                    if is_open {
                        open_index.set(Some(index));
                        current.set(index);
                    } else if open_index.get() == Some(index) {
                        open_index.set(None);
                    }
                },
            );
            (menu.label, MenuState::new(open, menu.entries))
        })
        .unzip();
    let states = Rc::new(states);

    let bar = el(
        r,
        "div",
        &[
            ("id", &id),
            ("role", "menubar"),
            ("class", "penoos-menubar"),
        ],
    );
    for (index, label) in labels.iter().enumerate() {
        let (trigger_id, menu_id) = (
            format!("{id}-trigger-{index}"),
            format!("{id}-menu-{index}"),
        );
        let state = states[index].clone();

        let group = el(r, "div", &[("class", "penoos-menubar__menu")]);
        let trigger = el(
            r,
            "button",
            &[
                ("type", "button"),
                ("id", &trigger_id),
                ("role", "menuitem"),
                (
                    "class",
                    &classes([
                        "penoos-button",
                        ButtonVariant::Ghost.class(),
                        ButtonSize::Md.class(),
                    ]),
                ),
                ("aria-haspopup", "menu"),
                ("aria-controls", &menu_id),
            ],
        );
        text_in(r, &trigger, label);
        bind_attr(r, &trigger, "tabindex", move || {
            Some(if current.get() == index { "0" } else { "-1" }.to_owned())
        });
        let expanded = state.clone();
        bind_attr(r, &trigger, "aria-expanded", move || {
            Some(if expanded.is_open() { "true" } else { "false" }.to_owned())
        });
        let toggle = state.clone();
        add_listener(r, &trigger, "click", Box::new(move || toggle.toggle()));
        // While one menu is open, moving the pointer onto another trigger opens that one instead.
        add_listener(
            r,
            &trigger,
            "pointerenter",
            Box::new(move || {
                if open_index.get().is_some_and(|open| open != index) {
                    open_index.set(Some(index));
                    current.set(index);
                }
            }),
        );
        let (focus_r, focus_trigger) = (Shared::clone(r), trigger.clone());
        state.set_trigger_focus(move || penoos_ui_view::focus(&focus_r, &focus_trigger));

        let panel = menu_panel(r, &state, &menu_id, Some(&trigger_id));
        append_child(r, &group, &trigger);
        append_child(r, &group, &panel);

        // Keys come from the trigger and from the items of the open panel, so the listener sits on
        // the group that holds both.
        let menus = Rc::clone(&states);
        add_key_listener(r, &group, move |event| {
            navigate(event, index, &menus, open_index, current)
        });
        append_child(r, &bar, &group);
    }
    if let Some(pointer) = outside {
        close_when_outside(
            &bar,
            pointer,
            move || open_index.get().is_some(),
            move || open_index.set(None),
        );
    }
    bar
}

/// Handles a key press in the menu at `index`, which holds the focused trigger or item.
fn navigate(
    event: &KeyEvent,
    index: usize,
    states: &[MenuState],
    open_index: Signal<Option<usize>>,
    current: Signal<usize>,
) {
    let delta = match event.key.as_str() {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => {
            states[index].key(event);
            return;
        }
    };
    event.prevent_default();
    let next = step(index, delta, states.len());
    current.set(next);
    if open_index.get() == Some(index) {
        states[next].open_at_edge(true);
    } else {
        states[next].focus_trigger();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dropdown_menu::MenuItem;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    fn attr(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> Option<String> {
        m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    /// Presses `name` on `node` and returns whether a handler prevented its default action.
    fn press(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> bool {
        let event = KeyEvent::new(name);
        RecordingRenderer::fire_key_event(&m.renderer, node, &event);
        event.is_default_prevented()
    }

    /// The group, top-level trigger, and menu panel of the item at `index`.
    fn item(
        m: &Mounted<RecordingRenderer>,
        index: usize,
    ) -> (RecordedNode, RecordedNode, RecordedNode) {
        let r = m.renderer.borrow();
        let group = r.children(m.root)[index];
        (group, r.children(group)[0], r.children(group)[1])
    }

    fn bar(picked: Signal<usize>) -> Mounted<RecordingRenderer> {
        mount(
            |r| {
                let file = vec![
                    MenuEntry::Item(MenuItem::new("New").on_select(move || picked.set(1))),
                    MenuEntry::Item(MenuItem::new("Open").on_select(move || picked.set(2))),
                ];
                let edit = vec![MenuEntry::Item(
                    MenuItem::new("Undo").on_select(move || picked.set(3)),
                )];
                let view = vec![MenuEntry::Separator];
                let menus = vec![
                    MenubarMenu::new("File", file),
                    MenubarMenu::new("Edit", edit),
                    MenubarMenu::new("View", view),
                ];
                menubar(r, MenubarProps::new("main", menus))
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn bar_and_items_have_menu_roles_and_roving_tab_stop() {
        let m = bar(Signal::new(0));
        assert_eq!(attr(&m, m.root, "role").as_deref(), Some("menubar"));
        let (_, first, _) = item(&m, 0);
        let (_, second, _) = item(&m, 1);
        assert_eq!(attr(&m, first, "role").as_deref(), Some("menuitem"));
        assert_eq!(attr(&m, first, "aria-haspopup").as_deref(), Some("menu"));
        assert_eq!(attr(&m, first, "tabindex").as_deref(), Some("0"));
        assert_eq!(attr(&m, second, "tabindex").as_deref(), Some("-1"));
    }

    #[test]
    fn clicking_one_item_opens_it_and_closes_the_other() {
        let m = bar(Signal::new(0));
        let (_, file, file_panel) = item(&m, 0);
        let (_, edit, edit_panel) = item(&m, 1);
        RecordingRenderer::fire(&m.renderer, file, "click");
        assert_eq!(attr(&m, file, "aria-expanded").as_deref(), Some("true"));
        assert!(attr(&m, file_panel, "hidden").is_none());
        RecordingRenderer::fire(&m.renderer, edit, "click");
        assert_eq!(attr(&m, file, "aria-expanded").as_deref(), Some("false"));
        assert!(attr(&m, file_panel, "hidden").is_some());
        assert!(attr(&m, edit_panel, "hidden").is_none());
    }

    #[test]
    fn arrow_right_moves_focus_and_roving_stop_and_wraps() {
        let m = bar(Signal::new(0));
        let (file_group, file, _) = item(&m, 0);
        let (edit_group, edit, _) = item(&m, 1);
        let (view_group, view, _) = item(&m, 2);
        assert!(press(&m, file_group, "ArrowRight"));
        assert_eq!(m.renderer.borrow().focused(), Some(edit));
        assert_eq!(attr(&m, edit, "tabindex").as_deref(), Some("0"));
        assert_eq!(attr(&m, file, "tabindex").as_deref(), Some("-1"));
        press(&m, edit_group, "ArrowRight");
        press(&m, view_group, "ArrowRight");
        assert_eq!(m.renderer.borrow().focused(), Some(file));
        press(&m, file_group, "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), Some(view));
        assert_eq!(attr(&m, view, "tabindex").as_deref(), Some("0"));
    }

    #[test]
    fn arrow_right_while_open_opens_and_focuses_the_next_menu() {
        let m = bar(Signal::new(0));
        let (file_group, file, file_panel) = item(&m, 0);
        let (_, edit, edit_panel) = item(&m, 1);
        let edit_items = m.renderer.borrow().children(edit_panel).to_vec();
        RecordingRenderer::fire(&m.renderer, file, "click");
        assert!(press(&m, file_group, "ArrowRight"));
        assert!(attr(&m, file_panel, "hidden").is_some());
        assert!(attr(&m, edit_panel, "hidden").is_none());
        assert_eq!(attr(&m, edit, "aria-expanded").as_deref(), Some("true"));
        assert_eq!(m.renderer.borrow().focused(), Some(edit_items[0]));
    }

    #[test]
    fn arrow_down_opens_menu_focuses_first_item_and_enter_runs_its_item() {
        let picked = Signal::new(0);
        let m = bar(picked);
        let (file_group, _, file_panel) = item(&m, 0);
        let items = m.renderer.borrow().children(file_panel).to_vec();
        assert!(press(&m, file_group, "ArrowDown"));
        assert!(attr(&m, file_panel, "hidden").is_none());
        assert_eq!(m.renderer.borrow().focused(), Some(items[0]));
        press(&m, file_group, "ArrowDown");
        assert_eq!(m.renderer.borrow().focused(), Some(items[1]));
        assert!(press(&m, file_group, "Enter"));
        assert_eq!(picked.get(), 2);
        assert!(attr(&m, file_panel, "hidden").is_some());
    }

    #[test]
    fn escape_closes_the_open_menu_and_returns_focus_to_its_trigger() {
        let m = bar(Signal::new(0));
        let (file_group, file, file_panel) = item(&m, 0);
        RecordingRenderer::fire(&m.renderer, file, "click");
        assert!(!press(&m, file_group, "Escape"));
        assert!(attr(&m, file_panel, "hidden").is_some());
        assert_eq!(m.renderer.borrow().focused(), Some(file));
    }

    #[test]
    fn tab_is_left_to_the_browser() {
        let m = bar(Signal::new(0));
        let (file_group, file, _) = item(&m, 0);
        RecordingRenderer::fire(&m.renderer, file, "click");
        assert!(!press(&m, file_group, "Tab"));
    }

    fn trigger_of(m: &Mounted<RecordingRenderer>, index: usize) -> RecordedNode {
        let r = m.renderer.borrow();
        r.children(r.children(m.root)[index])[0]
    }

    fn expanded(m: &Mounted<RecordingRenderer>, index: usize) -> Option<String> {
        m.renderer
            .borrow()
            .attr(trigger_of(m, index), "aria-expanded")
            .map(str::to_owned)
    }

    #[test]
    fn hovering_another_trigger_switches_the_open_menu_and_an_outside_press_closes_it() {
        use penoos_ui_platform::fake::FakePointer;

        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let props = MenubarProps::new(
            "bar",
            vec![
                MenubarMenu::new("File", Vec::new()),
                MenubarMenu::new("Edit", Vec::new()),
            ],
        )
        .close_on_outside_press(pointer.clone());
        let m = mount(|r| menubar(r, props), RecordingRenderer::new());

        RecordingRenderer::fire(&m.renderer, trigger_of(&m, 0), "click");
        assert_eq!(expanded(&m, 0).as_deref(), Some("true"));
        RecordingRenderer::fire(&m.renderer, trigger_of(&m, 1), "pointerenter");
        assert_eq!(expanded(&m, 0).as_deref(), Some("false"));
        assert_eq!(expanded(&m, 1).as_deref(), Some("true"));

        let outside = m.renderer.borrow_mut().create_element("div");
        pointer.press(0.0, 0.0, outside);
        assert_eq!(expanded(&m, 1).as_deref(), Some("false"));
    }

    #[test]
    fn focus_moving_outside_the_bar_closes_the_open_menu() {
        use penoos_ui_platform::fake::FakePointer;

        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let props = MenubarProps::new("bar", vec![MenubarMenu::new("File", Vec::new())])
            .close_on_outside_press(pointer.clone());
        let m = mount(|r| menubar(r, props), RecordingRenderer::new());
        RecordingRenderer::fire(&m.renderer, trigger_of(&m, 0), "click");
        let outside = m.renderer.borrow_mut().create_element("button");

        pointer.focus_moved_to(outside);
        assert_eq!(expanded(&m, 0).as_deref(), Some("false"));
    }
}
