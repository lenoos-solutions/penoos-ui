//! Chat Bubble component.

use penoos_view::{Renderer, Shared};

fn node<R: Renderer>(r: &Shared<R>, tag: &str, class: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, tag);
    penoos_view::set_attribute(r, &n, "class", class);
    penoos_view::append_child(r, &n, &penoos_view::create_text(r, text));
    n
}

pub fn chat_bubble<R: Renderer>(r: &Shared<R>, author: &str, text: &str) -> R::Node {
    let n = penoos_view::create_element(r, "article");
    penoos_view::set_attribute(r, &n, "aria-label", author);
    penoos_view::append_child(r, &n, &node(r, "strong", "penoos-chat-author", author));
    penoos_view::append_child(r, &n, &node(r, "p", "penoos-chat-text", text));
    n
}
