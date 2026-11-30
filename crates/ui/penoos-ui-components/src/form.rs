//! Form wrapper component.

use crate::util::el;
use penoos_view::{Renderer, Shared, Slot};

/// Builds a semantic form.
pub fn form<R: Renderer>(r: &Shared<R>, body: &Slot<R>) -> R::Node {
    let n = el(r, "form", &[("class", "penoos-form")]);
    if let Some(b) = body.render(r) {
        penoos_view::append_child(r, &n, &b)
    }
    n
}
