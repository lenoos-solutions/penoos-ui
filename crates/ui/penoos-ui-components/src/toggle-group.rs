//! Toggle Group component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn toggle_group<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "group");
    for i in items {
        let b = node(r, "button", "penoos-toggle-item", i);
        penoos_view::set_attribute(r, &b, "aria-pressed", "false");
        penoos_view::append_child(r, &n, &b)
    }
    n
}
