//! A labelled, two-way bound textarea.

use penoos_view::{bind_model, Model, Renderer, Shared};

use crate::util::{el, text_in};

/// Props for [`textarea`].
pub struct TextareaProps {
    id: String,
    label: String,
    value: Model<String>,
    rows: u32,
}

impl TextareaProps {
    /// Builds textarea props.
    pub fn new(id: &str, label: &str, value: Model<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            rows: 3,
        }
    }
    /// Sets the initial visible row count.
    pub fn rows(mut self, rows: u32) -> Self {
        self.rows = rows.max(1);
        self
    }
}

/// Builds a labelled textarea.
pub fn textarea<R: Renderer>(r: &Shared<R>, props: TextareaProps) -> R::Node {
    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label = el(r, "label", &[("for", &props.id), ("class", "penoos-label")]);
    text_in(r, &label, &props.label);
    let area = el(
        r,
        "textarea",
        &[
            ("id", &props.id),
            ("rows", &props.rows.to_string()),
            ("class", "penoos-textarea"),
        ],
    );
    bind_model(r, &area, props.value);
    penoos_view::append_child(r, &wrapper, &label);
    penoos_view::append_child(r, &wrapper, &area);
    wrapper
}
