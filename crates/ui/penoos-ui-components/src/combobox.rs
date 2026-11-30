//! A filterable combobox: a text input with a listbox of suggestions.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The input's id. The listbox and options derive their ids from it. |
//! | `label` | required | A visible `<label>`, which is the accessible name. |
//! | `value` | required | A `Model<String>`: typing writes it, and choosing an option or writing it updates the input. |
//! | `options` | required | The suggestions, in display order. |
//! | `placeholder` | none | Shown while the input is empty. Never a replacement for the label. |
//! | `disabled` | `false` | Reactive. Disables the input and ignores keys and clicks. |
//!
//! Filtering: the suggestions that contain the typed text (case-insensitive) are shown. Typing
//! opens the listbox. Hidden options keep their place, so the ids stay stable.
//!
//! Keyboard, with focus in the input (the ARIA 1.2 combobox pattern):
//! - Arrow Down and Arrow Up open the listbox, or move the highlight through the shown options,
//!   wrapping at both ends. The highlight is exposed through `aria-activedescendant`.
//! - Enter chooses the highlighted option. With no highlight it does nothing.
//! - Escape closes the listbox and keeps the text.
//!
//! Pointer: pressing an option chooses it. The press is prevented from moving focus, so the
//! input keeps focus. Leaving the input closes the listbox.
//!
//! Accessibility: `role="combobox"` on the input, with `aria-expanded`, `aria-controls`,
//! `aria-autocomplete="list"`, and `aria-activedescendant`. The listbox is `hidden` while
//! closed or when nothing matches.

use std::rc::Rc;

use penoos_reactive::Signal;
use penoos_view::{
    add_key_listener, add_listener, add_listener_with, append_child, bind_model, set_attribute,
    KeyEvent, ListenerOptions, Model, Prop, Renderer, Shared,
};

use crate::util::{bind, bind_attr, el, html_bool, text_in};

/// The props of [`combobox`].
pub struct ComboboxProps {
    id: String,
    label: String,
    value: Model<String>,
    options: Vec<String>,
    placeholder: Option<String>,
    disabled: Option<Prop<bool>>,
}

impl ComboboxProps {
    /// Props for a combobox with `id`, a visible `label`, and a bound `value`.
    pub fn new(id: &str, label: &str, value: Model<String>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            value,
            options: Vec::new(),
            placeholder: None,
            disabled: None,
        }
    }

    /// Sets the suggestions, in display order.
    #[must_use]
    pub fn options(mut self, options: &[&str]) -> Self {
        self.options = options.iter().map(|o| (*o).to_owned()).collect();
        self
    }

    /// Sets the placeholder text.
    #[must_use]
    pub fn placeholder(mut self, text: &str) -> Self {
        self.placeholder = Some(text.to_owned());
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }
}

