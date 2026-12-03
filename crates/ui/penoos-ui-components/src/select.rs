//! A labelled native select bound to a `Model<String>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The select's id. The visible label points at it with `for`. |
//! | `label` | required | A visible `<label>`, which is the accessible name. |
//! | `value` | required | A `Model<String>`: choosing an option writes it, and writing it selects the option. |
//! | `options` | none | [`SelectOption`]s with a value, a label, and an optional `disabled` flag. |
//! | `placeholder` | none | A disabled, hidden first option with an empty value. It shows while the model is empty. |
//! | `disabled` | `false` | Reactive. Disables the whole select. |
//!
//! Accessibility: a native `<select>`, so the browser provides keyboard, screen reader, and
//! mobile pickers without extra code.

use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Prop, Renderer, Shared, append_child, bind_model, set_attribute};

use crate::util::{bind_attr, el, html_bool, text_in};

/// One choice in a [`select`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    value: String,
    label: String,
    disabled: bool,
    group: Option<String>,
}

impl SelectOption {
    /// An enabled option with `value` that shows `label`.
    pub fn new(value: &str, label: &str) -> Self {
        Self {
            value: value.to_owned(),
            label: label.to_owned(),
            disabled: false,
            group: None,
        }
    }

    /// Makes the option visible but not choosable.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    /// Places the option under an `<optgroup>` named `group`. Consecutive options with the same
    /// group share one group.
    #[must_use]
    pub fn group(mut self, group: &str) -> Self {
        self.group = Some(group.to_owned());
        self
    }
}

/// The props of [`select`].
pub struct SelectProps {
    id: String,
    label: String,
    value: Model<String>,
    options: Vec<SelectOption>,
    placeholder: Option<String>,
    disabled: Option<Prop<bool>>,
}

impl SelectProps {
    /// Props for a select with `id`, a visible `label`, and a bound `value`.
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

    /// Sets the choices, in display order.
    #[must_use]
    pub fn options(mut self, options: Vec<SelectOption>) -> Self {
        self.options = options;
        self
    }

    /// Sets the text shown while no option is chosen.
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

/// Builds a labelled native select.
pub fn select<R: Renderer>(r: &Shared<R>, props: SelectProps) -> R::Node {
    let SelectProps {
        id,
        label,
        value,
        options,
        placeholder,
        disabled,
    } = props;

    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label_node = el(r, "label", &[("for", &id), ("class", "penoos-label")]);
    text_in(r, &label_node, &label);
    let select_node = el(r, "select", &[("id", &id), ("class", "penoos-select")]);

    if let Some(text) = &placeholder {
        let hint = el(
            r,
            "option",
            &[("value", ""), ("disabled", ""), ("hidden", "")],
        );
        text_in(r, &hint, text);
        append_child(r, &select_node, &hint);
    }
    let mut current: Option<(String, R::Node)> = None;
    for option in &options {
        let node = el(r, "option", &[("value", &option.value)]);
        if option.disabled {
            set_attribute(r, &node, "disabled", "");
        }
        text_in(r, &node, &option.label);
        match option.group.as_deref() {
            Some(name) => {
                if current.as_ref().is_none_or(|(group, _)| group != name) {
                    let group = el(r, "optgroup", &[("label", name)]);
                    append_child(r, &select_node, &group);
                    current = Some((name.to_owned(), group));
                }
                if let Some((_, group)) = &current {
                    append_child(r, group, &node);
                }
            }
            None => {
                current = None;
                append_child(r, &select_node, &node);
            }
        }
    }
    // Options come first: a value set before its option exists would not select it.
    bind_model(r, &select_node, value);
    bind_attr(r, &select_node, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });

