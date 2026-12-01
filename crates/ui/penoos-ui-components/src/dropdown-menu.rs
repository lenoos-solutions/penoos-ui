//! Dropdown menu: a button that opens a list of actions, checkbox items, and separators.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Prefixes the ids of the trigger and the menu. |
//! | `label` | required | The text of the trigger, and its accessible name. |
//! | `entries` | required | [`MenuEntry`] values: items, checkbox items, and separators. |
//! | `open` | closed | A `Model<bool>`. Bind it to read or control the open state. |
//!
//! Keyboard: ArrowDown and ArrowUp open the menu on its first or last enabled item. While open,
//! ArrowDown and ArrowUp move through the enabled items and wrap, Home and End jump to the ends,
//! a letter moves to the next item that starts with it, Enter and Space activate the active item,
//! and Escape and Tab close the menu.
//!
//! Pointer: a click on the trigger toggles the menu. A click on an enabled item activates it.
//! Selecting any item closes the menu.
//!
//! Accessibility: the trigger carries `aria-haspopup`, `aria-expanded`, and `aria-controls`. The
//! menu is `role="menu"` with `menuitem` and `menuitemcheckbox` (with `aria-checked`) children,
//! and `separator` rows. The active item holds DOM focus, so arrow keys move focus between items.
//! Focus returns to the trigger when the menu closes. Disabled items keep
//! `aria-disabled` and the keyboard skips them.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_platform::Pointer;
use penoos_reactive::{on_cleanup, Signal};
use penoos_view::{
    add_key_listener, add_listener, set_class, KeyEvent, Model, Prop, Renderer, Shared,
};

use crate::button::{ButtonSize, ButtonVariant};
use crate::util::{aria_bool, bind, bind_attr, classes, el, html_bool, text_in};

/// One row of a menu: an action, a checkbox item, or a separator.
pub enum MenuEntry {
    /// An action or a checkbox item.
    Item(MenuItem),
    /// A line between groups of items.
    Separator,
}

/// An action in a menu. Use [`MenuItem::checkbox`] to make it a checkbox item.
pub struct MenuItem {
    label: String,
    disabled: Option<Prop<bool>>,
    checked: Option<Model<bool>>,
    on_select: Option<Box<dyn FnMut()>>,
}

impl MenuItem {
    /// An item with `label` as its visible text.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            disabled: None,
            checked: None,
            on_select: None,
        }
    }

    /// Binds `disabled` to the parent's signal. A disabled item ignores clicks and keys.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Makes the item a checkbox that toggles `checked` each time it is activated.
    #[must_use]
    pub fn checkbox(mut self, checked: Model<bool>) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Sets the handler that runs when the item is activated.
    #[must_use]
    pub fn on_select(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }

    fn is_disabled(&self) -> bool {
        self.disabled.is_some_and(|d| d.get())
    }
}

/// The props of [`dropdown_menu`]. `N` is the backend's node type; it is inferred from
/// [`dropdown_menu`].
pub struct DropdownMenuProps<N = ()> {
    id: String,
    label: String,
    entries: Vec<MenuEntry>,
    open: Option<Model<bool>>,
    outside: Option<Rc<dyn Pointer<Target = N>>>,
}

impl<N: Clone + 'static> DropdownMenuProps<N> {
    /// Props for a menu with `id`, a trigger `label`, and its `entries`.
    pub fn new(id: &str, label: &str, entries: Vec<MenuEntry>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            entries,
            open: None,
            outside: None,
        }
    }

    /// Binds the open state to the parent's model.
    #[must_use]
    pub fn open(mut self, open: Model<bool>) -> Self {
        self.open = Some(open);
        self
    }

    /// Closes the menu when a press lands outside it, through the `pointer` port. Focus returns
    /// to the trigger. Focus that moves outside the menu closes it without moving focus.
    #[must_use]
    pub fn close_on_outside_press(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.outside = Some(pointer);
        self
    }
}

/// Reads and writes whether one menu is open. A menu bar supplies its own, so that opening one
/// menu closes the others.
#[derive(Clone)]
pub(crate) struct Open {
    read: Rc<dyn Fn() -> bool>,
    write: Rc<dyn Fn(bool)>,
}

impl Open {
    pub(crate) fn new(read: impl Fn() -> bool + 'static, write: impl Fn(bool) + 'static) -> Self {
        Self {
            read: Rc::new(read),
            write: Rc::new(write),
        }
    }