/// Builds a combobox. The returned wrapper holds the label, the input, and the listbox.
pub fn combobox<R: Renderer>(r: &Shared<R>, props: ComboboxProps) -> R::Node {
    let ComboboxProps {
        id,
        label,
        value,
        options,
        placeholder,
        disabled,
    } = props;
    let label_id = format!("{id}-label");
    let listbox_id = format!("{id}-listbox");
    let is_disabled = move || disabled.is_some_and(|d| d.get());
    let open: Signal<bool> = Signal::new(false);
    let active: Signal<Option<usize>> = Signal::new(None);
    let texts: Rc<Vec<String>> = Rc::new(options);

    let wrapper = el(r, "div", &[("class", "penoos-combobox")]);
    let label_node = el(
        r,
        "label",
        &[("id", &label_id), ("for", &id), ("class", "penoos-label")],
    );
    text_in(r, &label_node, &label);
    let input = el(
        r,
        "input",
        &[
            ("id", &id),
            ("type", "text"),
            ("role", "combobox"),
            ("class", "penoos-input"),
            ("autocomplete", "off"),
            ("aria-autocomplete", "list"),
            ("aria-controls", &listbox_id),
        ],
    );
    if let Some(text) = &placeholder {
        set_attribute(r, &input, "placeholder", text);
    }
    let list = el(
        r,
        "ul",
        &[
            ("id", &listbox_id),
            ("role", "listbox"),
            ("class", "penoos-listbox"),
            ("aria-labelledby", &label_id),
        ],
    );

    let shown_texts = Rc::clone(&texts);
    let is_expanded = move || open.get() && !visible(&shown_texts, &value.get()).is_empty();
    let expanded = Rc::new(is_expanded);

    bind_model(r, &input, value);
    bind_attr(r, &input, "disabled", move || html_bool(is_disabled()));
    let expanded_flag = Rc::clone(&expanded);
    bind_attr(r, &input, "aria-expanded", move || {
        Some(if expanded_flag() { "true" } else { "false" }.to_owned())
    });
    let (activedescendant_texts, activedescendant_id) = (Rc::clone(&texts), id.clone());
    let activedescendant_expanded = Rc::clone(&expanded);
    bind_attr(r, &input, "aria-activedescendant", move || {
        if !activedescendant_expanded() {
            return None;
        }
        let shown = visible(&activedescendant_texts, &value.get());
        active
            .get()
            .filter(|i| shown.contains(i))
            .map(|i| option_id(&activedescendant_id, i))
    });
    let list_expanded = Rc::clone(&expanded);
    bind_attr(r, &list, "hidden", move || html_bool(!list_expanded()));

    add_listener(
        r,
        &input,
        "input",
        Box::new(move || {
            open.set(true);
            active.set(None);
        }),
    );
    add_listener(
        r,
        &input,
        "blur",
        Box::new(move || {
            open.set(false);
            active.set(None);
        }),
    );

    for (index, text) in texts.iter().enumerate() {
        let item = el(
            r,
            "li",
            &[
                ("role", "option"),
                ("id", &option_id(&id, index)),
                ("class", "penoos-option"),
            ],
        );
        text_in(r, &item, text);

        let own = text.clone();
        bind_attr(r, &item, "hidden", move || {
            html_bool(!matches(&own, &value.get()))
        });
        bind_attr(r, &item, "aria-selected", move || {
            Some(
                if active.get() == Some(index) {
                    "true"
                } else {
                    "false"
                }
                .to_owned(),
            )
        });
        bind(r, &item, move |r, node| {
            penoos_view::set_class(r, node, "is-active", active.get() == Some(index));
        });

        let own = text.clone();
        add_listener_with(
            r,
            &item,
            "mousedown",
            Box::new(move || {
                if !is_disabled() {
                    accept(value, open, active, &own);
                }
            }),
            ListenerOptions {
                prevent_default: true,
                ..ListenerOptions::default()
            },
        );
        append_child(r, &list, &item);
    }

    let key_texts = Rc::clone(&texts);
    add_key_listener(r, &input, move |event: &KeyEvent| {
        if is_disabled() {
            return;
        }
        match event.key.as_str() {
            "ArrowDown" | "ArrowUp" => {
                event.prevent_default();
                let forward = event.key == "ArrowDown";
                let shown = visible(&key_texts, &value.get());
                if open.get() {
                    active.set(step(&shown, active.get(), forward));
                } else {
                    open.set(true);
                    active.set(step(&shown, None, forward));
                }
            }
            "Enter" => {
                if let Some(text) = active.get().and_then(|i| key_texts.get(i)) {
                    if open.get() {
                        // Stops the Enter from submitting the surrounding form.
                        event.prevent_default();
                        accept(value, open, active, text);
                    }
                }
            }
            "Escape" => {
                // Only an open list is dismissed, so Escape keeps its meaning elsewhere otherwise.
                if open.get() {
                    event.prevent_default();
                    open.set(false);
                    active.set(None);
                }
            }
            _ => {}
        }
    });

    append_child(r, &wrapper, &label_node);
    append_child(r, &wrapper, &input);
    append_child(r, &wrapper, &list);
    wrapper
}

/// Chooses `text`, puts it in the input, and closes the listbox.
fn accept(value: Model<String>, open: Signal<bool>, active: Signal<Option<usize>>, text: &str) {
    value.set(text.to_owned());
    open.set(false);
    active.set(None);
}

/// Whether `option` contains the typed `query`, ignoring case. An empty query matches everything.
fn matches(option: &str, query: &str) -> bool {
    option.to_lowercase().contains(&query.to_lowercase())
}

/// The indices of the options that match `query`.
fn visible(texts: &[String], query: &str) -> Vec<usize> {
    texts
        .iter()
        .enumerate()
        .filter(|(_, text)| matches(text, query))
        .map(|(index, _)| index)
        .collect()
}

/// The next shown option after `current` in the given direction, wrapping at both ends. From no
/// highlight, forward starts at the first option and backward at the last.
fn step(shown: &[usize], current: Option<usize>, forward: bool) -> Option<usize> {
    if shown.is_empty() {
        return None;
    }
    let last = shown.len() - 1;
    let position = current.and_then(|c| shown.iter().position(|s| *s == c));
    let next = match (position, forward) {
        (None, true) => 0,
        (None, false) => last,
        (Some(p), true) => {
            if p == last {
                0
            } else {
                p + 1
            }
        }
        (Some(p), false) => {
            if p == 0 {
                last
            } else {
                p - 1
            }
        }
    };
    Some(shown[next])
}

fn option_id(input_id: &str, index: usize) -> String {
    format!("{input_id}-option-{index}")
}

