//! Combobox component.

use penoos_view::{Renderer, Shared};

pub fn combobox<R: Renderer>(r: &Shared<R>, id: &str, options: &[&str]) -> R::Node {
    let input = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &input, "id", id);
    penoos_view::set_attribute(r, &input, "role", "combobox");
    penoos_view::set_attribute(r, &input, "aria-expanded", "false");
    let datalist = penoos_view::create_element(r, "datalist");
    for o in options {
        let opt = penoos_view::create_element(r, "option");
        penoos_view::set_attribute(r, &opt, "value", o);
        penoos_view::append_child(r, &datalist, &opt)
    }
    penoos_view::append_child(r, &input, &datalist);
    input
}