    pub(crate) fn from_model(model: Model<bool>) -> Self {
        Self::new(move || model.get(), move |open| model.set(open))
    }

    fn is_open(&self) -> bool {
        (self.read)()
    }

    fn set(&self, open: bool) {
        (self.write)(open)
    }
}

/// The focus calls of one menu: one per item, and one for the trigger that owns the menu.
#[derive(Default)]
pub(crate) struct FocusTargets {
    items: Vec<Option<Rc<dyn Fn()>>>,
    trigger: Option<Rc<dyn Fn()>>,
}

/// The behavior of one menu, shared by the dropdown, context, and menu bar components.
#[derive(Clone)]
pub(crate) struct MenuState {
    open: Open,
    active: Signal<Option<usize>>,
    entries: Rc<RefCell<Vec<MenuEntry>>>,
    swallow_click: Signal<bool>,
    focus: Rc<RefCell<FocusTargets>>,
}

impl MenuState {
    pub(crate) fn new(open: Open, entries: Vec<MenuEntry>) -> Self {
        Self {
            open,
            active: Signal::new(None),
            entries: Rc::new(RefCell::new(entries)),
            swallow_click: Signal::new(false),
            focus: Rc::new(RefCell::new(FocusTargets::default())),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_open()
    }

    /// Sets the call that focuses the trigger. The menu returns focus there when it closes.
    pub(crate) fn set_trigger_focus(&self, focus: impl Fn() + 'static) {
        self.focus.borrow_mut().trigger = Some(Rc::new(focus));
    }

    fn set_item_focus(&self, index: usize, focus: impl Fn() + 'static) {
        let mut targets = self.focus.borrow_mut();
        if targets.items.len() <= index {
            targets.items.resize(index + 1, None);
        }
        targets.items[index] = Some(Rc::new(focus));
    }

    fn focus_item(&self, index: usize) {
        let target = self.focus.borrow().items.get(index).cloned().flatten();
        if let Some(focus) = target {
            focus();
        }
    }

    pub(crate) fn focus_trigger(&self) {
        let target = self.focus.borrow().trigger.clone();
        if let Some(focus) = target {
            focus();
        }
    }

    /// Makes `index` the active item and moves focus to it.
    fn highlight(&self, index: usize) {
        self.active.set(Some(index));
        self.focus_item(index);
    }

    /// Opens the menu with no active item.
    pub(crate) fn show(&self) {
        self.active.set(None);
        self.open.set(true);
    }

    /// Closes the menu and clears the active item.
    pub(crate) fn close(&self) {
        self.active.set(None);
        self.open.set(false);
    }

    /// Closes the menu and returns focus to the trigger.
    pub(crate) fn dismiss(&self) {
        self.close();
        self.focus_trigger();
    }

    /// Handles a click on the trigger.
    pub(crate) fn toggle(&self) {
        if self.swallow_click.get() {
            self.swallow_click.set(false);
            return;
        }
        if self.is_open() {
            self.close();
        } else {
            self.show();
        }
    }

    /// Handles a key press while the trigger or the menu has focus.
    pub(crate) fn key(&self, event: &KeyEvent) {
        // Only a click right after the key that set this flag is dropped, so a stale flag from
        // a key without a click cannot swallow a later click.
        self.swallow_click.set(false);
        if !self.is_open() {
            match event.key.as_str() {
                "ArrowDown" => self.open_at_edge(true),
                "ArrowUp" => self.open_at_edge(false),
                // The browser also sends a click to the focused trigger for these keys.
                "Enter" | " " => {
                    self.swallow_click.set(true);
                    self.open_at_edge(true);
                }
                _ => return,
            }
            event.prevent_default();
            return;
        }
        match event.key.as_str() {
            "ArrowDown" => self.move_active(1),
            "ArrowUp" => self.move_active(-1),
            "Home" => self.jump(false),
            "End" => self.jump(true),
            "Enter" | " " => {
                self.swallow_click.set(true);
                match self.active.get() {
                    Some(index) => self.activate(index),
                    None => self.dismiss(),
                }
            }
            "Escape" => {
                self.dismiss();
                return;
            }
            "Tab" => {
                self.close();
                return;
            }
            typed if is_typeahead(event) => self.typeahead(typed),
            _ => return,
        }
        event.prevent_default();
    }

    /// Runs the item at `index`, toggles its checkbox, and closes the menu. Disabled items and
    /// separators do nothing.
    pub(crate) fn activate(&self, index: usize) {
        let mut entries = self.entries.borrow_mut();
        let Some(MenuEntry::Item(item)) = entries.get_mut(index) else {
            return;
        };
        if item.is_disabled() {
            return;
        }
        if let Some(checked) = item.checked {
            checked.set(!checked.get());
        }
        if let Some(on_select) = item.on_select.as_mut() {
            on_select();
        }
        drop(entries);
        self.dismiss();
    }

    pub(crate) fn open_at_edge(&self, first: bool) {
        self.active.set(None);
        self.open.set(true);
        self.move_active(if first { 1 } else { -1 });
    }

    fn enabled_indices(&self) -> Vec<usize> {
        self.entries
            .borrow()
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| match entry {
                MenuEntry::Item(item) if !item.is_disabled() => Some(index),
                _ => None,
            })
            .collect()
    }

