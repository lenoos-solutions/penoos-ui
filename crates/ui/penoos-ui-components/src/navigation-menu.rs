//! Navigation Menu component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn navigation_menu<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let nav = penoos_view::create_element(r, "nav");
    let ul = penoos_view::create_element(r, "ul");
    for i in items {
        let li = penoos_view::create_element(r, "li");
        penoos_view::append_child(r, &li, &node(r, "a", "penoos-link", i));
        penoos_view::append_child(r, &ul, &li)
    }
    penoos_view::append_child(r, &nav, &ul);
    nav
}
