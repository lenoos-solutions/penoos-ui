//! Textarea: a labelled, two-way bound multi-line field, with an optional length limit.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The textarea's id. The counter id derives from it. |
//! | `label` | required | A visible `<label for>`. |
//! | `value` | required | A `Model<String>`, two-way bound. |
//! | `rows` | `3` | The initial visible row count. Values below 1 become 1. |
//! | `maxlength` | none | Limits the length. Shows a live count such as "12 of 280 characters". |
//! | `disabled` | `false` | Reactive. |
//!
//! Accessibility: the label is bound by `for`. With a length limit, the count is a polite live
//! region and is also the textarea's `aria-describedby`, so a screen reader reads it on focus and
//! announces changes without interrupting speech.

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    Model, Prop, Renderer, Shared, append_child, bind_model, create_text, set_attribute, set_text,
};

use crate::util::{bind, bind_attr, el, html_bool, text_in};

/// Props for [`textarea`].
pub struct TextareaProps {
    id: String,
    label: String,
    value: Model<String>,
    rows: u32,
    maxlength: Option<usize>,
    disabled: Option<Prop<bool>>,
    unit: CountUnit,
    auto_grow: bool,
}

/// What a length limit and its live count measure. The browser's `maxlength` counts characters
/// (or UTF-16 code units for the attribute's own check), so only [`CountUnit::Characters`] and
/// [`CountUnit::Utf16`] also set the native attribute. Words and bytes are counted for display,
/// and the caller checks the limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CountUnit {
    /// Unicode scalar values, which is what a user sees as characters.
    #[default]
    Characters,
    /// Runs of non-whitespace text.
    Words,
    /// UTF-8 bytes, the size of the text when it is stored.
    Bytes,
    /// UTF-16 code units, the count the browser uses for `maxlength`.
    Utf16,
}

impl CountUnit {
    /// The number of units in `text`.
    pub fn measure(self, text: &str) -> usize {
        match self {
            Self::Characters => text.chars().count(),
            Self::Words => text.split_whitespace().count(),
            Self::Bytes => text.len(),
            Self::Utf16 => text.encode_utf16().count(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Characters => "characters",
            Self::Words => "words",
            Self::Bytes => "bytes",
            Self::Utf16 => "code units",
        }
    }

    fn native(self) -> bool {
        matches!(self, Self::Characters | Self::Utf16)
    }
}

impl TextareaProps {
    /// Builds textarea props.
    pub fn new(id: &str, label: &str, value: Model<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            rows: 3,
            maxlength: None,
            unit: CountUnit::default(),
            auto_grow: false,
            disabled: None,
        }
    }

    /// Chooses what the length limit and its count measure. The default is characters.
    #[must_use]
    pub fn count_in(mut self, unit: CountUnit) -> Self {
        self.unit = unit;
        self
    }

    /// Grows the textarea with its content, instead of a fixed height the user drags. The
    /// stylesheet does this with `field-sizing: content`.
    #[must_use]
    pub fn auto_grow(mut self, on: bool) -> Self {
        self.auto_grow = on;
        self
    }

    /// Sets the initial visible row count.
    #[must_use]
    pub fn rows(mut self, rows: u32) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Limits the length, in characters, and shows a live count.
    #[must_use]
    pub fn maxlength(mut self, max: usize) -> Self {
        self.maxlength = Some(max);
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }
}