    fn position_of_active(&self, enabled: &[usize]) -> Option<usize> {
        self.active
            .get()
            .and_then(|active| enabled.iter().position(|&index| index == active))
    }

    fn move_active(&self, step: isize) {
        let enabled = self.enabled_indices();
        if enabled.is_empty() {
            return;
        }
        let next = match self.position_of_active(&enabled) {
            None if step > 0 => 0,
            None => enabled.len() - 1,
            Some(position) => {
                (position as isize + step).rem_euclid(enabled.len() as isize) as usize
            }
        };
        self.highlight(enabled[next]);
    }

    fn jump(&self, to_last: bool) {
        let enabled = self.enabled_indices();
        let target = if to_last {
            enabled.last()
        } else {
            enabled.first()
        };
        if let Some(&target) = target {
            self.highlight(target);
        }
    }

    /// Moves to the next enabled item after the active one whose label starts with `typed`.
    fn typeahead(&self, typed: &str) {
        let wanted = typed.to_lowercase();
        let enabled = self.enabled_indices();
        if enabled.is_empty() {
            return;
        }
        let start = self
            .position_of_active(&enabled)
            .map_or(0, |position| position + 1);
        let entries = self.entries.borrow();
        let found = (0..enabled.len())
            .map(|offset| enabled[(start + offset) % enabled.len()])
            .find(|&index| match &entries[index] {
                MenuEntry::Item(item) => item.label.to_lowercase().starts_with(&wanted),
                MenuEntry::Separator => false,
            });
        drop(entries);
        if let Some(index) = found {
            self.highlight(index);
        }
    }
}

fn is_typeahead(event: &KeyEvent) -> bool {
    event.key.chars().count() == 1 && !event.ctrl && !event.alt && !event.meta
}

/// One row of a menu as the panel renders it.
struct Row {
    label: String,
    disabled: Option<Prop<bool>>,
    checked: Option<Model<bool>>,
}

/// Builds the `role="menu"` panel for `state`, hidden while the menu is closed.
pub(crate) fn menu_panel<R: Renderer>(
    r: &Shared<R>,
    state: &MenuState,
    id: &str,
    labelled_by: Option<&str>,
) -> R::Node {
    let panel = el(
        r,
        "div",
        &[("id", id), ("role", "menu"), ("class", "penoos-menu")],
    );
    if let Some(labelled_by) = labelled_by {
        penoos_view::set_attribute(r, &panel, "aria-labelledby", labelled_by);
    }
    let open = state.open.clone();
    bind_attr(r, &panel, "hidden", move || html_bool(!open.is_open()));

    let rows: Vec<Option<Row>> = state
        .entries
        .borrow()
        .iter()
        .map(|entry| match entry {
            MenuEntry::Item(item) => Some(Row {
                label: item.label.clone(),
                disabled: item.disabled,
                checked: item.checked,
            }),
            MenuEntry::Separator => None,
        })
        .collect();
    for (index, row) in rows.into_iter().enumerate() {
        let node = match row {
            Some(row) => {
                let node = item_node(r, state, id, index, row);
                let (focus_r, focus_node) = (Shared::clone(r), node.clone());
                state.set_item_focus(index, move || penoos_view::focus(&focus_r, &focus_node));
                node
            }
            None => el(
                r,
                "div",
                &[("role", "separator"), ("class", "penoos-menu-separator")],
            ),
        };
        penoos_view::append_child(r, &panel, &node);
    }
    panel
}

