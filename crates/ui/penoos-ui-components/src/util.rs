//! Shared helpers for the components: element building, reactive attributes, class lists.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use penoos_ui_platform::{TimerId, Timers};
use penoos_ui_reactive::{effect, on_cleanup};
use penoos_ui_view::{
    Prop, Renderer, Shared, append_child, create_element, create_text, remove_attribute,
    set_attribute,
};

/// A callback that a timer or a button can run.
pub(crate) type Dismiss = Rc<RefCell<Box<dyn FnMut()>>>;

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

/// Widths for `lines` lines of placeholder text: each line is full width except the last, which
/// is `last_width`.
pub(crate) fn text_line_widths(lines: usize, last_width: &str) -> Vec<String> {
    (0..lines)
        .map(|i| {
            if i + 1 == lines {
                last_width.to_owned()
            } else {
                "100%".to_owned()
            }
        })
        .collect()
}

/// Whether the `class` attribute of a recorded node names `class`. Test-only: classes given at
/// build time are attributes, and `set_class` updates are tracked apart from them.
#[cfg(test)]
pub(crate) fn has_class_attr(
    r: &penoos_ui_view::testing::RecordingRenderer,
    node: penoos_ui_view::testing::RecordedNode,
    class: &str,
) -> bool {
    r.attr(node, "class")
        .is_some_and(|names| names.split_whitespace().any(|name| name == class))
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

/// Calls `dismiss` after `after`, each time the toast is shown (or from the start when it has no
/// `visible` signal). Hiding the toast cancels the pending call.
pub(crate) fn dismiss_after(
    timers: Rc<dyn Timers>,
    after: Duration,
    shown: Option<Prop<bool>>,
    dismiss: Dismiss,
) {
    let pending: Rc<Cell<Option<TimerId>>> = Rc::new(Cell::new(None));
    let (cleanup_timers, cleanup_pending) = (Rc::clone(&timers), Rc::clone(&pending));
    let _ = on_cleanup(move || {
        if let Some(id) = cleanup_pending.take() {
            cleanup_timers.clear_timeout(id);
        }
    });
    effect(move || {
        if let Some(id) = pending.take() {
            timers.clear_timeout(id);
        }
        if shown.is_none_or(|shown| shown.get()) {
            let handler = Rc::clone(&dismiss);
            let id = timers.set_timeout(after, Box::new(move || (handler.borrow_mut())()));
            pending.set(Some(id));
        }
    });
}
