//! Slider component.

use penoos_view::{Renderer, Shared};

pub fn slider<R: Renderer>(r: &Shared<R>, id: &str, min: f64, max: f64, value: f64) -> R::Node {
    let n = penoos_view::create_element(r, "input");
    penoos_view::set_attribute(r, &n, "id", id);
    penoos_view::set_attribute(r, &n, "type", "range");
    penoos_view::set_attribute(r, &n, "min", &min.to_string());
    penoos_view::set_attribute(r, &n, "max", &max.to_string());
    penoos_view::set_attribute(r, &n, "value", &value.to_string());
    penoos_view::set_attribute(r, &n, "aria-valuemin", &min.to_string());
    penoos_view::set_attribute(r, &n, "aria-valuemax", &max.to_string());
    penoos_view::set_attribute(r, &n, "aria-valuenow", &value.to_string());
    n
}
