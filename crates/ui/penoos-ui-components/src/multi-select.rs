//! A multiple-selection listbox bound to a `Model<Vec<String>>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The listbox id. Its options derive their ids from it. |
//! | `label` | required | The visible label, which names the listbox (`aria-labelledby`). |
//! | `value` | required | A `Model<Vec<String>>`: the chosen labels, in the order they were chosen. |
//! | `options` | required | The labels. Each label is also the value. |
//! | `grouped` | none | Options under headings. Set with [`MultiSelectProps::grouped`] instead of `options`. |
//! | `disabled` | `false` | Reactive. Takes every option out of the tab order, sets `aria-disabled`, and ignores input. |
//!
//! Role: `listbox` with `aria-multiselectable="true"`. Each option is a `role="option"` with a
//! reactive `aria-selected`. A group is a `role="group"` named by its heading. The renderer reads
//! one value per form control, so a native `<select multiple>` cannot report its whole selection.
//! A listbox can.
//!
//! Chosen values appear as a chip list above the listbox, each with a remove button. "Select all"
//! and "Clear all" write the whole model.
//!
//! Focus follows the highlight (APG listbox pattern). One option is the tab stop, and it moves
//! as the user navigates. With an option focused: Arrow Down and Arrow Up move focus to the next
//! or previous option and stop at the ends; Home and End go to the first and last option; Space
//! and Enter choose or release the focused option. A letter moves focus to the next option that
//! starts with it (type-ahead), wrapping at the end. Handled keys are default-prevented. Focusing
//! an option by pointer or touch makes it the tab stop. A click toggles the option.

use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    KeyEvent, Model, Prop, Renderer, Shared, add_key_listener, add_listener, append_child, focus,
    for_each, set_class,
};

use crate::toggle_group::toggled;
use crate::util::{aria_bool, bind, bind_attr, el, html_bool, text_in};

/// One heading and the labels under it. An unnamed group has no heading.
type Group = (Option<String>, Vec<String>);

/// The props of [`multi_select`].
pub struct MultiSelectProps {
    id: String,
    label: String,
    value: Model<Vec<String>>,
    groups: Vec<Group>,
    disabled: Option<Prop<bool>>,
}

impl MultiSelectProps {
    /// Props for a listbox with `id`, a visible `label`, and a bound `value`.
    pub fn new(id: &str, label: &str, value: Model<Vec<String>>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            value,
            groups: Vec::new(),
            disabled: None,
        }
    }

    /// Sets the choices, in display order.
    #[must_use]
    pub fn options(mut self, options: &[&str]) -> Self {
        self.groups = vec![(None, options.iter().map(|o| (*o).to_owned()).collect())];
        self
    }

    /// Sets the choices under headings. Each `(heading, labels)` pair is one `role="group"`,
    /// named by its heading. Options keep their order across groups, and so do arrow keys.
    #[must_use]
    pub fn grouped(mut self, groups: &[(&str, &[&str])]) -> Self {
        self.groups = groups
            .iter()
            .map(|(heading, labels)| {
                (
                    Some((*heading).to_owned()),
                    labels.iter().map(|o| (*o).to_owned()).collect(),
                )
            })
            .collect();
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }
}

