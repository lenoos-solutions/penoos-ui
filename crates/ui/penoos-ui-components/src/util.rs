//! Shared helpers for the components: element building, reactive attributes, class lists.

use penoos_reactive::effect;
use penoos_view::{
    append_child, create_element, create_text, remove_attribute, set_attribute, Renderer, Shared,
};

/// Joins class names, skipping empty ones and repeats.
pub fn classes<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let mut out: Vec<&str> = Vec::new();
    for part in parts {
        for name in part.split_whitespace() {
            if !out.contains(&name) {
                out.push(name);
            }
        }
    }
    out.join(" ")
}

/// Creates an element with static attributes.
pub(crate) fn el<R: Renderer>(r: &Shared<R>, tag: &str, attrs: &[(&str, &str)]) -> R::Node {
    let node = create_element(r, tag);
    for (name, value) in attrs {
        set_attribute(r, &node, name, value);
    }
    node
}

/// Creates a text node and appends it to `parent`.
pub(crate) fn text_in<R: Renderer>(r: &Shared<R>, parent: &R::Node, text: &str) {
    append_child(r, parent, &create_text(r, text));
}

/// Keeps one attribute in step with `value`: set when it returns `Some`, removed when `None`.
pub(crate) fn bind_attr<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    name: &'static str,
    value: impl Fn() -> Option<String> + 'static,
) {
    let (r, node) = (Shared::clone(r), node.clone());
    effect(move || match value() {
        Some(v) => set_attribute(&r, &node, name, &v),
        None => remove_attribute(&r, &node, name),
    });
}

/// Runs `apply` now and again whenever the signals it reads change.
pub(crate) fn bind<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    apply: impl Fn(&Shared<R>, &R::Node) + 'static,
) {
    let (r, node) = (Shared::clone(r), node.clone());
    effect(move || apply(&r, &node));
}

/// `Some("true")` when `on`, otherwise `None`, for boolean ARIA attributes.
pub(crate) fn aria_bool(on: bool) -> Option<String> {
    on.then(|| "true".to_owned())
}

/// `Some("")` when `on`, otherwise `None`, for HTML boolean attributes such as `disabled`.
pub(crate) fn html_bool(on: bool) -> Option<String> {
    on.then(String::new)
}
