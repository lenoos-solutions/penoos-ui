//! Menubar component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn menubar<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "menubar");
    for i in items {
        let x = node(r, "button", "penoos-menubar-item", i);
        penoos_view::set_attribute(r, &x, "role", "menuitem");
        penoos_view::append_child(r, &n, &x)
    }
    n
}
