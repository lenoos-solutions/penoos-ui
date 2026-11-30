//! Accordion component.

use penoos_view::{Renderer, Shared, Slot};

pub fn accordion<R: Renderer>(r: &Shared<R>, title: &str, body: &Slot<R>) -> R::Node {
    let n = penoos_view::create_element(r, "details");
    penoos_view::set_attribute(r, &n, "class", "penoos-accordion");
    let s = penoos_view::create_element(r, "summary");
    penoos_view::append_child(r, &s, &penoos_view::create_text(r, title));
    penoos_view::append_child(r, &n, &s);
    if let Some(b) = body.render(r) {
        penoos_view::append_child(r, &n, &b)
    }
    n
}
