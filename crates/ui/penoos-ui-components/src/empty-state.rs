//! Empty State component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn empty_state<R: Renderer>(r: &Shared<R>, title: &str, description: &str) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "status");
    let h = node(r, "h2", "penoos-empty-title", title);
    let p = node(r, "p", "penoos-empty-description", description);
    penoos_view::append_child(r, &n, &h);
    penoos_view::append_child(r, &n, &p);
    n
}
