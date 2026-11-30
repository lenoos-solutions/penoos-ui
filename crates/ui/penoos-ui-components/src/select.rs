//! A labelled native select.

use penoos_view::{append_child, bind_model, Model, Renderer, Shared};

use crate::util::{el, text_in};

/// Select props.
pub struct SelectProps {
    pub id: String,
    pub label: String,
    pub value: Model<String>,
    pub options: Vec<(String, String)>,
}

/// Builds a native select.
pub fn select<R: Renderer>(r: &Shared<R>, props: SelectProps) -> R::Node {
    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label = el(r, "label", &[("for", &props.id), ("class", "penoos-label")]);
    text_in(r, &label, &props.label);
    let select = el(
        r,
        "select",
        &[("id", &props.id), ("class", "penoos-select")],
    );
    bind_model(r, &select, props.value);
    for (value, text) in props.options {
        let option = el(r, "option", &[("value", &value)]);
        text_in(r, &option, &text);
        append_child(r, &select, &option)
    }
    append_child(r, &wrapper, &label);
    append_child(r, &wrapper, &select);
    wrapper
}
