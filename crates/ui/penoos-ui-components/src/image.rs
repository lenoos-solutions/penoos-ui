//! Image Blur component.

use penoos_view::{Renderer, Shared};

pub fn image_blur<R: Renderer>(r: &Shared<R>, src: &str, alt: &str) -> R::Node {
    let n = penoos_view::create_element(r, "img");
    penoos_view::set_attribute(r, &n, "src", src);
    penoos_view::set_attribute(r, &n, "alt", alt);
    penoos_view::set_attribute(r, &n, "class", "penoos-image");
    n
}
