//! Label: a visible `<label>` bound to the control whose id is `for_id`.
//!
//! | Argument | Notes |
//! |----------|-------|
//! | `for_id` | The `id` of the control the label names. |
//! | `text` | The visible text, which is also the accessible name. |
//!
//! [`label_required`] adds a required marker: an asterisk hidden from assistive technology, and
//! the word "required" for it. The text fields add this marker themselves. Use it for other
//! controls. [`control_id`] derives the id of a control from a base id, so the label and the
//! control stay in step.

use penoos_ui_view::{Renderer, Shared, append_child};

use crate::util::{el, text_in};

/// Builds a label for `for_id`.
pub fn label<R: Renderer>(r: &Shared<R>, for_id: &str, text: &str) -> R::Node {
    let n = el(r, "label", &[("for", for_id), ("class", "penoos-label")]);
    text_in(r, &n, text);
    n
}

/// Builds a label for `for_id` with a required marker. The name read aloud is "{text} required".
pub fn label_required<R: Renderer>(r: &Shared<R>, for_id: &str, text: &str) -> R::Node {
    let n = label(r, for_id, text);
    let mark = el(
        r,
        "span",
        &[("class", "penoos-label__required"), ("aria-hidden", "true")],
    );
    text_in(r, &mark, " *");
    append_child(r, &n, &mark);
    let note = el(r, "span", &[("class", "penoos-sr-only")]);
    text_in(r, &note, " required");
    append_child(r, &n, &note);
    n
}

/// The id of a control built from `base`, such as `"email-control"` for `"email"`. Use it for
/// both the control's `id` and the label's `for`.
pub fn control_id(base: &str) -> String {
    format!("{base}-control")
}

#[cfg(test)]
mod tests {
    use penoos_ui_ssr::render_to_string;

    use super::{control_id, label, label_required};

    #[test]
    fn a_label_names_the_control_it_is_for() {
        let page = render_to_string(|r| label(r, "email", "Email address"));
        assert_eq!(
            page.html,
            "<label class=\"penoos-label\" for=\"email\">Email address</label>"
        );
    }

    #[test]
    fn a_required_label_hides_the_asterisk_and_says_required_for_assistive_technology() {
        let page = render_to_string(|r| label_required(r, "email", "Email"));
        assert!(
            page.html
                .contains("<span class=\"penoos-label__required\" aria-hidden=\"true\"> *</span>"),
            "{}",
            page.html
        );
        assert!(
            page.html
                .contains("<span class=\"penoos-sr-only\"> required</span>"),
            "{}",
            page.html
        );
    }

    #[test]
    fn the_control_id_is_derived_from_the_base_id() {
        assert_eq!(control_id("email"), "email-control");
    }
}
