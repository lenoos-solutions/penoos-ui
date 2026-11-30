//! Breadcrumb component.

use penoos_view::{Renderer, Shared};

pub fn breadcrumb<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    let nav = penoos_view::create_element(r, "nav");
    penoos_view::set_attribute(r, &nav, "aria-label", "Breadcrumb");
    let ol = penoos_view::create_element(r, "ol");
    for i in items {
        let li = penoos_view::create_element(r, "li");
        penoos_view::append_child(r, &li, &penoos_view::create_text(r, i));
        penoos_view::append_child(r, &ol, &li)
    }
    penoos_view::append_child(r, &nav, &ol);
    nav
}