#[cfg(test)]
mod tests {
    use penoos_reactive::Signal;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, set_attribute, KeyEvent, Model, Mounted};

    use super::{combobox, step, ComboboxProps};

    type Harness = Mounted<RecordingRenderer>;

    const FRUITS: &[&str] = &["Rust", "UI", "Ruby"];

    fn harness(value: Signal<String>) -> Harness {
        mount(
            move |r| {
                combobox(
                    r,
                    ComboboxProps::new("lang", "Language", Model::new(value)).options(FRUITS),
                )
            },
            RecordingRenderer::new(),
        )
    }

    fn input(m: &Harness) -> RecordedNode {
        m.renderer.borrow().children(m.root)[1]
    }

    fn listbox(m: &Harness) -> RecordedNode {
        m.renderer.borrow().children(m.root)[2]
    }

    fn options(m: &Harness) -> Vec<RecordedNode> {
        let list = listbox(m);
        m.renderer.borrow().children(list).to_vec()
    }

    fn type_text(m: &Harness, text: &str) {
        set_attribute(&m.renderer, &input(m), "value", text);
        RecordingRenderer::fire(&m.renderer, input(m), "input");
    }

    fn highlighted(m: &Harness) -> Option<String> {
        let r = m.renderer.borrow();
        r.attr(input(m), "aria-activedescendant").map(str::to_owned)
    }

    fn is_hidden(m: &Harness, option: usize) -> bool {
        m.renderer
            .borrow()
            .attr(options(m)[option], "hidden")
            .is_some()
    }

    #[test]
    fn the_input_is_a_combobox_that_controls_its_listbox() {
        let m = harness(Signal::new(String::new()));
        let r = m.renderer.borrow();
        let input = r.children(m.root)[1];
        assert_eq!(r.attr(input, "role"), Some("combobox"));
        assert_eq!(r.attr(input, "aria-autocomplete"), Some("list"));
        assert_eq!(r.attr(input, "aria-controls"), Some("lang-listbox"));
        let list = r.children(m.root)[2];
        assert_eq!(r.attr(list, "role"), Some("listbox"));
        assert_eq!(r.attr(list, "id"), Some("lang-listbox"));
        drop(r);
        assert_eq!(options(&m).len(), 3);
    }

    #[test]
    fn it_starts_closed_with_the_listbox_hidden() {
        let m = harness(Signal::new(String::new()));
        assert_eq!(
            m.renderer.borrow().attr(input(&m), "aria-expanded"),
            Some("false")
        );
        assert_eq!(m.renderer.borrow().attr(listbox(&m), "hidden"), Some(""));
        assert_eq!(highlighted(&m), None);
    }

    #[test]
    fn typing_filters_the_options_and_opens_the_listbox() {
        let value = Signal::new(String::new());
        let m = harness(value);
        type_text(&m, "ru");
        assert_eq!(value.get(), "ru");
        assert_eq!(
            m.renderer.borrow().attr(input(&m), "aria-expanded"),
            Some("true")
        );
        assert_eq!(m.renderer.borrow().attr(listbox(&m), "hidden"), None);
        assert!(!is_hidden(&m, 0));
        assert!(is_hidden(&m, 1), "UI does not contain ru");
        assert!(!is_hidden(&m, 2));
    }

    #[test]
    fn a_query_with_no_match_keeps_the_listbox_collapsed() {
        let m = harness(Signal::new(String::new()));
        type_text(&m, "zzz");
        assert_eq!(
            m.renderer.borrow().attr(input(&m), "aria-expanded"),
            Some("false")
        );
        assert_eq!(m.renderer.borrow().attr(listbox(&m), "hidden"), Some(""));
    }

    #[test]
    fn arrow_down_opens_and_highlights_the_first_option_then_wraps() {
        let m = harness(Signal::new(String::new()));
        let field = input(&m);
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        assert_eq!(
            m.renderer.borrow().attr(field, "aria-expanded"),
            Some("true")
        );
        assert_eq!(highlighted(&m).as_deref(), Some("lang-option-0"));
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        assert_eq!(highlighted(&m).as_deref(), Some("lang-option-2"));
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        assert_eq!(highlighted(&m).as_deref(), Some("lang-option-0"));
    }

    #[test]
    fn arrow_up_from_the_first_option_wraps_to_the_last() {
        let m = harness(Signal::new(String::new()));
        let field = input(&m);
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowUp");
        assert_eq!(highlighted(&m).as_deref(), Some("lang-option-2"));
    }

    #[test]
    fn arrows_skip_options_that_the_filter_hides() {
        let m = harness(Signal::new(String::new()));
        type_text(&m, "ru");
        let field = input(&m);
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        assert_eq!(highlighted(&m).as_deref(), Some("lang-option-0"));
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        assert_eq!(highlighted(&m).as_deref(), Some("lang-option-2"));
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        assert_eq!(highlighted(&m).as_deref(), Some("lang-option-0"));
    }

    #[test]
    fn enter_chooses_the_highlighted_option_and_closes() {
        let value = Signal::new(String::new());
        let m = harness(value);
        let field = input(&m);
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        RecordingRenderer::fire_key(&m.renderer, field, "ArrowDown");
        let enter = KeyEvent::new("Enter");
        RecordingRenderer::fire_key_event(&m.renderer, field, &enter);
        assert!(
            enter.is_default_prevented(),
            "Enter must not submit the form"
        );
        assert_eq!(value.get(), "UI");
        assert_eq!(
            m.renderer.borrow().attr(field, "aria-expanded"),
            Some("false")
        );
        assert_eq!(highlighted(&m), None);
    }

    #[test]
    fn enter_without_a_highlight_leaves_the_text_alone() {
        let value = Signal::new("Ru".to_owned());
        let m = harness(value);
        RecordingRenderer::fire_key(&m.renderer, input(&m), "Enter");
        assert_eq!(value.get(), "Ru");
    }

    #[test]
    fn escape_closes_the_listbox_and_keeps_the_text() {
        let value = Signal::new(String::new());
        let m = harness(value);
        type_text(&m, "R");
        RecordingRenderer::fire_key(&m.renderer, input(&m), "ArrowDown");
        RecordingRenderer::fire_key(&m.renderer, input(&m), "Escape");
        assert_eq!(
            m.renderer.borrow().attr(input(&m), "aria-expanded"),
            Some("false")
        );
        assert_eq!(highlighted(&m), None);
        assert_eq!(value.get(), "R");
    }

    #[test]
    fn pressing_an_option_chooses_it() {
        let value = Signal::new(String::new());
        let m = harness(value);
        type_text(&m, "r");
        RecordingRenderer::fire(&m.renderer, options(&m)[2], "mousedown");
        assert_eq!(value.get(), "Ruby");
        assert_eq!(
            m.renderer.borrow().attr(input(&m), "aria-expanded"),
            Some("false")
        );
    }

    #[test]
    fn leaving_the_input_closes_the_listbox() {
        let m = harness(Signal::new(String::new()));
        RecordingRenderer::fire_key(&m.renderer, input(&m), "ArrowDown");
        RecordingRenderer::fire(&m.renderer, input(&m), "blur");
        assert_eq!(
            m.renderer.borrow().attr(input(&m), "aria-expanded"),
            Some("false")
        );
    }

    #[test]
    fn the_model_drives_the_input_value_from_outside() {
        let value = Signal::new(String::new());
        let m = harness(value);
        value.set("Ruby".to_owned());
        assert_eq!(m.renderer.borrow().attr(input(&m), "value"), Some("Ruby"));
    }

    #[test]
    fn disabled_ignores_keys_and_presses() {
        let value = Signal::new(String::new());
        let disabled = Signal::new(true);
        let m = mount(
            move |r| {
                combobox(
                    r,
                    ComboboxProps::new("lang", "Language", Model::new(value))
                        .options(FRUITS)
                        .disabled(disabled),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(input(&m), "disabled"), Some(""));
        RecordingRenderer::fire_key(&m.renderer, input(&m), "ArrowDown");
        RecordingRenderer::fire(&m.renderer, options(&m)[0], "mousedown");
        assert_eq!(
            m.renderer.borrow().attr(input(&m), "aria-expanded"),
            Some("false")
        );
        assert_eq!(value.get(), "");
    }

    #[test]
    fn handled_keys_prevent_their_default_and_others_do_not() {
        let value = Signal::new(String::new());
        let m = harness(value);
        let field = input(&m);
        let down = KeyEvent::new("ArrowDown");
        RecordingRenderer::fire_key_event(&m.renderer, field, &down);
        assert!(down.is_default_prevented());

        let escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, field, &escape);
        assert!(escape.is_default_prevented());

        let closed_escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, field, &closed_escape);
        assert!(
            !closed_escape.is_default_prevented(),
            "a closed list leaves Escape alone"
        );

        let letter = KeyEvent::new("a");
        RecordingRenderer::fire_key_event(&m.renderer, field, &letter);
        assert!(!letter.is_default_prevented());
    }

    #[test]
    fn step_wraps_and_starts_from_the_right_end() {
        assert_eq!(step(&[], None, true), None);
        assert_eq!(step(&[1, 3], None, false), Some(3));
        assert_eq!(step(&[1, 3], Some(3), true), Some(1));
        assert_eq!(
            step(&[1, 3], Some(0), true),
            Some(1),
            "a hidden highlight restarts"
        );
    }
}
