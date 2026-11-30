//! Form: a semantic `<form>` that groups fields and buttons.
//!
//! | Argument | Notes |
//! |----------|-------|
//! | `body` | A slot with the fields and actions. Rendered inside the form when given. |
//!
//! The form does not handle submission itself: a `submit` button inside it submits it, and the
//! caller decides what happens next.

use penoos_view::{append_child, Renderer, Shared, Slot};

use crate::util::el;

/// Builds a semantic form.
pub fn form<R: Renderer>(r: &Shared<R>, body: &Slot<R>) -> R::Node {
    let n = el(r, "form", &[("class", "penoos-form")]);
    if let Some(b) = body.render(r) {
        append_child(r, &n, &b);
    }
    n
}

#[cfg(test)]
mod tests {
    use penoos_ssr::render_to_string;
    use penoos_view::{create_text, Slot};

    use super::form;

    #[test]
    fn the_form_wraps_its_body() {
        let page = render_to_string(|r| {
            let body = Slot::new(|r| create_text(r, "Name"));
            form(r, &body)
        });
        assert_eq!(page.html, "<form class=\"penoos-form\">Name</form>");
    }

    #[test]
    fn a_form_without_a_body_is_empty() {
        let page = render_to_string(|r| form(r, &Slot::empty()));
        assert_eq!(page.html, "<form class=\"penoos-form\"></form>");
    }
}
