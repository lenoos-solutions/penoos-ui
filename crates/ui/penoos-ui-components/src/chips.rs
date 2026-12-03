//! Chips: a list of removable chips, bound to a `Model<Vec<String>>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The list's accessible name. |
//! | `items` | required | A `Model<Vec<String>>`. Removing a chip writes the shorter list back. |
//! | `disabled` | `false` | Reactive. Disables the remove buttons and ignores Backspace, Delete, and reorder keys. |
//! | `max_visible` | none | Shows the first `n` chips and a "+N more" button, which expands the list and then reads "Show fewer". |
//! | `add_input` | none | A text input at the end of the list. Enter sends the trimmed text to the `on_add` callback, and the host adds the chip. |
//!
//! Each chip is a focusable list item. Backspace or Delete on a focused chip removes it and focuses
//! the chip that takes its place, or the new last chip. Alt with ArrowLeft or ArrowRight moves the
//! chip one place earlier or later in the list, and focus follows it. Each remove button is named
//! "Remove {name}". Chips are keyed by position, so duplicate names are fine. The list re-renders
//! only the chips whose text changed.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    KeyEvent, Model, Prop, Renderer, Shared, add_key_listener, add_listener, append_child,
    create_text, focus, for_each, set_text,
};

use crate::util::{bind, bind_attr, el, html_bool, text_in};

/// The placeholder and callback of an add input.
type AddInput = (String, Rc<dyn Fn(String)>);

/// The props of [`chips`].
pub struct ChipsProps {
    label: String,
    items: Model<Vec<String>>,
    disabled: Option<Prop<bool>>,
    max_visible: Option<usize>,
    add: Option<AddInput>,
}

impl ChipsProps {
    /// Props for a list named `label` that shows the bound `items`.
    pub fn new(label: &str, items: Model<Vec<String>>) -> Self {
        Self {
            label: label.to_owned(),
            items,
            disabled: None,
            max_visible: None,
            add: None,
        }
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Shows only the first `count` chips, then a "+N more" button. Pressing it shows every chip,
    /// and the button then reads "Show fewer".
    #[must_use]
    pub fn max_visible(mut self, count: usize) -> Self {
        self.max_visible = Some(count);
        self
    }

    /// Adds a text input after the chips, with `placeholder`. Enter sends the trimmed text to
    /// `on_add`, when it is not empty, and clears the input. The host adds the chip.
    #[must_use]
    pub fn add_input(mut self, placeholder: &str, on_add: impl Fn(String) + 'static) -> Self {
        self.add = Some((placeholder.to_owned(), Rc::new(on_add)));
        self
    }
}

/// Builds a list of removable chips.
pub fn chips<R: Renderer>(r: &Shared<R>, props: ChipsProps) -> R::Node {
    let ChipsProps {
        label,
        items,
        disabled,
        max_visible,
        add,
    } = props;
    let list = el(
        r,
        "ul",
        &[("class", "penoos-chips"), ("aria-label", &label)],
    );
    let expanded = Signal::new(false);
    let owner = Rc::new(ChipList::<R> {
        items,
        disabled,
        nodes: RefCell::new(Vec::new()),
    });
    for_each(
        r,
        &list,
        move || {
            let all = items.get();
            let limit = match max_visible {
                Some(count) if !expanded.get() => count,
                _ => all.len(),
            };
            all.into_iter().enumerate().take(limit).collect::<Vec<_>>()
        },
        |item: &(usize, String)| item.0,
        move |r, item: &(usize, String)| chip(r, item, &owner),
    );
    if let Some(count) = max_visible {
        append_child(r, &list, &overflow_button(r, items, expanded, count));
    }
    if let Some((placeholder, on_add)) = add {
        append_child(
            r,
            &list,
            &add_row(r, &label, &placeholder, on_add, disabled),
        );
    }
    list
}

/// The "+N more" button, which toggles between showing `count` chips and all of them. It is
/// hidden when every chip already fits.
fn overflow_button<R: Renderer>(
    r: &Shared<R>,
    items: Model<Vec<String>>,
    expanded: Signal<bool>,
    count: usize,
) -> R::Node {
    let row = el(r, "li", &[("class", "penoos-chips__more")]);
    bind_attr(r, &row, "hidden", move || {
        html_bool(items.with(Vec::len) <= count)
    });
    let button = el(
        r,
        "button",
        &[("type", "button"), ("class", "penoos-chips__toggle")],
    );
    let text = create_text(r, "");
    append_child(r, &button, &text);
    bind(r, &text, move |r, node| {
        let message = if expanded.get() {
            "Show fewer".to_owned()
        } else {
            format!("+{} more", items.with(Vec::len).saturating_sub(count))
        };
        set_text(r, node, &message);
    });
    add_listener(
        r,
        &button,
        "click",
        Box::new(move || expanded.set(!expanded.get())),
    );
    append_child(r, &row, &button);
    row
}

/// The text input at the end of the list. Enter sends the trimmed text to `on_add`.
fn add_row<R: Renderer>(
    r: &Shared<R>,
    label: &str,
    placeholder: &str,
    on_add: Rc<dyn Fn(String)>,
    disabled: Option<Prop<bool>>,
) -> R::Node {
    let row = el(r, "li", &[("class", "penoos-chips__add")]);
    let input = el(
        r,
        "input",
        &[
            ("type", "text"),
            ("class", "penoos-chips__input"),
            ("placeholder", placeholder),
            ("aria-label", &format!("Add to {label}")),
        ],
    );
    bind_attr(r, &input, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });
    let (shared, node) = (Shared::clone(r), input.clone());
    add_key_listener(r, &input, move |event: &KeyEvent| {
        if event.key != "Enter" {
            return;
        }
        event.prevent_default();
        let text = shared.borrow().read_value(&node).trim().to_owned();
        if !text.is_empty() {
            shared.borrow_mut().write_value(&node, "");
            on_add(text);
        }
    });
    append_child(r, &row, &input);
    row
}

