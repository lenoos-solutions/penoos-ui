//! A row of toggle buttons with single or multiple selection.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `items` | required | The labels. Each label is also the value stored in the model. |
//! | `selection` | required | [`ToggleGroupProps::single`] binds a `Model<String>`, where `""` means nothing is pressed. [`ToggleGroupProps::multiple`] binds a `Model<Vec<String>>`. |
//! | `label` | none | The group's accessible name (`aria-label`). |
//! | `disabled` | `false` | Reactive. Disables every item. |
//! | `aria_labels` | none | One accessible name per item, by position. Use it for icon-only items, whose visible label is a glyph. |
//!
//! Each item is a `<button type="button">` with a reactive `aria-pressed`, so Space and Enter
//! press it without extra code. In single mode, pressing the pressed item releases it. In
//! multiple mode, each item toggles on its own and the selection keeps the order in which the
//! items were pressed.
//!
//! Keyboard uses a roving tab stop, as in the APG toolbar pattern. Tab enters the group at the
//! item that last had focus. Arrow keys, Home, and End move focus between items, wrapping at the
//! ends. They do not press items. Handled keys are default-prevented, so the page does not scroll.

use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    KeyEvent, Model, Prop, Renderer, Shared, add_key_listener, add_listener, append_child,
    set_attribute,
};

use crate::radio_group::step;
use crate::util::{bind_attr, el, html_bool, text_in};

#[derive(Clone, Copy)]
enum Selection {
    Single(Model<String>),
    Multiple(Model<Vec<String>>),
}

/// The props of [`toggle_group`].
pub struct ToggleGroupProps {
    items: Vec<String>,
    selection: Selection,
    label: Option<String>,
    disabled: Option<Prop<bool>>,
    aria_labels: Vec<String>,
    vertical: bool,
    wrap: bool,
}

impl ToggleGroupProps {
    /// Props for a group where at most one item is pressed. The model holds the pressed label,
    /// or `""` for none.
    pub fn single(items: &[&str], selected: Model<String>) -> Self {
        Self::new(items, Selection::Single(selected))
    }

    /// Props for a group where any number of items can be pressed. The model holds the pressed
    /// labels in the order they were pressed.
    pub fn multiple(items: &[&str], selected: Model<Vec<String>>) -> Self {
        Self::new(items, Selection::Multiple(selected))
    }

    fn new(items: &[&str], selection: Selection) -> Self {
        Self {
            items: items.iter().map(|item| (*item).to_owned()).collect(),
            selection,
            label: None,
            disabled: None,
            aria_labels: Vec::new(),
            vertical: false,
            wrap: false,
        }
    }

