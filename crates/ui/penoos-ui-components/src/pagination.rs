//! Pagination component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn pagination<R: Renderer>(r: &Shared<R>, page: usize, total: usize) -> R::Node {
    let nav = penoos_view::create_element(r, "nav");
    penoos_view::set_attribute(r, &nav, "aria-label", "Pagination");
    for i in 1..=total {
        let b = node(r, "button", "penoos-page", &i.to_string());
        penoos_view::set_attribute(
            r,
            &b,
            "aria-current",
            if i == page { "page" } else { "false" },
        );
        penoos_view::append_child(r, &nav, &b)
    }
    nav
}