/// The state shared by the chips of one list.
struct ChipList<R: Renderer> {
    items: Model<Vec<String>>,
    disabled: Option<Prop<bool>>,
    /// The chip node at each position, so focus can move to a neighbour after a removal.
    nodes: RefCell<Vec<Option<R::Node>>>,
}

impl<R: Renderer> ChipList<R> {
    /// Removes the chip at `index` and focuses the chip that takes its place, or the new last
    /// chip. Returns `false` when nothing was removed.
    fn remove(&self, r: &Shared<R>, index: usize) -> bool {
        if self.disabled.is_some_and(|d| d.get()) {
            return false;
        }
        let mut list = self.items.get();
        if index >= list.len() {
            return false;
        }
        list.remove(index);
        // Setting the list rebuilds the chips synchronously, so `nodes` is current afterwards.
        self.items.set(list);
        let remaining = self.items.with(Vec::len);
        if let Some(target) = remaining.checked_sub(1).map(|last| index.min(last)) {
            let node = self.nodes.borrow().get(target).cloned().flatten();
            if let Some(node) = node {
                focus(r, &node);
            }
        }
        true
    }

    /// Swaps the chip at `index` with its neighbour one place away (`delta` is -1 or 1), and
    /// focuses it at its new place. Returns `false` at the ends or when disabled.
    fn reorder(&self, r: &Shared<R>, index: usize, delta: isize) -> bool {
        if self.disabled.is_some_and(|d| d.get()) {
            return false;
        }
        let mut list = self.items.get();
        let Some(target) = index.checked_add_signed(delta) else {
            return false;
        };
        if index >= list.len() || target >= list.len() {
            return false;
        }
        list.swap(index, target);
        // As in `remove`, the chips are rebuilt before `set` returns.
        self.items.set(list);
        let node = self.nodes.borrow().get(target).cloned().flatten();
        if let Some(node) = node {
            focus(r, &node);
        }
        true
    }