    /// Stacks the items in a column. ArrowUp and ArrowDown then move between them, and the
    /// left and right arrows do nothing.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Lets the items wrap onto more lines when the row is too narrow. Without it the items stay
    /// on one line and the group scrolls sideways in a narrow container.
    #[must_use]
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// Sets the group's accessible name.
    #[must_use]
    pub fn label(mut self, text: &str) -> Self {
        self.label = Some(text.to_owned());
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Sets the accessible name of each item, by position. The name replaces the visible label
    /// for assistive technology, so an icon-only item can be named "Bold" while its glyph is "B".
    /// Items past the end of `names` keep their visible label as the name.
    #[must_use]
    pub fn aria_labels(mut self, names: &[&str]) -> Self {
        self.aria_labels = names.iter().map(|name| (*name).to_owned()).collect();
        self
    }
}

/// Builds a toggle group.
pub fn toggle_group<R: Renderer>(r: &Shared<R>, props: ToggleGroupProps) -> R::Node {
    let ToggleGroupProps {
        items,
        selection,
        label,
        disabled,
        aria_labels,
        vertical,
        wrap,
    } = props;

    let mut class = String::from("penoos-toggle-group");
    if vertical {
        class.push_str(" penoos-toggle-group--vertical");
    }
    if wrap {
        class.push_str(" penoos-toggle-group--wrap");
    }
    let group = el(r, "div", &[("role", "group"), ("class", &class)]);
    if let Some(text) = &label {
        set_attribute(r, &group, "aria-label", text);
    }
    if vertical {
        set_attribute(r, &group, "aria-orientation", "vertical");
    }
    let is_disabled = move || disabled.is_some_and(|d| d.get());

    let buttons: Rc<Vec<R::Node>> = Rc::new(
        items
            .iter()
            .map(|_| {
                el(
                    r,
                    "button",
                    &[("type", "button"), ("class", "penoos-toggle-item")],
                )
            })
            .collect(),
    );
    // The tab stop follows focus, so Tab returns to the item the user last reached.
    let stop: Signal<usize> = Signal::new(0);

    for (index, item) in items.into_iter().enumerate() {
        let button = buttons[index].clone();
        text_in(r, &button, &item);
        if let Some(name) = aria_labels.get(index) {
            set_attribute(r, &button, "aria-label", name);
        }

        bind_attr(r, &button, "tabindex", move || {
            Some(if stop.get() == index { "0" } else { "-1" }.to_owned())
        });
        add_listener(r, &button, "focus", Box::new(move || stop.set(index)));

        let key_buttons = Rc::clone(&buttons);
        let key_r = Rc::clone(r);
        add_key_listener(r, &button, move |event: &KeyEvent| {
            if event.alt || event.ctrl || event.meta {
                return;
            }
            if vertical && matches!(event.key.as_str(), "ArrowLeft" | "ArrowRight") {
                return;
            }
            if let Some(target) = step(&event.key, index, key_buttons.len()) {
                event.prevent_default();
                stop.set(target);
                penoos_ui_view::focus(&key_r, &key_buttons[target]);
            }
        });

        let pressed_item = item.clone();
        bind_attr(r, &button, "aria-pressed", move || {
            let pressed = match selection {
                Selection::Single(model) => model.get() == pressed_item,
                Selection::Multiple(model) => model.with(|items| items.contains(&pressed_item)),
            };
            Some(if pressed { "true" } else { "false" }.to_owned())
        });
        bind_attr(r, &button, "disabled", move || html_bool(is_disabled()));

        let click_item = item.clone();
        add_listener(
            r,
            &button,
            "click",
            Box::new(move || {
                if is_disabled() {
                    return;
                }
                match selection {
                    Selection::Single(model) => {
                        let next = if model.get() == click_item {
                            String::new()
                        } else {
                            click_item.clone()
                        };
                        model.set(next);
                    }
                    Selection::Multiple(model) => {
                        model.set(toggled(model.get(), &click_item));
                    }
                }
            }),
        );
        append_child(r, &group, &button);
    }
    group
}

/// `values` with `item` removed when present, or appended when absent.
pub(crate) fn toggled(mut values: Vec<String>, item: &str) -> Vec<String> {
    match values.iter().position(|v| v == item) {
        Some(index) => {
            values.remove(index);
        }
        None => values.push(item.to_owned()),
    }
    values
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{KeyEvent, Model, mount};

    use super::{ToggleGroupProps, toggle_group};

    fn items(m: &penoos_ui_view::Mounted<RecordingRenderer>) -> Vec<RecordedNode> {
        m.renderer.borrow().children(m.root).to_vec()
    }

    fn pressed(m: &penoos_ui_view::Mounted<RecordingRenderer>) -> Vec<String> {
        let r = m.renderer.borrow();
        items(m)
            .iter()
            .map(|n| r.attr(*n, "aria-pressed").unwrap().to_owned())
            .collect()
    }

    #[test]
    fn item_aria_label_names_an_icon_item_separately_from_its_glyph() {
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["B", "I"], Model::new(Signal::new(String::new())))
                        .aria_labels(&["Bold", "Italic"]),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let buttons = r.children(m.root).to_vec();
        assert_eq!(r.attr(buttons[0], "aria-label"), Some("Bold"));
        assert_eq!(r.text(r.children(buttons[0])[0]), Some("B"));
        assert_eq!(r.attr(buttons[1], "aria-label"), Some("Italic"));
    }

    #[test]
    fn single_mode_presses_one_item_and_releases_it_on_a_second_press() {
        let selected = Signal::new(String::new());
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["Bold", "Italic"], Model::new(selected)),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(pressed(&m), ["false", "false"]);

        RecordingRenderer::fire(&m.renderer, items(&m)[0], "click");
        assert_eq!(selected.get(), "Bold");
        assert_eq!(pressed(&m), ["true", "false"]);

        RecordingRenderer::fire(&m.renderer, items(&m)[1], "click");
        assert_eq!(
            selected.get(),
            "Italic",
            "pressing another item replaces the first"
        );
        assert_eq!(pressed(&m), ["false", "true"]);