/// Builds a multiple-selection listbox.
pub fn multi_select<R: Renderer>(r: &Shared<R>, props: MultiSelectProps) -> R::Node {
    let MultiSelectProps {
        id,
        label,
        value,
        groups,
        disabled,
    } = props;
    let label_id = format!("{id}-label");
    let is_disabled = move || disabled.is_some_and(|d| d.get());
    let texts: Rc<Vec<String>> = Rc::new(
        groups
            .iter()
            .flat_map(|(_, labels)| labels.clone())
            .collect(),
    );
    let last = texts.len().saturating_sub(1);
    // The focused option, which is also the tab stop.
    let active: Signal<usize> = Signal::new(0);

    let wrapper = el(r, "div", &[("class", "penoos-multi-select")]);
    let label_node = el(r, "span", &[("id", &label_id), ("class", "penoos-label")]);
    text_in(r, &label_node, &label);

    let chips = el(r, "ul", &[("class", "penoos-multi-select__chips")]);
    for_each(
        r,
        &chips,
        move || {
            value
                .get()
                .into_iter()
                .enumerate()
                .collect::<Vec<(usize, String)>>()
        },
        |entry: &(usize, String)| entry.0,
        move |r, entry: &(usize, String)| {
            let chosen = &entry.1;
            let chip = el(r, "li", &[("class", "penoos-chip")]);
            text_in(r, &chip, chosen);
            let remove = el(
                r,
                "button",
                &[
                    ("type", "button"),
                    ("class", "penoos-chip__remove"),
                    ("aria-label", &format!("Remove {chosen}")),
                ],
            );
            text_in(r, &remove, "×");
            bind_attr(r, &remove, "disabled", move || html_bool(is_disabled()));
            let own = chosen.clone();
            add_listener(
                r,
                &remove,
                "click",
                Box::new(move || {
                    if !is_disabled() {
                        value.set(value.get().into_iter().filter(|c| *c != own).collect());
                    }
                }),
            );
            append_child(r, &chip, &remove);
            chip
        },
    );

    let actions = el(r, "div", &[("class", "penoos-multi-select__actions")]);
    let all = Rc::clone(&texts);
    for (name, chosen) in [("Select all", Some(all)), ("Clear all", None)] {
        let button = el(
            r,
            "button",
            &[("type", "button"), ("class", "penoos-multi-select__action")],
        );
        text_in(r, &button, name);
        bind_attr(r, &button, "disabled", move || html_bool(is_disabled()));
        add_listener(
            r,
            &button,
            "click",
            Box::new(move || {
                if !is_disabled() {
                    value.set(chosen.as_ref().map_or_else(Vec::new, |all| all.to_vec()));
                }
            }),
        );
        append_child(r, &actions, &button);
    }

    let list = el(
        r,
        "ul",
        &[
            ("id", &id),
            ("role", "listbox"),
            ("aria-multiselectable", "true"),
            ("aria-labelledby", &label_id),
            ("class", "penoos-listbox"),
        ],
    );
    bind_attr(r, &list, "aria-disabled", move || aria_bool(is_disabled()));

    let items: Rc<Vec<R::Node>> = Rc::new(
        (0..texts.len())
            .map(|index| {
                el(
                    r,
                    "li",
                    &[
                        ("role", "option"),
                        ("id", &option_id(&id, index)),
                        ("class", "penoos-option"),
                    ],
                )
            })
            .collect(),
    );

    for (index, text) in texts.iter().enumerate() {
        let item = items[index].clone();
        text_in(r, &item, text);

        let own = text.clone();
        bind_attr(r, &item, "aria-selected", move || {
            Some(
                if value.with(|chosen| chosen.contains(&own)) {
                    "true"
                } else {
                    "false"
                }
                .to_owned(),
            )
        });
        bind_attr(r, &item, "tabindex", move || {
            Some(
                if !is_disabled() && active.get() == index {
                    "0"
                } else {
                    "-1"
                }
                .to_owned(),
            )
        });
        bind(r, &item, move |r, node| {
            set_class(r, node, "is-active", active.get() == index);
        });

        let own = text.clone();
        add_listener(
            r,
            &item,
            "click",
            Box::new(move || {
                if !is_disabled() {
                    value.set(toggled(value.get(), &own));
                    active.set(index);
                }
            }),
        );
        add_listener(r, &item, "focus", Box::new(move || active.set(index)));

        let key_items = Rc::clone(&items);
        let key_texts = Rc::clone(&texts);
        let key_r = Rc::clone(r);
        add_key_listener(r, &item, move |event: &KeyEvent| {
            if is_disabled() || event.alt || event.ctrl || event.meta {
                return;
            }
            if matches!(event.key.as_str(), " " | "Enter") {
                event.prevent_default();
                value.set(toggled(value.get(), &key_texts[index]));
                return;
            }
            let target = move_to(&event.key, index, last)
                .or_else(|| type_ahead(&key_texts, &event.key, index));
            if let Some(target) = target {
                event.prevent_default();
                active.set(target);
                focus(&key_r, &key_items[target]);
            }
        });
    }

    let mut flat = 0;
    for (group_index, (heading, labels)) in groups.iter().enumerate() {
        let host = match heading {
            Some(name) => {
                let heading_id = format!("{id}-group-{group_index}");
                let group = el(
                    r,
                    "li",
                    &[
                        ("role", "group"),
                        ("aria-labelledby", &heading_id),
                        ("class", "penoos-option-group"),
                    ],
                );
                let title = el(
                    r,
                    "span",
                    &[("id", &heading_id), ("class", "penoos-option-group__label")],
                );
                text_in(r, &title, name);
                append_child(r, &group, &title);
                let sub = el(r, "ul", &[("role", "presentation")]);
                append_child(r, &group, &sub);
                append_child(r, &list, &group);
                sub
            }
            None => list.clone(),
        };
        for _ in labels {
            append_child(r, &host, &items[flat]);
            flat += 1;
        }
    }

    append_child(r, &wrapper, &label_node);
    append_child(r, &wrapper, &chips);
    append_child(r, &wrapper, &actions);
    append_child(r, &wrapper, &list);
    wrapper
}

