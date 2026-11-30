//! Phone Input component.

use penoos_view::{Renderer, Shared};

pub fn phone_input<R: Renderer>(r: &Shared<R>, id: &str) -> R::Node {
    let n = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &n, "id", id);
    penoos_view::set_attribute(r, &n, "type", "tel");
    penoos_view::set_attribute(r, &n, "autocomplete", "tel");
    n
}
