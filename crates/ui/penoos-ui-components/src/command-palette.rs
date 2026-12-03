//! Command palette: a searchable list of commands in a dialog.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Prefixes the ids of the input, the list, and the options. |
//! | `items` | required | [`CommandItem`] values, in display order. |
//! | `label` | `Command palette` | The accessible name of the dialog. |
//! | `placeholder` | `Type a command or search` | The hint of the search input, and its accessible name. |
//! | `open` | closed | A `Model<bool>`. Bind it to show, hide, and read the palette. |
//!
//! Filtering: each typed query keeps the items whose label contains it, ignoring case. The other
//! items stay in the tree, hidden. When nothing matches, a "No results" status appears.
//!
//! Keyboard, from the search input: ArrowDown and ArrowUp move through the visible items and wrap.
//! Enter runs the active item and closes the palette. Escape closes the palette.
//!
//! Pointer: a click on a visible item runs it and closes the palette. A disabled item is shown
//! with `aria-disabled="true"`, but a click or a key cannot run it.
//!
//! Groups: an item with [`CommandItem::group`] is preceded by a heading with that name, which is
//! `role="presentation"`. Its items should be adjacent. The heading is hidden while none of its
//! items match the query.
//!
//! Focus: when the palette opens, focus moves to the search input. When it closes, the query is
//! cleared, so the next opening starts with the full list.
//!
//! Accessibility: the dialog is `role="dialog"` with `aria-modal`. The input is a `combobox` that
//! controls the `listbox` and names its active option with `aria-activedescendant`. Options are
//! `role="option"` with `aria-selected`. The "No results" message is a `status` region.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_platform::{KeyPress, Keyboard, Pointer};
use penoos_ui_reactive::{Signal, effect, on_cleanup};
use penoos_ui_view::{
    KeyEvent, Model, Renderer, Shared, add_key_listener, add_listener, append_child, bind_model,
    focus, set_attribute, set_class,
};

use crate::dialog::{SharedClose, close_on_outside_press};
use crate::util::{bind, bind_attr, el, html_bool, text_in};

/// One command in a palette.
pub struct CommandItem {
    label: String,
    on_select: Option<Box<dyn FnMut()>>,
    disabled: bool,
    group: Option<String>,
}

impl CommandItem {
    /// A command with `label` as its visible text.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            on_select: None,
            disabled: false,
            group: None,
        }
    }

    /// Sets the handler that runs when the command is chosen.
    #[must_use]
    pub fn on_select(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }

    /// Shows the command but does not let it run. Arrow keys skip it, and a click does nothing.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    /// Puts the command under a heading named `name`. Commands with the same group that follow
    /// each other share one heading.
    #[must_use]
    pub fn group(mut self, name: &str) -> Self {
        self.group = Some(name.to_owned());
        self
    }
}

/// The props of [`command_palette`]. `N` is the backend's node handle, which the pointer port needs.
pub struct CommandPaletteProps<N> {
    id: String,
    label: String,
    placeholder: String,
    items: Vec<CommandItem>,
    open: Option<Model<bool>>,
    shortcut: Option<Rc<dyn Keyboard>>,
    outside: Option<Rc<dyn Pointer<Target = N>>>,
}

impl<N: Clone + 'static> CommandPaletteProps<N> {
    /// Props for a palette with `id` and its `items`, in order.
    pub fn new(id: &str, items: Vec<CommandItem>) -> Self {
        Self {
            id: id.to_owned(),
            label: "Command palette".to_owned(),
            placeholder: "Type a command or search".to_owned(),
            items,
            open: None,
            shortcut: None,
            outside: None,
        }
    }

    /// Sets the accessible name of the dialog.
    #[must_use]
    pub fn label(mut self, label: &str) -> Self {
        self.label = label.to_owned();
        self
    }

    /// Sets the hint of the search input.
    #[must_use]
    pub fn placeholder(mut self, placeholder: &str) -> Self {
        self.placeholder = placeholder.to_owned();
        self
    }

    /// Binds the open state to the parent's model.
    #[must_use]
    pub fn open(mut self, open: Model<bool>) -> Self {
        self.open = Some(open);
        self
    }

    /// Opens the palette on Ctrl+K or Command+K, through the keyboard port. It works with the
    /// `open` model. The listener is removed when the palette's scope ends.
    #[must_use]
    pub fn shortcut(mut self, keyboard: Rc<dyn Keyboard>) -> Self {
        self.shortcut = Some(keyboard);
        self
    }

    /// Closes the palette when a press lands outside it, through the `pointer` port. It works with
    /// the `open` model.
    #[must_use]
    pub fn close_on_outside_press(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.outside = Some(pointer);
        self
    }
}

