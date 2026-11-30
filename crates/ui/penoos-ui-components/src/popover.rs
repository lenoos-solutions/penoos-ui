//! A popover panel controlled by an open signal.

use crate::util::{bind_attr, el, html_bool};
use penoos_reactive::Signal;
use penoos_view::{Renderer, Shared, Slot};

/// Builds a popover.
pub fn popover<R: Renderer>(
    r: &Shared<R>,
    open: Signal<bool>,
    trigger: &Slot<R>,
    body: &Slot<R>,
) -> R::Node {
    let root = el(r, "div", &[("class", "penoos-popover")]);
    if let Some(t) = trigger.render(r) {
        penoos_view::append_child(r, &root, &t)
    }
    let panel = el(
        r,
        "div",
        &[("role", "dialog"), ("class", "penoos-popover__panel")],
    );
    if let Some(b) = body.render(r) {
        penoos_view::append_child(r, &panel, &b)
    }
    bind_attr(r, &panel, "hidden", move || html_bool(!open.get()));
    penoos_view::append_child(r, &root, &panel);
    root
}