        RecordingRenderer::fire(&m.renderer, items(&m)[1], "click");
        assert_eq!(selected.get(), "", "pressing the pressed item releases it");
    }

    #[test]
    fn multiple_mode_toggles_each_item_and_keeps_press_order() {
        let selected = Signal::new(Vec::<String>::new());
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::multiple(&["A", "B", "C"], Model::new(selected)),
                )
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(&m.renderer, items(&m)[2], "click");
        RecordingRenderer::fire(&m.renderer, items(&m)[0], "click");
        assert_eq!(selected.get(), ["C", "A"]);
        assert_eq!(pressed(&m), ["true", "false", "true"]);

        RecordingRenderer::fire(&m.renderer, items(&m)[2], "click");
        assert_eq!(selected.get(), ["A"]);
    }

    #[test]
    fn aria_pressed_follows_the_model_from_outside() {
        let selected = Signal::new(String::from("B"));
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["A", "B"], Model::new(selected)),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(pressed(&m), ["false", "true"]);
        selected.set("A".to_owned());
        assert_eq!(pressed(&m), ["true", "false"]);
    }

    #[test]
    fn multiple_mode_reflects_external_changes() {
        let selected = Signal::new(vec!["A".to_owned()]);
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::multiple(&["A", "B"], Model::new(selected)),
                )
            },
            RecordingRenderer::new(),
        );
        selected.set(vec!["B".to_owned()]);
        assert_eq!(pressed(&m), ["false", "true"]);
    }

    #[test]
    fn disabled_group_disables_every_item_and_ignores_presses() {
        let selected = Signal::new(String::new());
        let disabled = Signal::new(true);
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["A", "B"], Model::new(selected)).disabled(disabled),
                )
            },
            RecordingRenderer::new(),
        );
        for item in items(&m) {
            assert_eq!(m.renderer.borrow().attr(item, "disabled"), Some(""));
        }
        RecordingRenderer::fire(&m.renderer, items(&m)[0], "click");
        assert_eq!(selected.get(), "");

        disabled.set(false);
        RecordingRenderer::fire(&m.renderer, items(&m)[0], "click");
        assert_eq!(selected.get(), "A");
    }

    #[test]
    fn the_group_is_named_and_only_one_item_is_in_the_tab_order() {
        let selected = Signal::new(String::new());
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["A", "B"], Model::new(selected)).label("Alignment"),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("group"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Alignment"));
        let stops: Vec<_> = r
            .children(m.root)
            .iter()
            .map(|item| {
                assert_eq!(r.attr(*item, "type"), Some("button"));
                r.attr(*item, "tabindex").unwrap().to_owned()
            })
            .collect();
        assert_eq!(stops, ["0", "-1"]);
    }

    #[test]
    fn arrow_keys_move_focus_and_the_tab_stop_without_pressing() {
        let selected = Signal::new(String::new());
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["A", "B", "C"], Model::new(selected)),
                )
            },
            RecordingRenderer::new(),
        );
        let buttons = items(&m);
        let event = KeyEvent::new("ArrowRight");
        RecordingRenderer::fire_key_event(&m.renderer, buttons[0], &event);
        assert!(event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(buttons[1]));
        assert_eq!(m.renderer.borrow().attr(buttons[1], "tabindex"), Some("0"));
        assert_eq!(m.renderer.borrow().attr(buttons[0], "tabindex"), Some("-1"));
        assert_eq!(selected.get(), "", "arrows move focus but do not press");

        RecordingRenderer::fire_key(&m.renderer, buttons[1], "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), Some(buttons[0]));
        RecordingRenderer::fire_key(&m.renderer, buttons[0], "ArrowLeft");
        assert_eq!(
            m.renderer.borrow().focused(),
            Some(buttons[2]),
            "wraps to the last item"
        );
    }

    #[test]
    fn home_and_end_focus_the_first_and_last_items() {
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::multiple(
                        &["A", "B", "C"],
                        Model::new(Signal::new(Vec::new())),
                    ),
                )
            },
            RecordingRenderer::new(),
        );
        let buttons = items(&m);
        let end = KeyEvent::new("End");
        RecordingRenderer::fire_key_event(&m.renderer, buttons[0], &end);
        assert!(end.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(buttons[2]));
        RecordingRenderer::fire_key(&m.renderer, buttons[2], "Home");
        assert_eq!(m.renderer.borrow().focused(), Some(buttons[0]));
    }

    #[test]
    fn focusing_an_item_moves_the_tab_stop_to_it() {
        let selected = Signal::new(String::new());
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["A", "B"], Model::new(selected)),
                )
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(&m.renderer, items(&m)[1], "focus");
        assert_eq!(
            m.renderer.borrow().attr(items(&m)[1], "tabindex"),
            Some("0")
        );
        assert_eq!(
            m.renderer.borrow().attr(items(&m)[0], "tabindex"),
            Some("-1")
        );
    }

    #[test]
    fn unhandled_keys_are_not_prevented() {
        let selected = Signal::new(String::new());
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["A", "B"], Model::new(selected)),
                )
            },
            RecordingRenderer::new(),
        );
        let letter = KeyEvent::new("a");
        RecordingRenderer::fire_key_event(&m.renderer, items(&m)[0], &letter);
        assert!(!letter.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    #[test]
    fn vertical_group_moves_with_up_and_down_and_ignores_left_and_right() {
        let selected = Signal::new(String::new());
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["A", "B", "C"], Model::new(selected)).vertical(),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-orientation"),
            Some("vertical")
        );
        let right = KeyEvent::new("ArrowRight");
        RecordingRenderer::fire_key_event(&m.renderer, items(&m)[0], &right);
        assert!(!right.is_default_prevented());
        let down = KeyEvent::new("ArrowDown");
        RecordingRenderer::fire_key_event(&m.renderer, items(&m)[0], &down);
        assert!(down.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(items(&m)[1]));
    }

    #[test]
    fn wrap_adds_the_wrapping_class_to_the_group() {
        let m = mount(
            |r| {
                toggle_group(
                    r,
                    ToggleGroupProps::single(&["A"], Model::new(Signal::new(String::new()))).wrap(),
                )
            },
            RecordingRenderer::new(),
        );
        assert!(crate::util::has_class_attr(
            &m.renderer.borrow(),
            m.root,
            "penoos-toggle-group--wrap"
        ));
    }
}