/// The option to focus after `key`, clamped to the ends (no wrap), or `None` for other keys.
fn move_to(key: &str, current: usize, last: usize) -> Option<usize> {
    match key {
        "ArrowDown" => Some((current + 1).min(last)),
        "ArrowUp" => Some(current.saturating_sub(1)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

/// The next option after `current` (wrapping) whose label starts with the typed letter, ignoring
/// case. Keys that are not a single letter match nothing.
fn type_ahead(texts: &[String], key: &str, current: usize) -> Option<usize> {
    let mut chars = key.chars();
    let (Some(letter), None) = (chars.next(), chars.next()) else {
        return None;
    };
    if !letter.is_alphabetic() {
        return None;
    }
    let letter = letter.to_lowercase().next()?;
    let count = texts.len();
    (1..=count).map(|step| (current + step) % count).find(|&i| {
        texts[i]
            .chars()
            .next()
            .and_then(|c| c.to_lowercase().next())
            == Some(letter)
    })
}

fn option_id(list_id: &str, index: usize) -> String {
    format!("{list_id}-option-{index}")
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{KeyEvent, Model, Mounted, mount};

    use super::{MultiSelectProps, multi_select};

    type Harness = Mounted<RecordingRenderer>;

    fn listbox(m: &Harness) -> RecordedNode {
        let r = m.renderer.borrow();
        *r.children(m.root)
            .iter()
            .find(|n| r.attr(**n, "role") == Some("listbox"))
            .expect("a listbox child")
    }

    fn options(m: &Harness) -> Vec<RecordedNode> {
        let list = listbox(m);
        m.renderer.borrow().children(list).to_vec()
    }

    fn selected(m: &Harness) -> Vec<String> {
        let r = m.renderer.borrow();
        options(m)
            .iter()
            .filter(|n| r.attr(**n, "aria-selected") == Some("true"))
            .map(|n| r.text(r.children(*n)[0]).unwrap().to_owned())
            .collect()
    }

    fn harness(value: Signal<Vec<String>>, disabled: Option<Signal<bool>>) -> Harness {
        mount(
            move |r| {
                let mut props = MultiSelectProps::new("tags", "Tags", Model::new(value))
                    .options(&["Rust", "UI", "Web"]);
                if let Some(d) = disabled {
                    props = props.disabled(d);
                }
                multi_select(r, props)
            },
            RecordingRenderer::new(),
        )
    }

    fn focused_index(m: &Harness) -> Option<usize> {
        let focused = m.renderer.borrow().focused()?;
        options(m).iter().position(|n| *n == focused)
    }

    #[test]
    fn the_listbox_is_multiselectable_and_named_by_its_label() {
        let m = harness(Signal::new(Vec::new()), None);
        let list = listbox(&m);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(list, "role"), Some("listbox"));
        assert_eq!(r.attr(list, "aria-multiselectable"), Some("true"));
        assert_eq!(r.attr(list, "aria-labelledby"), Some("tags-label"));
        assert_eq!(
            r.attr(list, "tabindex"),
            None,
            "options, not the listbox, take focus"
        );
        assert_eq!(r.text(r.children(r.children(m.root)[0])[0]), Some("Tags"));
        drop(r);
        assert_eq!(options(&m).len(), 3);
    }

    #[test]
    fn only_the_highlighted_option_is_in_the_tab_order() {
        let m = harness(Signal::new(Vec::new()), None);
        let tab_stops: Vec<_> = {
            let r = m.renderer.borrow();
            options(&m)
                .iter()
                .map(|n| r.attr(*n, "tabindex").unwrap().to_owned())
                .collect()
        };
        assert_eq!(tab_stops, ["0", "-1", "-1"]);

        RecordingRenderer::fire(&m.renderer, options(&m)[2], "focus");
        assert_eq!(
            m.renderer.borrow().attr(options(&m)[2], "tabindex"),
            Some("0")
        );
        assert_eq!(
            m.renderer.borrow().attr(options(&m)[0], "tabindex"),
            Some("-1")
        );
    }

    #[test]
    fn selected_options_mirror_the_model_and_follow_it_from_outside() {
        let value = Signal::new(vec!["UI".to_owned()]);
        let m = harness(value, None);
        assert_eq!(selected(&m), ["UI"]);
        value.set(vec!["Rust".to_owned(), "Web".to_owned()]);
        assert_eq!(selected(&m), ["Rust", "Web"]);
    }

    #[test]
    fn clicking_an_option_toggles_it_and_keeps_the_order_chosen() {
        let value = Signal::new(Vec::<String>::new());
        let m = harness(value, None);
        RecordingRenderer::fire(&m.renderer, options(&m)[2], "click");
        RecordingRenderer::fire(&m.renderer, options(&m)[0], "click");
        assert_eq!(value.get(), ["Web", "Rust"]);
        RecordingRenderer::fire(&m.renderer, options(&m)[2], "click");
        assert_eq!(value.get(), ["Rust"]);
    }

    #[test]
    fn arrow_keys_move_focus_and_stop_at_the_ends() {
        let m = harness(Signal::new(Vec::new()), None);
        let first = options(&m)[0];
        RecordingRenderer::fire(&m.renderer, first, "focus");

        let up = KeyEvent::new("ArrowUp");
        RecordingRenderer::fire_key_event(&m.renderer, first, &up);
        assert!(up.is_default_prevented());
        assert_eq!(focused_index(&m), Some(0), "the first option stays put");

        RecordingRenderer::fire_key(&m.renderer, first, "ArrowDown");
        assert_eq!(focused_index(&m), Some(1));
        RecordingRenderer::fire_key(&m.renderer, options(&m)[1], "ArrowDown");
        RecordingRenderer::fire_key(&m.renderer, options(&m)[2], "ArrowDown");
        assert_eq!(focused_index(&m), Some(2), "the last option stays put");
    }

    #[test]
    fn home_and_end_focus_the_first_and_last_option() {
        let m = harness(Signal::new(Vec::new()), None);
        let first = options(&m)[0];
        let end = KeyEvent::new("End");
        RecordingRenderer::fire_key_event(&m.renderer, first, &end);
        assert!(end.is_default_prevented());
        assert_eq!(focused_index(&m), Some(2));
        RecordingRenderer::fire_key(&m.renderer, options(&m)[2], "Home");
        assert_eq!(focused_index(&m), Some(0));
    }

    #[test]
    fn space_and_enter_toggle_the_focused_option() {
        let value = Signal::new(Vec::<String>::new());
        let m = harness(value, None);
        let second = options(&m)[1];
        RecordingRenderer::fire(&m.renderer, second, "focus");

        let space = KeyEvent::new(" ");
        RecordingRenderer::fire_key_event(&m.renderer, second, &space);
        assert!(space.is_default_prevented());
        assert_eq!(value.get(), ["UI"]);

        let enter = KeyEvent::new("Enter");
        RecordingRenderer::fire_key_event(&m.renderer, second, &enter);
        assert!(enter.is_default_prevented());
        assert_eq!(value.get(), Vec::<String>::new());
    }

    #[test]
    fn disabled_removes_the_tab_stops_and_ignores_input() {
        let value = Signal::new(Vec::<String>::new());
        let disabled = Signal::new(true);
        let m = harness(value, Some(disabled));
        let first = options(&m)[0];
        assert_eq!(
            m.renderer.borrow().attr(listbox(&m), "aria-disabled"),
            Some("true")
        );
        assert_eq!(m.renderer.borrow().attr(first, "tabindex"), Some("-1"));

        RecordingRenderer::fire_key(&m.renderer, first, "ArrowDown");
        RecordingRenderer::fire_key(&m.renderer, first, " ");
        RecordingRenderer::fire(&m.renderer, first, "click");
        assert_eq!(value.get(), Vec::<String>::new());
        assert_eq!(m.renderer.borrow().focused(), None);

        disabled.set(false);
        assert_eq!(m.renderer.borrow().attr(first, "tabindex"), Some("0"));
        RecordingRenderer::fire(&m.renderer, first, "click");
        assert_eq!(value.get(), ["Rust"]);
    }

    #[test]
    fn unrelated_keys_are_not_prevented_and_do_not_move_focus() {
        let m = harness(Signal::new(Vec::new()), None);
        let first = options(&m)[0];
        let letter = KeyEvent::new("a");
        RecordingRenderer::fire_key_event(&m.renderer, first, &letter);
        assert!(!letter.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    fn grouped_harness(value: Signal<Vec<String>>) -> Harness {
        mount(
            move |r| {
                let props = MultiSelectProps::new("tags", "Tags", Model::new(value)).grouped(&[
                    ("Languages", &["Rust", "Go"][..]),
                    ("Tools", &["Cargo"][..]),
                ]);
                multi_select(r, props)
            },
            RecordingRenderer::new(),
        )
    }

    fn grouped_options(m: &Harness) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        let mut found = Vec::new();
        for group in r.children(listbox_of(&r, m.root)) {
            for sub in r.children(*group) {
                if r.tag(*sub) == Some("ul") {
                    found.extend_from_slice(r.children(*sub));
                }
            }
        }
        found
    }

    fn listbox_of(r: &RecordingRenderer, root: RecordedNode) -> RecordedNode {
        *r.children(root)
            .iter()
            .find(|n| r.attr(**n, "role") == Some("listbox"))
            .expect("a listbox child")
    }

    #[test]
    fn grouped_options_sit_under_groups_named_by_their_headings() {
        let m = grouped_harness(Signal::new(Vec::new()));
        let list = listbox(&m);
        let r = m.renderer.borrow();
        let groups = r.children(list).to_vec();
        assert_eq!(groups.len(), 2);
        assert_eq!(r.attr(groups[0], "role"), Some("group"));
        let heading_id = r.attr(groups[0], "aria-labelledby").unwrap().to_owned();
        let heading = r.children(groups[0])[0];
        assert_eq!(r.attr(heading, "id"), Some(heading_id.as_str()));
        assert_eq!(r.text(r.children(heading)[0]), Some("Languages"));
        drop(r);
        assert_eq!(grouped_options(&m).len(), 3);
    }

    #[test]
    fn arrow_keys_cross_group_boundaries() {
        let m = grouped_harness(Signal::new(Vec::new()));
        RecordingRenderer::fire_key(&m.renderer, grouped_options(&m)[1], "ArrowDown");
        let focused = m.renderer.borrow().focused();
        assert_eq!(focused, Some(grouped_options(&m)[2]));
    }

    #[test]
    fn chosen_values_are_listed_as_chips_that_remove_them() {
        let value = Signal::new(vec!["Rust".to_owned(), "Web".to_owned()]);
        let m = harness(value, None);
        let chips = m.renderer.borrow().children(m.root)[1];
        let chip_items: Vec<RecordedNode> = {
            let r = m.renderer.borrow();
            r.children(chips)
                .iter()
                .copied()
                .filter(|n| r.tag(*n) == Some("li"))
                .collect()
        };
        assert_eq!(chip_items.len(), 2);
        let remove_web = m.renderer.borrow().children(chip_items[1])[1];
        assert_eq!(
            m.renderer.borrow().attr(remove_web, "aria-label"),
            Some("Remove Web")
        );
        RecordingRenderer::fire(&m.renderer, remove_web, "click");
        assert_eq!(value.get(), ["Rust"]);
    }

    #[test]
    fn select_all_and_clear_all_write_the_whole_model() {
        let value = Signal::new(Vec::<String>::new());
        let m = harness(value, None);
        let actions = m.renderer.borrow().children(m.root)[2];
        let buttons = m.renderer.borrow().children(actions).to_vec();
        assert_eq!(
            m.renderer
                .borrow()
                .text(m.renderer.borrow().children(buttons[0])[0]),
            Some("Select all")
        );
        RecordingRenderer::fire(&m.renderer, buttons[0], "click");
        assert_eq!(value.get(), ["Rust", "UI", "Web"]);
        RecordingRenderer::fire(&m.renderer, buttons[1], "click");
        assert!(value.get().is_empty());
    }

    #[test]
    fn a_letter_moves_focus_to_the_next_option_that_starts_with_it() {
        let m = harness(Signal::new(Vec::new()), None);
        let first = options(&m)[0];
        RecordingRenderer::fire(&m.renderer, first, "focus");
        let key = KeyEvent::new("w");
        RecordingRenderer::fire_key_event(&m.renderer, first, &key);
        assert!(key.is_default_prevented());
        assert_eq!(focused_index(&m), Some(2));
        RecordingRenderer::fire_key(&m.renderer, options(&m)[2], "r");
        assert_eq!(focused_index(&m), Some(0), "wraps around to Rust");
    }
}
