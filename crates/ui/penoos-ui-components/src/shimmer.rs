//! Shimmer component.

use penoos_view::{Renderer, Shared};

pub fn shimmer<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "class", "penoos-shimmer");
    penoos_view::set_style(r, &n, "width", width);
    penoos_view::set_style(r, &n, "height", height);
    n
}
