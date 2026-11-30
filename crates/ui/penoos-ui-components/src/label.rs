//! Label: a visible `<label>` bound to the control whose id is `for_id`.
//!
//! | Argument | Notes |
//! |----------|-------|
//! | `for_id` | The `id` of the control the label names. |
//! | `text` | The visible text, which is also the accessible name. |

use penoos_view::{Renderer, Shared};

use crate::util::{el, text_in};

/// Builds a label for `for_id`.
pub fn label<R: Renderer>(r: &Shared<R>, for_id: &str, text: &str) -> R::Node {
    let n = el(r, "label", &[("for", for_id), ("class", "penoos-label")]);
    text_in(r, &n, text);
    n
}

#[cfg(test)]
mod tests {
    use penoos_ssr::render_to_string;

    use super::label;

    #[test]
    fn a_label_names_the_control_it_is_for() {
        let page = render_to_string(|r| label(r, "email", "Email address"));
        assert_eq!(
            page.html,
            "<label class=\"penoos-label\" for=\"email\">Email address</label>"
        );
    }
}