    fn register(&self, index: usize, node: &R::Node) {
        let mut nodes = self.nodes.borrow_mut();
        if nodes.len() <= index {
            nodes.resize(index + 1, None);
        }
        nodes[index] = Some(node.clone());
    }
}

fn chip<R: Renderer>(r: &Shared<R>, item: &(usize, String), owner: &Rc<ChipList<R>>) -> R::Node {
    let (index, name) = (item.0, item.1.as_str());
    let node = el(r, "li", &[("class", "penoos-chip"), ("tabindex", "0")]);
    owner.register(index, &node);
    text_in(r, &node, name);

    let remove = el(
        r,
        "button",
        &[
            ("type", "button"),
            ("class", "penoos-chip__remove"),
            ("aria-label", &format!("Remove {name}")),
        ],
    );
    text_in(r, &remove, "×");
    let disabled = owner.disabled;
    bind_attr(r, &remove, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });
    {
        let (list, click_r) = (Rc::clone(owner), Shared::clone(r));
        add_listener(
            r,
            &remove,
            "click",
            Box::new(move || {
                list.remove(&click_r, index);
            }),
        );
    }
    {
        let (list, key_r) = (Rc::clone(owner), Shared::clone(r));
        add_key_listener(r, &node, move |event: &KeyEvent| {
            let moved = match event.key.as_str() {
                "Backspace" | "Delete" => list.remove(&key_r, index),
                "ArrowLeft" if event.alt => list.reorder(&key_r, index, -1),
                "ArrowRight" if event.alt => list.reorder(&key_r, index, 1),
                _ => false,
            };
            if moved {
                event.prevent_default();
            }
        });
    }
    append_child(r, &node, &remove);
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    fn chip_nodes(m: &Mounted<RecordingRenderer>) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        r.children(m.root)
            .iter()
            .copied()
            .filter(|n| {
                r.tag(*n) == Some("li") && crate::util::has_class_attr(&r, *n, "penoos-chip")
            })
            .collect()
    }

    fn remove_button(m: &Mounted<RecordingRenderer>, index: usize) -> RecordedNode {
        let chip = chip_nodes(m)[index];
        m.renderer.borrow().children(chip)[1]
    }

    fn names(m: &Mounted<RecordingRenderer>) -> Vec<String> {
        let r = m.renderer.borrow();
        chip_nodes(m)
            .iter()
            .map(|c| r.text(r.children(*c)[0]).unwrap_or_default().to_owned())
            .collect()
    }

    fn mounted(
        items: &Signal<Vec<String>>,
        disabled: Option<Signal<bool>>,
    ) -> Mounted<RecordingRenderer> {
        mount(
            |r| {
                let mut props = ChipsProps::new("Tags", Model::new(*items));
                if let Some(disabled) = disabled {
                    props = props.disabled(disabled);
                }
                chips(r, props)
            },
            RecordingRenderer::new(),
        )
    }

    fn list(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn renders_one_named_chip_per_item() {
        let items = Signal::new(list(&["Rust", "UI"]));
        let m = mounted(&items, None);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "aria-label"), Some("Tags"));
        drop(r);
        assert_eq!(names(&m), ["Rust", "UI"]);
        let r = m.renderer.borrow();
        assert_eq!(
            r.attr(r.children(chip_nodes(&m)[1])[1], "aria-label"),
            Some("Remove UI")
        );
    }

    #[test]
    fn clicking_remove_writes_the_shorter_list_back() {
        let items = Signal::new(list(&["a", "b", "c"]));
        let m = mounted(&items, None);
        RecordingRenderer::fire(&m.renderer, remove_button(&m, 1), "click");
        assert_eq!(items.get(), list(&["a", "c"]));
        assert_eq!(names(&m), ["a", "c"]);
    }

    #[test]
    fn duplicate_names_are_removed_by_position() {
        let items = Signal::new(list(&["a", "b", "a"]));
        let m = mounted(&items, None);
        RecordingRenderer::fire(&m.renderer, remove_button(&m, 2), "click");
        assert_eq!(items.get(), list(&["a", "b"]));
    }

    #[test]
    fn backspace_and_delete_remove_the_focused_chip() {
        let items = Signal::new(list(&["a", "b", "c"]));
        let m = mounted(&items, None);
        let chip = chip_nodes(&m)[0];
        RecordingRenderer::fire_key(&m.renderer, chip, "Enter");
        assert_eq!(items.get().len(), 3);
        RecordingRenderer::fire_key(&m.renderer, chip, "Backspace");
        assert_eq!(items.get(), list(&["b", "c"]));
        let chip = chip_nodes(&m)[1];
        RecordingRenderer::fire_key(&m.renderer, chip, "Delete");
        assert_eq!(items.get(), list(&["b"]));
    }

    #[test]
    fn the_list_follows_the_model() {
        let items = Signal::new(list(&["a"]));
        let m = mounted(&items, None);
        items.set(list(&["x", "y"]));
        assert_eq!(names(&m), ["x", "y"]);
    }

    #[test]
    fn disabled_blocks_clicks_and_keys_and_disables_the_buttons() {
        let items = Signal::new(list(&["a", "b"]));
        let disabled = Signal::new(true);
        let m = mounted(&items, Some(disabled));
        assert_eq!(
            m.renderer.borrow().attr(remove_button(&m, 0), "disabled"),
            Some("")
        );
        RecordingRenderer::fire(&m.renderer, remove_button(&m, 0), "click");
        RecordingRenderer::fire_key(&m.renderer, chip_nodes(&m)[0], "Backspace");
        assert_eq!(items.get(), list(&["a", "b"]));

        disabled.set(false);
        assert_eq!(
            m.renderer.borrow().attr(remove_button(&m, 0), "disabled"),
            None
        );
        RecordingRenderer::fire(&m.renderer, remove_button(&m, 0), "click");
        assert_eq!(items.get(), list(&["b"]));
    }

    fn press(m: &Mounted<RecordingRenderer>, chip: RecordedNode, key: &str) -> KeyEvent {
        let event = KeyEvent::new(key);
        RecordingRenderer::fire_key_event(&m.renderer, chip, &event);
        event
    }

    #[test]
    fn removing_a_chip_focuses_the_one_that_takes_its_place() {
        let items = Signal::new(list(&["a", "b", "c"]));
        let m = mounted(&items, None);
        press(&m, chip_nodes(&m)[1], "Backspace");
        assert_eq!(items.get(), list(&["a", "c"]));
        assert_eq!(m.renderer.borrow().focused(), Some(chip_nodes(&m)[1]));
        assert_eq!(names(&m)[1], "c");
    }

    #[test]
    fn removing_the_last_chip_focuses_the_new_last_chip() {
        let items = Signal::new(list(&["a", "b"]));
        let m = mounted(&items, None);
        RecordingRenderer::fire(&m.renderer, remove_button(&m, 1), "click");
        assert_eq!(m.renderer.borrow().focused(), Some(chip_nodes(&m)[0]));
    }

    #[test]
    fn a_removal_key_is_default_prevented_and_other_keys_are_not() {
        let items = Signal::new(list(&["a", "b"]));
        let m = mounted(&items, None);
        let other = press(&m, chip_nodes(&m)[0], "a");
        assert!(!other.is_default_prevented());
        assert_eq!(items.get().len(), 2);
        let removal = press(&m, chip_nodes(&m)[0], "Delete");
        assert!(removal.is_default_prevented());
        assert_eq!(items.get(), list(&["b"]));
    }

    #[test]
    fn a_disabled_list_does_not_prevent_the_removal_key() {
        let items = Signal::new(list(&["a"]));
        let m = mounted(&items, Some(Signal::new(true)));
        let event = press(&m, chip_nodes(&m)[0], "Backspace");
        assert!(!event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    fn find_class(
        m: &Mounted<RecordingRenderer>,
        node: RecordedNode,
        class: &str,
    ) -> Option<RecordedNode> {
        let children = {
            let r = m.renderer.borrow();
            if crate::util::has_class_attr(&r, node, class) {
                return Some(node);
            }
            r.children(node).to_vec()
        };
        children
            .into_iter()
            .find_map(|child| find_class(m, child, class))
    }

    #[test]
    fn max_visible_shows_the_first_chips_and_a_button_that_expands() {
        let items = Signal::new(list(&["a", "b", "c", "d"]));
        let m = mount(
            |r| chips(r, ChipsProps::new("Tags", Model::new(items)).max_visible(2)),
            RecordingRenderer::new(),
        );
        assert_eq!(names(&m), ["a", "b"]);
        let toggle = find_class(&m, m.root, "penoos-chips__toggle").unwrap();
        assert_eq!(
            m.renderer
                .borrow()
                .text(m.renderer.borrow().children(toggle)[0]),
            Some("+2 more")
        );
        RecordingRenderer::fire(&m.renderer, toggle, "click");
        assert_eq!(names(&m), ["a", "b", "c", "d"]);
        assert_eq!(
            m.renderer
                .borrow()
                .text(m.renderer.borrow().children(toggle)[0]),
            Some("Show fewer")
        );
    }

    #[test]
    fn overflow_button_is_hidden_when_every_chip_fits() {
        let items = Signal::new(list(&["a"]));
        let m = mount(
            |r| chips(r, ChipsProps::new("Tags", Model::new(items)).max_visible(2)),
            RecordingRenderer::new(),
        );
        let row = find_class(&m, m.root, "penoos-chips__more").unwrap();
        assert_eq!(m.renderer.borrow().attr(row, "hidden"), Some(""));
    }

    #[test]
    fn add_input_sends_the_trimmed_text_on_enter_and_clears_the_input() {
        let added = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&added);
        let items = Signal::new(list(&["a"]));
        let m = mount(
            |r| {
                chips(
                    r,
                    ChipsProps::new("Tags", Model::new(items))
                        .add_input("Add a tag", move |text| sink.borrow_mut().push(text)),
                )
            },
            RecordingRenderer::new(),
        );
        let input = find_class(&m, m.root, "penoos-chips__input").unwrap();
        penoos_ui_view::set_attribute(&m.renderer, &input, "value", "  new  ");
        let enter = press(&m, input, "Enter");
        assert!(enter.is_default_prevented());
        assert_eq!(*added.borrow(), ["new"]);
        assert_eq!(m.renderer.borrow().attr(input, "value"), Some(""));

        penoos_ui_view::set_attribute(&m.renderer, &input, "value", "   ");
        press(&m, input, "Enter");
        assert_eq!(added.borrow().len(), 1, "a blank entry adds nothing");
    }

    #[test]
    fn alt_arrows_reorder_the_chip_and_follow_it_with_focus() {
        let items = Signal::new(list(&["a", "b", "c"]));
        let m = mount(
            |r| chips(r, ChipsProps::new("Tags", Model::new(items))),
            RecordingRenderer::new(),
        );
        let mut alt_right = KeyEvent::new("ArrowRight");
        alt_right.alt = true;
        RecordingRenderer::fire_key_event(&m.renderer, chip_nodes(&m)[0], &alt_right);
        assert!(alt_right.is_default_prevented());
        assert_eq!(items.get(), list(&["b", "a", "c"]));
        assert_eq!(m.renderer.borrow().focused(), Some(chip_nodes(&m)[1]));

        let mut alt_left_at_start = KeyEvent::new("ArrowLeft");
        alt_left_at_start.alt = true;
        RecordingRenderer::fire_key_event(&m.renderer, chip_nodes(&m)[0], &alt_left_at_start);
        assert!(!alt_left_at_start.is_default_prevented());
        assert_eq!(items.get(), list(&["b", "a", "c"]));
    }
}
