//! Chips: a list of removable chips, bound to a `Model<Vec<String>>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The list's accessible name. |
//! | `items` | required | A `Model<Vec<String>>`. Removing a chip writes the shorter list back. |
//! | `disabled` | `false` | Reactive. Disables the remove buttons and ignores Backspace and Delete. |
//!
//! Each chip is a focusable list item. Backspace or Delete on a focused chip removes it and focuses
//! the chip that takes its place, or the new last chip. Each remove button is named "Remove
//! {name}". Chips are keyed by position, so duplicate names are fine. The list re-renders only the
//! chips whose text changed.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_reactive::Signal;
use penoos_view::{
    add_key_listener, add_listener, append_child, focus, for_each, KeyEvent, Model, Prop, Renderer,
    Shared,
};

use crate::util::{bind_attr, el, html_bool, text_in};

/// The props of [`chips`].
pub struct ChipsProps {
    label: String,
    items: Model<Vec<String>>,
    disabled: Option<Prop<bool>>,
}

impl ChipsProps {
    /// Props for a list named `label` that shows the bound `items`.
    pub fn new(label: &str, items: Model<Vec<String>>) -> Self {
        Self {
            label: label.to_owned(),
            items,
            disabled: None,
        }
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }
}

/// Builds a list of removable chips.
pub fn chips<R: Renderer>(r: &Shared<R>, props: ChipsProps) -> R::Node {
    let ChipsProps {
        label,
        items,
        disabled,
    } = props;
    let list = el(
        r,
        "ul",
        &[("class", "penoos-chips"), ("aria-label", &label)],
    );
    let owner = Rc::new(ChipList::<R> {
        items,
        disabled,
        nodes: RefCell::new(Vec::new()),
    });
    for_each(
        r,
        &list,
        move || items.get().into_iter().enumerate().collect::<Vec<_>>(),
        |item: &(usize, String)| item.0,
        move |r, item: &(usize, String)| chip(r, item, &owner),
    );
    list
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
            if matches!(event.key.as_str(), "Backspace" | "Delete") && list.remove(&key_r, index) {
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
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    fn chip_nodes(m: &Mounted<RecordingRenderer>) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        r.children(m.root)
            .iter()
            .copied()
            .filter(|n| r.tag(*n) == Some("li"))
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
}
