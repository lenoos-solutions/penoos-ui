//! Otp Input component.

use penoos_view::{Renderer, Shared};

pub fn otp_input<R: Renderer>(r: &Shared<R>, length: usize) -> R::Node {
    let n = penoos_view::create_element(r, "div");
    penoos_view::set_attribute(r, &n, "role", "group");
    penoos_view::set_attribute(r, &n, "aria-label", "One-time password");
    for _ in 0..length {
        let x = penoos_view::create_element(r, "input");
        penoos_view::set_attribute(r, &x, "inputmode", "numeric");
        penoos_view::set_attribute(r, &x, "maxlength", "1");
        penoos_view::append_child(r, &n, &x)
    }
    n
}
