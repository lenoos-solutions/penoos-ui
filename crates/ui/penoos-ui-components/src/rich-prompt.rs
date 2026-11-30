//! Rich Prompt component.

use penoos_view::{Renderer, Shared};

pub fn rich_prompt<R: Renderer>(r: &Shared<R>, label: &str) -> R::Node {
    let n = penoos_view::create_element(r, "textarea");
    penoos_view::set_attribute(r, &n, "aria-label", label);
    penoos_view::set_attribute(r, &n, "class", "penoos-rich-prompt");
    n
}