fn item_node<R: Renderer>(
    r: &Shared<R>,
    state: &MenuState,
    menu_id: &str,
    index: usize,
    row: Row,
) -> R::Node {
    let Row {
        label,
        disabled,
        checked,
    } = row;
    let role = if checked.is_some() {
        "menuitemcheckbox"
    } else {
        "menuitem"
    };
    let node = el(
        r,
        "div",
        &[
            ("id", &item_id(menu_id, index)),
            ("role", role),
            ("class", "penoos-menu-item"),
            ("tabindex", "-1"),
        ],
    );
    text_in(r, &node, &label);
    bind_attr(r, &node, "aria-disabled", move || {
        aria_bool(disabled.is_some_and(|d| d.get()))
    });
    if let Some(model) = checked {
        bind_attr(r, &node, "aria-checked", move || {
            Some(if model.get() { "true" } else { "false" }.to_owned())
        });
    }
    let active = state.active;
    bind(r, &node, move |r, node| {
        set_class(r, node, "is-active", active.get() == Some(index));
    });
    let activate = state.clone();
    add_listener(
        r,
        &node,
        "click",
        Box::new(move || activate.activate(index)),
    );
    node
}

fn item_id(menu_id: &str, index: usize) -> String {
    format!("{menu_id}-item-{index}")
}

/// The class list of a menu trigger button.
pub(crate) fn trigger_class() -> String {
    classes([
        "penoos-button",
        ButtonVariant::Outline.class(),
        ButtonSize::Md.class(),
    ])
}

/// Builds a dropdown menu.
pub fn dropdown_menu<R: Renderer>(r: &Shared<R>, props: DropdownMenuProps<R::Node>) -> R::Node {
    let DropdownMenuProps {
        id,
        label,
        entries,
        open,
        outside,
    } = props;
    let state = MenuState::new(
        Open::from_model(open.unwrap_or_else(|| Model::new(Signal::new(false)))),
        entries,
    );
    let (trigger_id, menu_id) = (format!("{id}-trigger"), format!("{id}-menu"));

    let wrapper = el(r, "div", &[("class", "penoos-dropdown-menu")]);
    let trigger = el(
        r,
        "button",
        &[
            ("type", "button"),
            ("id", &trigger_id),
            ("class", &trigger_class()),
            ("aria-haspopup", "menu"),
            ("aria-controls", &menu_id),
        ],
    );
    text_in(r, &trigger, &label);
    let open_state = state.open.clone();
    bind_attr(r, &trigger, "aria-expanded", move || {
        Some(
            if open_state.is_open() {
                "true"
            } else {
                "false"
            }
            .to_owned(),
        )
    });
    let toggle = state.clone();
    add_listener(r, &trigger, "click", Box::new(move || toggle.toggle()));
    let (focus_r, focus_trigger) = (Shared::clone(r), trigger.clone());
    state.set_trigger_focus(move || penoos_view::focus(&focus_r, &focus_trigger));

    let panel = menu_panel(r, &state, &menu_id, Some(&trigger_id));
    penoos_view::append_child(r, &wrapper, &trigger);
    penoos_view::append_child(r, &wrapper, &panel);
    if let Some(pointer) = outside {
        close_on_outside(&wrapper, &state, pointer);
    }
    add_key_listener(r, &wrapper, move |event| state.key(event));
    wrapper
}

