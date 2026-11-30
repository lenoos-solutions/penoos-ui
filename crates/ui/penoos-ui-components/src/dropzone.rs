//! Dropzone component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn dropzone<R: Renderer>(r: &Shared<R>, label: &str) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "group");
    penoos_view::set_attribute(r, &n, "aria-label", label);
    penoos_view::append_child(r, &n, &node(r, "span", "penoos-dropzone-label", label));
    n
}
