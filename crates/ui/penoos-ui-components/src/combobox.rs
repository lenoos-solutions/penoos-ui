//! A filterable combobox: a text input with a listbox of suggestions.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The input's id. The listbox and options derive their ids from it. |
//! | `label` | required | A visible `<label>`, which is the accessible name. |
//! | `value` | required | A `Model<String>`: typing writes it, and choosing an option or writing it updates the input. |
//! | `options` | required | The suggestions, in display order. |
//! | `options_signal` | none | A `Signal<Vec<String>>` the host sets. It replaces `options` and is the list that suggestions write into. |
//! | `filter` | case-insensitive substring | `fn(option, query) -> bool`, which replaces the built-in match. |
//! | `suggest` | none | `fn(query) -> Option<Vec<String>>`, called on each input. `Some` is the list now; `None` means the list comes later through `options_signal`. |
//! | `loading` | none | A `Signal<bool>`. The component sets it while `suggest` is pending, and the host clears it when the list arrives. A status text and `aria-busy` show it. |
//! | `placeholder` | none | Shown while the input is empty. Never a replacement for the label. |
//! | `disabled` | `false` | Reactive. Disables the input and ignores keys and clicks. |
//!
//! Filtering: the suggestions that match the typed text are shown. The default match is a
//! case-insensitive substring; [`ComboboxProps::filter`] replaces it, for fuzzy or prefix
//! matching. Typing opens the listbox. Hidden options keep their place, so the ids stay stable.
//! For several values at once, use [`multi_select`](crate::multi_select).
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
//! closed or when nothing matches, and `aria-busy` while a suggestion is loading.

use std::rc::Rc;

use penoos_reactive::Signal;
use penoos_view::{
    add_key_listener, add_listener, add_listener_with, append_child, bind_model, for_each,
    set_attribute, KeyEvent, ListenerOptions, Model, Prop, Renderer, Shared,
};

use crate::util::{aria_bool, bind, bind_attr, el, html_bool, text_in};

/// Decides whether an option matches the typed query: `(option, query)`.
type Filter = Rc<dyn Fn(&str, &str) -> bool>;

/// Suggests options for a query. `None` means the list is not ready yet.
type Suggest = Rc<dyn Fn(&str) -> Option<Vec<String>>>;

/// The props of [`combobox`].
pub struct ComboboxProps {
    id: String,
    label: String,
    value: Model<String>,
    options: Vec<String>,
    options_signal: Option<Signal<Vec<String>>>,
    filter: Option<Filter>,
    suggest: Option<Suggest>,
    loading: Option<Signal<bool>>,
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
            options_signal: None,
            filter: None,
            suggest: None,
            loading: None,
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

    /// Takes the suggestions from a signal the host sets. It replaces [`ComboboxProps::options`].
    #[must_use]
    pub fn options_signal(mut self, options: Signal<Vec<String>>) -> Self {
        self.options_signal = Some(options);
        self
    }