/// Closes an open menu on a press outside `wrapper`, returning focus to the trigger, and on focus
/// that moves outside it, without moving focus.
fn close_on_outside<N: Clone + 'static>(
    wrapper: &N,
    state: &MenuState,
    pointer: Rc<dyn Pointer<Target = N>>,
) {
    let (press_state, focus_state) = (state.clone(), state.clone());
    let (press_open, focus_open) = (state.open.clone(), state.open.clone());
    let (press_box, focus_box) = (wrapper.clone(), wrapper.clone());
    let (press_pointer, focus_pointer) = (Rc::clone(&pointer), Rc::clone(&pointer));
    let press = pointer.listen(Box::new(move |press| {
        if press_open.is_open() && !press_pointer.contains(&press_box, &press.target) {
            press_state.dismiss();
        }
    }));
    let focus = pointer.listen_focus(Box::new(move |target| {
        if focus_open.is_open() && !focus_pointer.contains(&focus_box, target) {
            focus_state.close();
        }
    }));
    let _ = on_cleanup(move || {
        pointer.unlisten(press);
        pointer.unlisten(focus);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    fn fire(m: &Mounted<RecordingRenderer>, node: RecordedNode, event: &str) {
        RecordingRenderer::fire(&m.renderer, node, event);
    }

    fn key(m: &Mounted<RecordingRenderer>, node: RecordedNode, key: &str) {
        RecordingRenderer::fire_key(&m.renderer, node, key);
    }

    /// Presses `key` on `node` and returns whether a handler prevented its default action.
    fn press(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> bool {
        let event = KeyEvent::new(name);
        RecordingRenderer::fire_key_event(&m.renderer, node, &event);
        event.is_default_prevented()
    }

    fn attr(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> Option<String> {
        m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    /// Returns (trigger, panel, items) of a dropdown built by `mount`.
    fn parts(m: &Mounted<RecordingRenderer>) -> (RecordedNode, RecordedNode, Vec<RecordedNode>) {
        let r = m.renderer.borrow();
        let trigger = r.children(m.root)[0];
        let panel = r.children(m.root)[1];
        (trigger, panel, r.children(panel).to_vec())
    }

    fn fruit(picked: Signal<usize>, banana_disabled: Signal<bool>) -> Vec<MenuEntry> {
        vec![
            MenuEntry::Item(MenuItem::new("Apple").on_select(move || picked.set(1))),
            MenuEntry::Item(
                MenuItem::new("Banana")
                    .disabled(banana_disabled)
                    .on_select(move || picked.set(2)),
            ),
            MenuEntry::Item(MenuItem::new("Cherry").on_select(move || picked.set(3))),
        ]
    }

    fn fruit_menu(entries: Vec<MenuEntry>) -> Mounted<RecordingRenderer> {
        mount(
            |r| dropdown_menu(r, DropdownMenuProps::new("fruit", "Fruit", entries)),
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn trigger_toggles_menu_and_reports_expanded() {
        let m = fruit_menu(fruit(Signal::new(0), Signal::new(false)));
        let (trigger, panel, _) = parts(&m);
        assert_eq!(attr(&m, trigger, "aria-haspopup").as_deref(), Some("menu"));
        assert_eq!(attr(&m, trigger, "aria-expanded").as_deref(), Some("false"));
        assert_eq!(attr(&m, panel, "role").as_deref(), Some("menu"));
        assert!(attr(&m, panel, "hidden").is_some());
        fire(&m, trigger, "click");
        assert_eq!(attr(&m, trigger, "aria-expanded").as_deref(), Some("true"));
        assert!(attr(&m, panel, "hidden").is_none());
        fire(&m, trigger, "click");
        assert_eq!(attr(&m, trigger, "aria-expanded").as_deref(), Some("false"));
    }

    #[test]
    fn arrow_keys_open_and_move_over_enabled_items() {
        let m = fruit_menu(fruit(Signal::new(0), Signal::new(true)));
        let (_, _, items) = parts(&m);
        let root = m.root;
        let focused = |m: &Mounted<RecordingRenderer>| m.renderer.borrow().focused();
        key(&m, root, "ArrowDown");
        assert_eq!(focused(&m), Some(items[0]));
        key(&m, root, "ArrowDown");
        assert_eq!(focused(&m), Some(items[2]));
        key(&m, root, "ArrowDown");
        assert_eq!(focused(&m), Some(items[0]));
        key(&m, root, "ArrowUp");
        assert_eq!(focused(&m), Some(items[2]));
        key(&m, root, "Home");
        assert_eq!(focused(&m), Some(items[0]));
        key(&m, root, "End");
        assert_eq!(focused(&m), Some(items[2]));
        assert!(m.renderer.borrow().has_class(items[2], "is-active"));
    }

    #[test]
    fn enter_selects_active_item_and_click_after_key_does_not_reopen() {
        let picked = Signal::new(0);
        let m = fruit_menu(fruit(picked, Signal::new(false)));
        let (trigger, panel, _) = parts(&m);
        let root = m.root;
        key(&m, root, "ArrowDown");
        key(&m, root, "ArrowDown");
        key(&m, root, "Enter");
        assert_eq!(picked.get(), 2);
        assert!(attr(&m, panel, "hidden").is_some());
        // The browser sends a click for Enter to the trigger; it must not reopen the menu.
        fire(&m, trigger, "click");
        assert!(attr(&m, panel, "hidden").is_some());
        fire(&m, trigger, "click");
        assert!(attr(&m, panel, "hidden").is_none());
    }

    #[test]
    fn escape_and_tab_close_the_menu() {
        let m = fruit_menu(fruit(Signal::new(0), Signal::new(false)));
        let (_, panel, _) = parts(&m);
        let root = m.root;
        key(&m, root, "ArrowDown");
        key(&m, root, "Escape");
        assert!(attr(&m, panel, "hidden").is_some());
        key(&m, root, "ArrowUp");
        key(&m, root, "Tab");
        assert!(attr(&m, panel, "hidden").is_some());
    }

    #[test]
    fn letter_moves_to_next_matching_item() {
        let m = fruit_menu(vec![
            MenuEntry::Item(MenuItem::new("Apple")),
            MenuEntry::Item(MenuItem::new("Banana")),
            MenuEntry::Item(MenuItem::new("Blueberry")),
        ]);
        let (_, _, items) = parts(&m);
        let root = m.root;
        key(&m, root, "ArrowDown");
        key(&m, root, "b");
        assert_eq!(m.renderer.borrow().focused(), Some(items[1]));
        key(&m, root, "B");
        assert_eq!(m.renderer.borrow().focused(), Some(items[2]));
    }

    #[test]
    fn clicking_enabled_item_selects_and_disabled_item_is_ignored() {
        let picked = Signal::new(0);
        let m = fruit_menu(fruit(picked, Signal::new(true)));
        let (trigger, panel, items) = parts(&m);
        fire(&m, trigger, "click");
        fire(&m, items[1], "click");
        assert_eq!(picked.get(), 0);
        assert!(attr(&m, panel, "hidden").is_none());
        fire(&m, items[2], "click");
        assert_eq!(picked.get(), 3);
        assert!(attr(&m, panel, "hidden").is_some());
    }

    #[test]
    fn checkbox_item_toggles_its_model_and_reports_checked() {
        let checked = Model::new(Signal::new(false));
        let m = mount(
            |r| {
                let entries = vec![MenuEntry::Item(MenuItem::new("Wrap").checkbox(checked))];
                dropdown_menu(r, DropdownMenuProps::new("view", "View", entries))
            },
            RecordingRenderer::new(),
        );
        let (trigger, _, items) = parts(&m);
        assert_eq!(
            attr(&m, items[0], "role").as_deref(),
            Some("menuitemcheckbox")
        );
        assert_eq!(attr(&m, items[0], "aria-checked").as_deref(), Some("false"));
        fire(&m, trigger, "click");
        fire(&m, items[0], "click");
        assert!(checked.get());
        assert_eq!(attr(&m, items[0], "aria-checked").as_deref(), Some("true"));
    }

    #[test]
    fn disabled_signal_updates_aria_disabled() {
        let disabled = Signal::new(false);
        let m = fruit_menu(vec![MenuEntry::Item(
            MenuItem::new("Save").disabled(disabled),
        )]);
        let (_, _, items) = parts(&m);
        assert_eq!(attr(&m, items[0], "aria-disabled"), None);
        disabled.set(true);
        assert_eq!(attr(&m, items[0], "aria-disabled").as_deref(), Some("true"));
    }

    #[test]
    fn separator_is_a_separator_row_and_is_skipped_by_keys() {
        let m = fruit_menu(vec![
            MenuEntry::Item(MenuItem::new("New")),
            MenuEntry::Separator,
            MenuEntry::Item(MenuItem::new("Quit")),
        ]);
        let (_, _, items) = parts(&m);
        assert_eq!(attr(&m, items[1], "role").as_deref(), Some("separator"));
        key(&m, m.root, "ArrowDown");
        key(&m, m.root, "ArrowDown");
        assert_eq!(m.renderer.borrow().focused(), Some(items[2]));
    }

    #[test]
    fn bound_open_model_controls_visibility() {
        let open = Model::new(Signal::new(false));
        let m = mount(
            |r| {
                let props = DropdownMenuProps::new(
                    "fruit",
                    "Fruit",
                    fruit(Signal::new(0), Signal::new(false)),
                )
                .open(open);
                dropdown_menu(r, props)
            },
            RecordingRenderer::new(),
        );
        let (_, panel, _) = parts(&m);
        open.set(true);
        assert!(attr(&m, panel, "hidden").is_none());
    }

    #[test]
    fn keyboard_opening_focuses_first_item_and_arrows_move_focus() {
        let m = fruit_menu(fruit(Signal::new(0), Signal::new(true)));
        let (trigger, _, items) = parts(&m);
        assert!(press(&m, m.root, "ArrowDown"));
        assert_eq!(m.renderer.borrow().focused(), Some(items[0]));
        assert!(press(&m, m.root, "ArrowDown"));
        assert_eq!(m.renderer.borrow().focused(), Some(items[2]));
        assert!(press(&m, m.root, "ArrowUp"));
        assert_eq!(m.renderer.borrow().focused(), Some(items[0]));
        assert_ne!(m.renderer.borrow().focused(), Some(trigger));
    }

    #[test]
    fn enter_on_closed_trigger_opens_at_first_item_and_drops_its_click() {
        let m = fruit_menu(fruit(Signal::new(0), Signal::new(false)));
        let (trigger, panel, items) = parts(&m);
        assert!(press(&m, m.root, "Enter"));
        assert!(attr(&m, panel, "hidden").is_none());
        assert_eq!(m.renderer.borrow().focused(), Some(items[0]));
        fire(&m, trigger, "click");
        assert!(attr(&m, panel, "hidden").is_none());
    }

    #[test]
    fn escape_returns_focus_to_trigger() {
        let m = fruit_menu(fruit(Signal::new(0), Signal::new(false)));
        let (trigger, panel, _) = parts(&m);
        assert!(press(&m, m.root, "ArrowDown"));
        assert!(!press(&m, m.root, "Escape"));
        assert!(attr(&m, panel, "hidden").is_some());
        assert_eq!(m.renderer.borrow().focused(), Some(trigger));
    }

    #[test]
    fn enter_on_active_item_runs_it_and_returns_focus_to_trigger() {
        let picked = Signal::new(0);
        let m = fruit_menu(fruit(picked, Signal::new(false)));
        let (trigger, _, _) = parts(&m);
        assert!(press(&m, m.root, "ArrowDown"));
        assert!(press(&m, m.root, "Enter"));
        assert_eq!(picked.get(), 1);
        assert_eq!(m.renderer.borrow().focused(), Some(trigger));
    }

    #[test]
    fn keys_the_menu_owns_are_default_prevented_and_tab_is_not() {
        let m = fruit_menu(fruit(Signal::new(0), Signal::new(false)));
        assert!(!press(&m, m.root, "x-unhandled"));
        assert!(press(&m, m.root, "ArrowDown"));
        assert!(press(&m, m.root, "Home"));
        assert!(press(&m, m.root, "End"));
        assert!(press(&m, m.root, "Enter"));
        assert!(press(&m, m.root, "ArrowDown"));
        assert!(!press(&m, m.root, "Tab"));
    }

    #[test]
    fn a_press_outside_closes_the_menu_and_returns_focus_to_the_trigger() {
        use penoos_platform::fake::FakePointer;

        let open = Signal::new(true);
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let props = DropdownMenuProps::new("m", "Menu", Vec::new())
            .open(Model::new(open))
            .close_on_outside_press(pointer.clone());
        let m = mount(|r| dropdown_menu(r, props), RecordingRenderer::new());
        let outside = m.renderer.borrow_mut().create_element("div");

        pointer.press(0.0, 0.0, outside);
        assert!(!open.get());
    }

    #[test]
    fn focus_moving_outside_the_menu_closes_it() {
        use penoos_platform::fake::FakePointer;

        let open = Signal::new(true);
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let props = DropdownMenuProps::new("m", "Menu", Vec::new())
            .open(Model::new(open))
            .close_on_outside_press(pointer.clone());
        let m = mount(|r| dropdown_menu(r, props), RecordingRenderer::new());
        let outside = m.renderer.borrow_mut().create_element("button");

        pointer.focus_moved_to(outside);
        assert!(!open.get());
    }
}
