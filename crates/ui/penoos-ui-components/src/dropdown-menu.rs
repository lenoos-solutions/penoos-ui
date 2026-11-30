//! Dropdown Menu component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn dropdown_menu<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "menu");
    for i in items {
        let item = node(r, "button", "penoos-menuitem", i);
        penoos_view::set_attribute(r, &item, "role", "menuitem");
        penoos_view::append_child(r, &n, &item)
    }
    n
}
