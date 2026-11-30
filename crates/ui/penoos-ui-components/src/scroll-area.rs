//! Scroll Area component.

use penoos_view::{append_child, Renderer, Shared, Slot};

pub fn scroll_area<R: Renderer>(r: &Shared<R>, body: &Slot<R>) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "class", "penoos-scroll-area");
    if let Some(b) = body.render(r) {
        append_child(r, &n, &b)
    }
    n
}
