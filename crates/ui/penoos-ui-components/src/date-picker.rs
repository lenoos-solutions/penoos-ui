//! Date Picker component.

use penoos_view::{Renderer, Shared};

pub fn date_picker<R: Renderer>(r: &Shared<R>, id: &str, value: &str) -> R::Node {
    let n = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &n, "id", id);
    penoos_view::set_attribute(r, &n, "type", "date");
    penoos_view::set_attribute(r, &n, "value", value);
    n
}