    append_child(r, &wrapper, &label_node);
    append_child(r, &wrapper, &select_node);
    wrapper
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_ssr::render_to_string;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Model, mount, set_attribute};

    use super::{SelectOption, SelectProps, select};

    fn find(r: &RecordingRenderer, node: RecordedNode, tag: &str) -> Option<RecordedNode> {
        if r.tag(node) == Some(tag) {
            return Some(node);
        }
        r.children(node).iter().find_map(|c| find(r, *c, tag))
    }

    fn languages(value: Model<String>) -> SelectProps {
        SelectProps::new("lang", "Language", value).options(vec![
            SelectOption::new("en", "English"),
            SelectOption::new("de", "Deutsch").disabled(),
            SelectOption::new("fa", "Persian"),
        ])
    }

    #[test]
    fn options_are_listed_in_order_and_disabled_ones_are_marked() {
        let value = Signal::new("en".to_owned());
        let m = mount(
            |r| select(r, languages(Model::new(value))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let native = find(&r, m.root, "select").unwrap();
        let options = r.children(native).to_vec();
        assert_eq!(options.len(), 3);
        assert_eq!(r.attr(options[0], "value"), Some("en"));
        assert_eq!(r.attr(options[1], "disabled"), Some(""));
        assert_eq!(r.attr(options[2], "disabled"), None);
    }

    #[test]
    fn placeholder_is_a_disabled_hidden_first_option_with_an_empty_value() {
        let value = Signal::new(String::new());
        let m = mount(
            |r| select(r, languages(Model::new(value)).placeholder("Pick one")),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let native = find(&r, m.root, "select").unwrap();
        let hint = r.children(native)[0];
        assert_eq!(r.attr(hint, "value"), Some(""));
        assert_eq!(r.attr(hint, "disabled"), Some(""));
        assert_eq!(r.attr(hint, "hidden"), Some(""));
        assert_eq!(r.children(native).len(), 4);
    }

    #[test]
    fn the_model_drives_the_selected_value_both_ways() {
        let value = Signal::new("de".to_owned());
        let m = mount(
            |r| select(r, languages(Model::new(value))),
            RecordingRenderer::new(),
        );
        let native = find(&m.renderer.borrow(), m.root, "select").unwrap();
        assert_eq!(m.renderer.borrow().attr(native, "value"), Some("de"));

        value.set("fa".to_owned());
        assert_eq!(m.renderer.borrow().attr(native, "value"), Some("fa"));

        // The browser changes the selection; the test renderer reads it from the `value` attribute.
        set_attribute(&m.renderer, &native, "value", "en");
        RecordingRenderer::fire(&m.renderer, native, "input");
        assert_eq!(value.get(), "en");
    }

    #[test]
    fn disabled_signal_toggles_the_disabled_attribute() {
        let value = Signal::new("en".to_owned());
        let disabled = Signal::new(false);
        let m = mount(
            |r| select(r, languages(Model::new(value)).disabled(disabled)),
            RecordingRenderer::new(),
        );
        let native = find(&m.renderer.borrow(), m.root, "select").unwrap();
        assert_eq!(m.renderer.borrow().attr(native, "disabled"), None);
        disabled.set(true);
        assert_eq!(m.renderer.borrow().attr(native, "disabled"), Some(""));
        disabled.set(false);
        assert_eq!(m.renderer.borrow().attr(native, "disabled"), None);
    }

    #[test]
    fn the_label_points_at_the_select() {
        let page =
            render_to_string(|r| select(r, languages(Model::new(Signal::new("en".to_owned())))));
        assert!(page.html.contains("for=\"lang\""), "{}", page.html);
        assert!(page.html.contains("id=\"lang\""), "{}", page.html);
        assert!(page.html.contains(">Language</label>"), "{}", page.html);
    }

    #[test]
    fn grouped_options_share_one_optgroup_and_ungrouped_ones_stay_direct() {
        let m = mount(
            |r| {
                select(
                    r,
                    SelectProps::new("fruit", "Fruit", Model::new(Signal::new(String::new())))
                        .options(vec![
                            SelectOption::new("apple", "Apple").group("Pome"),
                            SelectOption::new("pear", "Pear").group("Pome"),
                            SelectOption::new("fig", "Fig"),
                        ]),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let parts = r.children(m.root);
        let select_node = parts[1];
        let children = r.children(select_node).to_vec();
        assert_eq!(r.tag(children[0]), Some("optgroup"));
        assert_eq!(r.attr(children[0], "label"), Some("Pome"));
        assert_eq!(r.children(children[0]).len(), 2);
        assert_eq!(r.tag(children[1]), Some("option"));
    }
}