/// Builds a labelled textarea.
pub fn textarea<R: Renderer>(r: &Shared<R>, props: TextareaProps) -> R::Node {
    let TextareaProps {
        id,
        label,
        value,
        rows,
        maxlength,
        disabled,
        unit,
        auto_grow,
    } = props;
    let count_id = format!("{id}-count");

    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label_node = el(r, "label", &[("for", &id), ("class", "penoos-label")]);
    text_in(r, &label_node, &label);
    let class = if auto_grow {
        "penoos-textarea penoos-textarea--grow"
    } else {
        "penoos-textarea"
    };
    let area = el(
        r,
        "textarea",
        &[("id", &id), ("rows", &rows.to_string()), ("class", class)],
    );
    if let Some(max) = maxlength.filter(|_| unit.native()) {
        set_attribute(r, &area, "maxlength", &max.to_string());
    }
    bind_model(r, &area, value);
    bind_attr(r, &area, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });
    append_child(r, &wrapper, &label_node);
    append_child(r, &wrapper, &area);

    if let Some(max) = maxlength {
        set_attribute(r, &area, "aria-describedby", &count_id);
        let counter = el(
            r,
            "p",
            &[
                ("id", &count_id),
                ("class", "penoos-help"),
                ("aria-live", "polite"),
            ],
        );
        let text = create_text(r, "");
        append_child(r, &counter, &text);
        bind(r, &text, move |r, node| {
            let used = value.with(|s| unit.measure(s));
            set_text(r, node, &format!("{used} of {max} {}", unit.label()));
        });
        append_child(r, &wrapper, &counter);
    }
    wrapper
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    fn area_of(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[1]
    }

    fn counter_text(m: &Mounted<RecordingRenderer>) -> String {
        let r = m.renderer.borrow();
        let counter = r.children(m.root)[2];
        r.text(r.children(counter)[0])
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn defaults_to_three_rows_and_has_no_counter_without_a_limit() {
        let text = Signal::new(String::new());
        let m = mount(
            |r| textarea(r, TextareaProps::new("notes", "Notes", Model::new(text))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(area_of(&m), "rows"), Some("3"));
        assert_eq!(r.attr(area_of(&m), "maxlength"), None);
        assert_eq!(r.attr(area_of(&m), "aria-describedby"), None);
        assert_eq!(r.children(m.root).len(), 2);
    }

    #[test]
    fn rows_below_one_become_one() {
        let text = Signal::new(String::new());
        let m = mount(
            |r| textarea(r, TextareaProps::new("n", "N", Model::new(text)).rows(0)),
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(area_of(&m), "rows"), Some("1"));
    }

    #[test]
    fn maxlength_sets_the_limit_and_a_polite_live_count() {
        let text = Signal::new("hello".to_owned());
        let m = mount(
            |r| {
                textarea(
                    r,
                    TextareaProps::new("bio", "Bio", Model::new(text)).maxlength(10),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(area_of(&m), "maxlength"),
            Some("10")
        );
        assert_eq!(counter_text(&m), "5 of 10 characters");
        let counter = m.renderer.borrow().children(m.root)[2];
        assert_eq!(
            m.renderer.borrow().attr(counter, "aria-live"),
            Some("polite")
        );
        assert_eq!(
            m.renderer.borrow().attr(area_of(&m), "aria-describedby"),
            Some("bio-count")
        );
    }

    #[test]
    fn typing_updates_the_model_and_the_count() {
        let text = Signal::new(String::new());
        let m = mount(
            |r| {
                textarea(
                    r,
                    TextareaProps::new("bio", "Bio", Model::new(text)).maxlength(20),
                )
            },
            RecordingRenderer::new(),
        );
        let area = area_of(&m);
        m.renderer.borrow_mut().write_value(&area, "héllo");
        RecordingRenderer::fire(&m.renderer, area, "input");
        assert_eq!(text.get(), "héllo");
        assert_eq!(counter_text(&m), "5 of 20 characters");
    }

    #[test]
    fn model_changes_update_the_textarea_and_the_count() {
        let text = Signal::new(String::new());
        let m = mount(
            |r| {
                textarea(
                    r,
                    TextareaProps::new("bio", "Bio", Model::new(text)).maxlength(8),
                )
            },
            RecordingRenderer::new(),
        );
        text.set("abc".to_owned());
        assert_eq!(m.renderer.borrow().attr(area_of(&m), "value"), Some("abc"));
        assert_eq!(counter_text(&m), "3 of 8 characters");
    }

    #[test]
    fn disabled_follows_the_signal() {
        let text = Signal::new(String::new());
        let disabled = Signal::new(false);
        let m = mount(
            |r| {
                textarea(
                    r,
                    TextareaProps::new("n", "N", Model::new(text)).disabled(disabled),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(area_of(&m), "disabled"), None);
        disabled.set(true);
        assert_eq!(m.renderer.borrow().attr(area_of(&m), "disabled"), Some(""));
    }

    #[test]
    fn each_count_unit_measures_the_same_text_differently() {
        let text = "héllo 😀";
        assert_eq!(CountUnit::Characters.measure(text), 7);
        assert_eq!(CountUnit::Words.measure(text), 2);
        assert_eq!(CountUnit::Bytes.measure(text), 11);
        assert_eq!(CountUnit::Utf16.measure(text), 8);
    }

    #[test]
    fn a_words_limit_counts_words_and_does_not_set_the_native_attribute() {
        let text = Signal::new("one two three".to_owned());
        let m = mount(
            move |r| {
                textarea(
                    r,
                    TextareaProps::new("bio", "Bio", Model::new(text))
                        .maxlength(10)
                        .count_in(CountUnit::Words),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(area_of(&m), "maxlength"), None);
        assert_eq!(counter_text(&m), "3 of 10 words");
    }

    #[test]
    fn auto_grow_adds_the_growing_class() {
        let m = mount(
            |r| {
                textarea(
                    r,
                    TextareaProps::new("bio", "Bio", Model::new(Signal::new(String::new())))
                        .auto_grow(true),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(area_of(&m), "class"),
            Some("penoos-textarea penoos-textarea--grow")
        );
    }
}
