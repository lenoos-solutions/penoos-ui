//! Command Palette component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn command_palette<R: Renderer>(r: &Shared<R>, open: bool, items: &[&str]) -> R::Node {
    let d = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &d, "role", "dialog");
    penoos_view::set_attribute(r, &d, "aria-modal", "true");
    if !open {
        penoos_view::set_attribute(r, &d, "hidden", "")
    }
    let input = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &input, "role", "combobox");
    penoos_view::append_child(r, &d, &input);
    for i in items {
        penoos_view::append_child(r, &d, &node(r, "div", "penoos-command", i))
    }
    d
}
