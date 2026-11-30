//! A modal dialog with an accessible title.

use crate::util::{el, text_in};
use penoos_reactive::Signal;
use penoos_view::{set_attribute, set_class, Renderer, Shared, Slot};

/// Dialog props.
pub struct DialogProps {
    pub id: String,
    pub title: String,
    pub open: Signal<bool>,
}
impl DialogProps {
    pub fn new(id: &str, title: &str, open: Signal<bool>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            open,
        }
    }
}

/// Builds a dialog.
pub fn dialog<R: Renderer>(r: &Shared<R>, props: DialogProps, body: &Slot<R>) -> R::Node {
    let root = el(
        r,
        "div",
        &[
            ("role", "dialog"),
            ("aria-modal", "true"),
            ("class", "penoos-dialog"),
        ],
    );
    set_attribute(r, &root, "aria-labelledby", &format!("{}-title", props.id));
    let title = el(r, "h2", &[("id", &format!("{}-title", props.id))]);
    text_in(r, &title, &props.title);
    penoos_view::append_child(r, &root, &title);
    if let Some(body) = body.render(r) {
        penoos_view::append_child(r, &root, &body)
    }
    let open = props.open;
    let r2 = Shared::clone(r);
    let root2 = root.clone();
    penoos_reactive::effect(move || {
        if open.get() {
            set_attribute(&r2, &root2, "aria-hidden", "false");
            set_class(&r2, &root2, "is-open", true)
        } else {
            set_attribute(&r2, &root2, "aria-hidden", "true");
            set_class(&r2, &root2, "is-open", false)
        }
    });
    root
}