/// The state of one palette, shared by its event handlers and bindings.
#[derive(Clone)]
struct Palette {
    labels: Rc<Vec<String>>,
    disabled: Rc<Vec<bool>>,
    groups: Rc<Vec<Option<String>>>,
    items: Rc<RefCell<Vec<CommandItem>>>,
    query: Model<String>,
    open: Model<bool>,
    active: Signal<Option<usize>>,
}

impl Palette {
    fn visible(&self, index: usize) -> bool {
        self.query.with(|query| {
            query.is_empty()
                || self.labels[index]
                    .to_lowercase()
                    .contains(&query.to_lowercase())
        })
    }

    fn visible_indices(&self) -> Vec<usize> {
        (0..self.labels.len())
            .filter(|&i| self.visible(i))
            .collect()
    }

    /// Whether the keys can reach the item: it matches the query and is not disabled.
    fn navigable(&self, index: usize) -> bool {
        !self.disabled[index] && self.visible(index)
    }

    /// The active item, or `None` when it is hidden by the current query.
    fn current(&self) -> Option<usize> {
        self.active.get().filter(|&index| self.navigable(index))
    }

    fn move_active(&self, step: isize) {
        let navigable: Vec<usize> = (0..self.labels.len())
            .filter(|&i| self.navigable(i))
            .collect();
        if navigable.is_empty() {
            return;
        }
        let position = self
            .current()
            .and_then(|active| navigable.iter().position(|&index| index == active));
        let next = match position {
            None if step > 0 => 0,
            None => navigable.len() - 1,
            Some(position) => {
                (position as isize + step).rem_euclid(navigable.len() as isize) as usize
            }
        };
        self.active.set(Some(navigable[next]));
    }

    fn select(&self, index: usize) {
        if self.disabled[index] {
            return;
        }
        if let Some(on_select) = self.items.borrow_mut()[index].on_select.as_mut() {
            on_select();
        }
        self.close();
    }

    fn close(&self) {
        self.active.set(None);
        self.open.set(false);
    }

    fn key(&self, event: &KeyEvent) {
        match event.key.as_str() {
            "ArrowDown" => self.move_active(1),
            "ArrowUp" => self.move_active(-1),
            "Enter" => match self.current() {
                Some(index) => self.select(index),
                None => return,
            },
            "Escape" => {
                self.close();
                return;
            }
            _ => return,
        }
        event.prevent_default();
    }
}

fn option_id(id: &str, index: usize) -> String {
    format!("{id}-option-{index}")
}

/// Opens the palette when Ctrl+K or Command+K is pressed.
fn open_on_shortcut(keyboard: Rc<dyn Keyboard>, open: Model<bool>) {
    let id = keyboard.listen(Box::new(move |press: &KeyPress| {
        if (press.ctrl || press.meta) && press.key.eq_ignore_ascii_case("k") {
            open.set(true);
        }
    }));
    let _ = on_cleanup(move || keyboard.unlisten(id));
}

