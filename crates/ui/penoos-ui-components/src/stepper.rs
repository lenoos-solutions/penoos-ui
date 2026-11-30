//! Stepper component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn stepper<R: Renderer>(r: &Shared<R>, steps: &[&str], active: usize) -> R::Node {
    let ol = penoos_view::create_element(r, "ol");
    penoos_view::set_attribute(r, &ol, "class", "penoos-stepper");
    for (i, s) in steps.iter().enumerate() {
        let li = node(
            r,
            "li",
            if i == active {
                "penoos-step is-active"
            } else {
                "penoos-step"
            },
            s,
        );
        penoos_view::set_attribute(
            r,
            &li,
            "aria-current",
            if i == active { "step" } else { "false" },
        );
        penoos_view::append_child(r, &ol, &li)
    }
    ol
}