    /// Replaces the built-in case-insensitive substring match. The closure receives the option
    /// and the typed query, and returns whether the option is shown.
    #[must_use]
    pub fn filter(mut self, filter: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(filter));
        self
    }

    /// Suggests options for each query typed. Returning `Some` shows the list at once; returning
    /// `None` shows the loading state until the host sets the list through
    /// [`ComboboxProps::options_signal`].
    #[must_use]
    pub fn suggest(mut self, suggest: impl Fn(&str) -> Option<Vec<String>> + 'static) -> Self {
        self.suggest = Some(Rc::new(suggest));
        self
    }

    /// Binds the loading state to a signal. The component sets it while a suggestion is pending.
    #[must_use]
    pub fn loading(mut self, loading: Signal<bool>) -> Self {
        self.loading = Some(loading);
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
        options_signal,
        filter,
        suggest,
        loading,
        placeholder,
        disabled,
    } = props;
    let label_id = format!("{id}-label");
    let listbox_id = format!("{id}-listbox");
    let is_disabled = move || disabled.is_some_and(|d| d.get());
    let open: Signal<bool> = Signal::new(false);
    let active: Signal<Option<usize>> = Signal::new(None);
    // The suggestions come from the host's signal, or from a local one seeded with `options`.
    let suggestions: Signal<Vec<String>> = options_signal.unwrap_or_else(|| Signal::new(options));
    let filter: Filter = filter.unwrap_or_else(|| Rc::new(matches) as Filter);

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

    let shown_filter = Rc::clone(&filter);
    let is_expanded =
        move || open.get() && !visible(&suggestions.get(), &value.get(), &*shown_filter).is_empty();
    let expanded = Rc::new(is_expanded);

    bind_model(r, &input, value);
    bind_attr(r, &input, "disabled", move || html_bool(is_disabled()));
    let expanded_flag = Rc::clone(&expanded);
    bind_attr(r, &input, "aria-expanded", move || {
        Some(if expanded_flag() { "true" } else { "false" }.to_owned())
    });
    let (activedescendant_filter, activedescendant_id) = (Rc::clone(&filter), id.clone());
    let activedescendant_expanded = Rc::clone(&expanded);
    bind_attr(r, &input, "aria-activedescendant", move || {
        if !activedescendant_expanded() {
            return None;
        }
        let shown = visible(&suggestions.get(), &value.get(), &*activedescendant_filter);
        active
            .get()
            .filter(|i| shown.contains(i))
            .map(|i| option_id(&activedescendant_id, i))
    });
    let list_expanded = Rc::clone(&expanded);
    bind_attr(r, &list, "hidden", move || html_bool(!list_expanded()));

    let input_suggest = suggest;
    add_listener(
        r,
        &input,
        "input",
        Box::new(move || {
            open.set(true);
            active.set(None);
            let Some(suggest) = &input_suggest else {
                return;
            };
            let ready = suggest(&value.get());
            if let Some(found) = ready.as_ref() {
                suggestions.set(found.clone());
            }
            if let Some(loading) = loading {
                loading.set(ready.is_none());
            }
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

    let option_prefix = id.clone();
    let option_filter = Rc::clone(&filter);
    for_each(
        r,
        &list,
        move || {
            suggestions
                .get()
                .into_iter()
                .enumerate()
                .collect::<Vec<(usize, String)>>()
        },
        |entry: &(usize, String)| entry.0,
        move |r, entry: &(usize, String)| {
            let (index, text) = (entry.0, entry.1.as_str());
            let item = el(
                r,
                "li",
                &[
                    ("role", "option"),
                    ("id", &option_id(&option_prefix, index)),
                    ("class", "penoos-option"),
                ],
            );
            text_in(r, &item, text);

            let own = text.to_owned();
            let item_filter = Rc::clone(&option_filter);
            bind_attr(r, &item, "hidden", move || {
                html_bool(!item_filter(&own, &value.get()))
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

            let own = text.to_owned();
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
            item
        },
    );

    let key_filter = Rc::clone(&filter);
    add_key_listener(r, &input, move |event: &KeyEvent| {
        if is_disabled() {
            return;
        }
        match event.key.as_str() {
            "ArrowDown" | "ArrowUp" => {
                event.prevent_default();
                let forward = event.key == "ArrowDown";
                let shown = visible(&suggestions.get(), &value.get(), &*key_filter);
                if open.get() {
                    active.set(step(&shown, active.get(), forward));
                } else {
                    open.set(true);
                    active.set(step(&shown, None, forward));
                }
            }
            "Enter" => {
                if let Some(text) = active.get().and_then(|i| suggestions.get().get(i).cloned()) {
                    if open.get() {
                        // Stops the Enter from submitting the surrounding form.
                        event.prevent_default();
                        accept(value, open, active, &text);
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
    if let Some(loading) = loading {
        bind_attr(r, &list, "aria-busy", move || aria_bool(loading.get()));
        let status = el(r, "p", &[("class", "penoos-help"), ("role", "status")]);
        text_in(r, &status, "Loading suggestions…");
        bind_attr(r, &status, "hidden", move || html_bool(!loading.get()));
        append_child(r, &wrapper, &status);
    }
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

/// The indices of the options that match `query` under `filter`.
fn visible(texts: &[String], query: &str, filter: &dyn Fn(&str, &str) -> bool) -> Vec<usize> {
    texts
        .iter()
        .enumerate()
        .filter(|(_, text)| filter(text, query))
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
        let r = m.renderer.borrow();
        r.children(list)
            .iter()
            .copied()
            .filter(|n| r.tag(*n) == Some("li"))
            .collect()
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

    #[test]
    fn a_custom_filter_replaces_the_substring_match() {
        let value = Signal::new(String::new());
        let m = mount(
            move |r| {
                let props = ComboboxProps::new("lang", "Language", Model::new(value))
                    .options(FRUITS)
                    .filter(|option, query| option.starts_with(query));
                combobox(r, props)
            },
            RecordingRenderer::new(),
        );
        type_text(&m, "Ru");
        assert!(!is_hidden(&m, 0), "Rust starts with Ru");
        assert!(is_hidden(&m, 1));
        assert!(!is_hidden(&m, 2), "Ruby starts with Ru");
        type_text(&m, "ru");
        assert!(is_hidden(&m, 0), "the prefix filter is case-sensitive here");
    }

    #[test]
    fn ready_suggestions_show_at_once_and_pending_ones_show_loading_until_the_host_sets_them() {
        let value = Signal::new(String::new());
        let loading = Signal::new(false);
        let suggestions = Signal::new(Vec::<String>::new());
        let m = mount(
            move |r| {
                let props = ComboboxProps::new("lang", "Language", Model::new(value))
                    .options_signal(suggestions)
                    .loading(loading)
                    .suggest(|query| (query == "r").then(|| vec!["Rust".into(), "Ruby".into()]));
                combobox(r, props)
            },
            RecordingRenderer::new(),
        );
        let status = m.renderer.borrow().children(m.root)[3];

        type_text(&m, "r");
        assert_eq!(options(&m).len(), 2);
        assert!(!loading.get());
        assert_eq!(m.renderer.borrow().attr(status, "hidden"), Some(""));

        type_text(&m, "ru");
        assert!(loading.get());
        assert_eq!(m.renderer.borrow().attr(status, "hidden"), None);
        assert_eq!(
            m.renderer.borrow().attr(listbox(&m), "aria-busy"),
            Some("true")
        );

        suggestions.set(vec!["Rust".to_owned()]);
        loading.set(false);
        assert_eq!(options(&m).len(), 1);
        assert_eq!(m.renderer.borrow().attr(listbox(&m), "aria-busy"), None);
    }
}