/// Builds a command palette.
pub fn command_palette<R: Renderer>(r: &Shared<R>, props: CommandPaletteProps<R::Node>) -> R::Node {
    let CommandPaletteProps {
        id,
        label,
        placeholder,
        items,
        open,
        shortcut,
        outside,
    } = props;
    let palette = Palette {
        labels: Rc::new(items.iter().map(|item| item.label.clone()).collect()),
        disabled: Rc::new(items.iter().map(|item| item.disabled).collect()),
        groups: Rc::new(items.iter().map(|item| item.group.clone()).collect()),
        items: Rc::new(RefCell::new(items)),
        query: Model::new(Signal::new(String::new())),
        open: open.unwrap_or_else(|| Model::new(Signal::new(false))),
        active: Signal::new(None),
    };
    if let Some(keyboard) = shortcut {
        open_on_shortcut(keyboard, palette.open);
    }
    let (input_id, list_id, empty_id) = (
        format!("{id}-input"),
        format!("{id}-listbox"),
        format!("{id}-empty"),
    );

    let root = el(
        r,
        "div",
        &[
            ("id", &id),
            ("role", "dialog"),
            ("aria-modal", "true"),
            ("aria-label", &label),
            ("class", "penoos-command-palette"),
        ],
    );
    let shown = palette.open;
    bind_attr(r, &root, "hidden", move || html_bool(!shown.get()));
    if let Some(pointer) = outside {
        let model = palette.open;
        let close: SharedClose = Rc::new(RefCell::new(Box::new(move || model.set(false))));
        close_on_outside_press(&root, palette.open.prop(), pointer, close);
    }

    let input = el(
        r,
        "input",
        &[
            ("id", &input_id),
            ("type", "text"),
            ("role", "combobox"),
            ("class", "penoos-command__input"),
            ("aria-autocomplete", "list"),
            ("aria-expanded", "true"),
            ("aria-controls", &list_id),
            ("aria-label", &placeholder),
            ("placeholder", &placeholder),
        ],
    );
    bind_model(r, &input, palette.query);
    let prefix = id.clone();
    let active = palette.clone();
    bind_attr(r, &input, "aria-activedescendant", move || {
        active.current().map(|index| option_id(&prefix, index))
    });
    let keys = palette.clone();
    add_key_listener(r, &input, move |event| keys.key(event));
    let (focus_r, focus_input, shown_for_focus) = (Shared::clone(r), input.clone(), palette.open);
    effect(move || {
        if shown_for_focus.get() {
            focus(&focus_r, &focus_input);
        }
    });
    let reset = palette.clone();
    effect(move || {
        if !reset.open.get() {
            reset.query.set(String::new());
            reset.active.set(None);
        }
    });
    append_child(r, &root, &input);

    let list = el(
        r,
        "div",
        &[
            ("id", &list_id),
            ("role", "listbox"),
            ("class", "penoos-command__list"),
        ],
    );
    for index in 0..palette.labels.len() {
        let group_starts = index == 0 || palette.groups[index - 1] != palette.groups[index];
        if let Some(name) = palette.groups[index].as_ref().filter(|_| group_starts) {
            let end = (index..palette.labels.len())
                .find(|&j| palette.groups[j] != palette.groups[index])
                .unwrap_or(palette.labels.len());
            let heading = el(
                r,
                "div",
                &[("role", "presentation"), ("class", "penoos-command__group")],
            );
            text_in(r, &heading, name);
            let group = palette.clone();
            bind_attr(r, &heading, "hidden", move || {
                html_bool(!(index..end).any(|i| group.visible(i)))
            });
            append_child(r, &list, &heading);
        }
        let option = el(
            r,
            "div",
            &[
                ("id", &option_id(&id, index)),
                ("role", "option"),
                ("class", "penoos-command__item"),
            ],
        );
        text_in(r, &option, &palette.labels[index]);
        if palette.disabled[index] {
            set_attribute(r, &option, "aria-disabled", "true");
        }
        let (filter, current) = (palette.clone(), palette.clone());
        bind_attr(r, &option, "hidden", move || {
            html_bool(!filter.visible(index))
        });
        bind_attr(r, &option, "aria-selected", move || {
            Some(
                if current.current() == Some(index) {
                    "true"
                } else {
                    "false"
                }
                .to_owned(),
            )
        });
        let active = palette.active;
        bind(r, &option, move |r, node| {
            set_class(r, node, "is-active", active.get() == Some(index));
        });
        let chosen = palette.clone();
        add_listener(r, &option, "click", Box::new(move || chosen.select(index)));
        append_child(r, &list, &option);
    }
    append_child(r, &root, &list);

    let empty = el(
        r,
        "div",
        &[
            ("id", &empty_id),
            ("role", "status"),
            ("class", "penoos-command__empty"),
        ],
    );
    text_in(r, &empty, "No results");
    let any = palette.clone();
    bind_attr(r, &empty, "hidden", move || {
        html_bool(!any.visible_indices().is_empty())
    });
    append_child(r, &root, &empty);
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    struct Palette3 {
        m: Mounted<RecordingRenderer>,
        input: RecordedNode,
        options: Vec<RecordedNode>,
        empty: RecordedNode,
    }

    fn attr_of(m: &Mounted<RecordingRenderer>, node: RecordedNode, name: &str) -> Option<String> {
        m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    fn attr(p: &Palette3, node: RecordedNode, name: &str) -> Option<String> {
        p.m.renderer.borrow().attr(node, name).map(str::to_owned)
    }

    fn key(p: &Palette3, key: &str) {
        RecordingRenderer::fire_key(&p.m.renderer, p.input, key);
    }

    fn type_text(p: &Palette3, text: &str) {
        p.m.renderer.borrow_mut().write_value(&p.input, text);
        RecordingRenderer::fire(&p.m.renderer, p.input, "input");
    }

    fn palette(open: Model<bool>, picked: Signal<usize>) -> Palette3 {
        let m = mount(
            |r| {
                let items = vec![
                    CommandItem::new("Save").on_select(move || picked.set(1)),
                    CommandItem::new("Open file").on_select(move || picked.set(2)),
                    CommandItem::new("Save as").on_select(move || picked.set(3)),
                ];
                command_palette(r, CommandPaletteProps::new("cmd", items).open(open))
            },
            RecordingRenderer::new(),
        );
        let (input, options, empty) = {
            let r = m.renderer.borrow();
            let children = r.children(m.root).to_vec();
            let options = r.children(children[1]).to_vec();
            (children[0], options, children[2])
        };
        Palette3 {
            m,
            input,
            options,
            empty,
        }
    }

    fn open_palette() -> (Palette3, Model<bool>, Signal<usize>) {
        let open = Model::new(Signal::new(true));
        let picked = Signal::new(0);
        (palette(open, picked), open, picked)
    }

    #[test]
    fn dialog_is_modal_and_named_and_hidden_when_closed() {
        let open = Model::new(Signal::new(false));
        let p = palette(open, Signal::new(0));
        assert_eq!(attr(&p, p.m.root, "role").as_deref(), Some("dialog"));
        assert_eq!(attr(&p, p.m.root, "aria-modal").as_deref(), Some("true"));
        assert_eq!(
            attr(&p, p.m.root, "aria-label").as_deref(),
            Some("Command palette")
        );
        assert!(attr(&p, p.m.root, "hidden").is_some());
        open.set(true);
        assert!(attr(&p, p.m.root, "hidden").is_none());
    }

    #[test]
    fn input_is_a_combobox_controlling_the_listbox() {
        let (p, _, _) = open_palette();
        assert_eq!(attr(&p, p.input, "role").as_deref(), Some("combobox"));
        assert_eq!(
            attr(&p, p.input, "aria-controls").as_deref(),
            Some("cmd-listbox")
        );
        assert_eq!(attr(&p, p.input, "aria-activedescendant"), None);
    }

    #[test]
    fn typing_hides_items_that_do_not_match() {
        let (p, _, _) = open_palette();
        type_text(&p, "SAVE");
        assert!(attr(&p, p.options[0], "hidden").is_none());
        assert!(attr(&p, p.options[1], "hidden").is_some());
        assert!(attr(&p, p.options[2], "hidden").is_none());
        assert!(attr(&p, p.empty, "hidden").is_some());
    }

    #[test]
    fn no_match_shows_the_status_message() {
        let (p, _, _) = open_palette();
        type_text(&p, "zzz");
        assert!(attr(&p, p.empty, "hidden").is_none());
        assert_eq!(attr(&p, p.empty, "role").as_deref(), Some("status"));
    }

    #[test]
    fn arrows_move_over_visible_items_and_enter_runs_the_active_one() {
        let (p, open, picked) = open_palette();
        type_text(&p, "save");
        key(&p, "ArrowDown");
        assert_eq!(
            attr(&p, p.input, "aria-activedescendant").as_deref(),
            Some("cmd-option-0")
        );
        key(&p, "ArrowDown");
        assert_eq!(
            attr(&p, p.input, "aria-activedescendant").as_deref(),
            Some("cmd-option-2")
        );
        assert_eq!(
            attr(&p, p.options[2], "aria-selected").as_deref(),
            Some("true")
        );
        key(&p, "ArrowDown");
        assert_eq!(
            attr(&p, p.input, "aria-activedescendant").as_deref(),
            Some("cmd-option-0")
        );
        key(&p, "ArrowUp");
        key(&p, "Enter");
        assert_eq!(picked.get(), 3);
        assert!(!open.get());
    }

    #[test]
    fn escape_closes_the_palette() {
        let (p, open, _) = open_palette();
        key(&p, "ArrowDown");
        key(&p, "Escape");
        assert!(!open.get());
        assert_eq!(attr(&p, p.input, "aria-activedescendant"), None);
    }

    #[test]
    fn clicking_an_option_runs_it_and_closes() {
        let (p, open, picked) = open_palette();
        RecordingRenderer::fire(&p.m.renderer, p.options[1], "click");
        assert_eq!(picked.get(), 2);
        assert!(!open.get());
    }

    #[test]
    fn hidden_active_item_is_not_announced() {
        let (p, _, _) = open_palette();
        key(&p, "ArrowDown");
        assert_eq!(
            attr(&p, p.input, "aria-activedescendant").as_deref(),
            Some("cmd-option-0")
        );
        type_text(&p, "open");
        assert_eq!(attr(&p, p.input, "aria-activedescendant"), None);
    }

    #[test]
    fn handled_keys_are_default_prevented_and_escape_is_not() {
        let (p, _, _) = open_palette();
        for name in ["ArrowDown", "ArrowUp", "Enter"] {
            let event = penoos_ui_view::KeyEvent::new(name);
            RecordingRenderer::fire_key_event(&p.m.renderer, p.input, &event);
            assert!(event.is_default_prevented(), "{name} should be prevented");
        }
        let escape = penoos_ui_view::KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&p.m.renderer, p.input, &escape);
        assert!(!escape.is_default_prevented());
    }

    #[test]
    fn ctrl_or_command_k_opens_the_palette_and_other_keys_do_not() {
        use penoos_ui_platform::KeyPress;
        use penoos_ui_platform::fake::FakeKeyboard;
        use penoos_ui_view::Model;

        let open = Signal::new(false);
        let keyboard = Rc::new(FakeKeyboard::new());
        let props = CommandPaletteProps::new("cmd", vec![CommandItem::new("Open file")])
            .open(Model::new(open))
            .shortcut(keyboard.clone());
        let _m = mount(|r| command_palette(r, props), RecordingRenderer::new());

        keyboard.press(&KeyPress::new("k"));
        assert!(!open.get());
        let mut shortcut = KeyPress::new("k");
        shortcut.ctrl = true;
        keyboard.press(&shortcut);
        assert!(open.get());
    }

    #[test]
    fn a_press_outside_closes_the_palette_through_the_pointer_port() {
        use penoos_ui_platform::fake::FakePointer;
        use penoos_ui_view::Model;

        let open = Signal::new(true);
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let props = CommandPaletteProps::new("cmd", vec![CommandItem::new("Open file")])
            .open(Model::new(open))
            .close_on_outside_press(pointer.clone());
        let m = mount(|r| command_palette(r, props), RecordingRenderer::new());
        let outside = m.renderer.borrow_mut().create_element("div");

        pointer.press(0.0, 0.0, m.root);
        assert!(open.get());
        pointer.press(0.0, 0.0, outside);
        assert!(!open.get());
    }

    fn mount_items(items: Vec<CommandItem>, open: Model<bool>) -> Mounted<RecordingRenderer> {
        mount(
            |r| command_palette(r, CommandPaletteProps::new("cmd", items).open(open)),
            RecordingRenderer::new(),
        )
    }

    fn input_of(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[0]
    }

    fn list_of(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[1]
    }

    fn text_of(m: &Mounted<RecordingRenderer>, node: RecordedNode) -> Option<String> {
        let r = m.renderer.borrow();
        r.text(r.children(node)[0]).map(str::to_owned)
    }

    #[test]
    fn disabled_items_are_skipped_by_the_arrows_and_never_run() {
        let picked = Signal::new(0);
        let m = mount_items(
            vec![
                CommandItem::new("Cut")
                    .disabled()
                    .on_select(move || picked.set(1)),
                CommandItem::new("Copy").on_select(move || picked.set(2)),
            ],
            Model::new(Signal::new(true)),
        );
        let input = input_of(&m);
        RecordingRenderer::fire_key(&m.renderer, input, "ArrowDown");
        assert_eq!(
            attr_of(&m, input, "aria-activedescendant").as_deref(),
            Some("cmd-option-1")
        );
        RecordingRenderer::fire_key(&m.renderer, input, "Enter");
        assert_eq!(picked.get(), 2);
    }

    #[test]
    fn a_click_on_a_disabled_item_neither_runs_it_nor_closes_the_palette() {
        let picked = Signal::new(0);
        let open = Signal::new(true);
        let m = mount_items(
            vec![
                CommandItem::new("Cut")
                    .disabled()
                    .on_select(move || picked.set(1)),
            ],
            Model::new(open),
        );
        let option = list_of(&m);
        let option = m.renderer.borrow().children(option)[0];
        assert_eq!(
            attr_of(&m, option, "aria-disabled").as_deref(),
            Some("true")
        );
        RecordingRenderer::fire(&m.renderer, option, "click");
        assert_eq!(picked.get(), 0);
        assert!(open.get());
    }

    #[test]
    fn grouped_commands_sit_under_a_presentation_heading_that_hides_without_matches() {
        let m = mount_items(
            vec![
                CommandItem::new("Save").group("File"),
                CommandItem::new("Open").group("File"),
                CommandItem::new("Undo").group("Edit"),
            ],
            Model::new(Signal::new(true)),
        );
        let children = m.renderer.borrow().children(list_of(&m)).to_vec();
        assert_eq!(children.len(), 5, "two headings and three options");
        assert_eq!(
            attr_of(&m, children[0], "role").as_deref(),
            Some("presentation")
        );
        assert_eq!(text_of(&m, children[0]).as_deref(), Some("File"));
        assert_eq!(text_of(&m, children[3]).as_deref(), Some("Edit"));

        let input = input_of(&m);
        m.renderer.borrow_mut().write_value(&input, "undo");
        RecordingRenderer::fire(&m.renderer, input, "input");
        assert!(attr_of(&m, children[0], "hidden").is_some());
        assert!(attr_of(&m, children[3], "hidden").is_none());
    }

    #[test]
    fn opening_moves_focus_to_the_search_input() {
        let open = Signal::new(false);
        let m = mount_items(vec![CommandItem::new("Save")], Model::new(open));
        assert_eq!(m.renderer.borrow().focused(), None);
        open.set(true);
        assert_eq!(m.renderer.borrow().focused(), Some(input_of(&m)));
    }

    #[test]
    fn closing_clears_the_query_so_the_next_opening_starts_with_every_command() {
        let open = Signal::new(true);
        let p = palette(Model::new(open), Signal::new(0));
        type_text(&p, "save");
        assert!(attr(&p, p.options[1], "hidden").is_some());
        open.set(false);
        assert_eq!(attr(&p, p.input, "value").as_deref(), Some(""));
        assert!(attr(&p, p.options[1], "hidden").is_none());
    }
}
