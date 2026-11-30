//! Multi Select component.

use penoos_view::{Renderer, Shared};

pub fn multi_select<R: Renderer>(r: &Shared<R>, id: &str, options: &[&str]) -> R::Node {
    let n = penoos_view::create_element(r, "select");
    penoos_view::set_attribute(r, &n, "id", id);
    penoos_view::set_attribute(r, &n, "multiple", "");
    for o in options {
        let x = penoos_view::create_element(r, "option");
        penoos_view::set_attribute(r, &x, "value", o);
        penoos_view::append_child(r, &x, &penoos_view::create_text(r, o));
        penoos_view::append_child(r, &n, &x)
    }
    n
}
