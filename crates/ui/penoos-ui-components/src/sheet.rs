//! A side-panel dialog.

use crate::util::{bind_attr, el, html_bool, text_in};
use penoos_reactive::Signal;
use penoos_view::{Renderer, Shared, Slot};

/// Builds a side sheet.
pub fn sheet<R: Renderer>(
    r: &Shared<R>,
    open: Signal<bool>,
    title: &str,
    body: &Slot<R>,
) -> R::Node {
    let root = el(
        r,
        "aside",
        &[
            ("role", "dialog"),
            ("aria-modal", "true"),
            ("class", "penoos-sheet"),
        ],
    );
    let h = el(r, "h2", &[]);
    text_in(r, &h, title);
    penoos_view::append_child(r, &root, &h);
    if let Some(body) = body.render(r) {
        penoos_view::append_child(r, &root, &body)
    }
    bind_attr(r, &root, "aria-hidden", move || html_bool(!open.get()));
    root
}
