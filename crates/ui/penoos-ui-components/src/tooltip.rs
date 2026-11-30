//! Text tooltip with a trigger slot.

use crate::util::{el, text_in};
use penoos_view::{append_child, Renderer, Shared, Slot};

/// Builds a tooltip.
pub fn tooltip<R: Renderer>(r: &Shared<R>, text: &str, trigger: &Slot<R>) -> R::Node {
    let wrapper = el(r, "span", &[("class", "penoos-tooltip")]);
    if let Some(t) = trigger.render(r) {
        append_child(r, &wrapper, &t)
    }
    let tip = el(
        r,
        "span",
        &[("role", "tooltip"), ("class", "penoos-tooltip__text")],
    );
    text_in(r, &tip, text);
    append_child(r, &wrapper, &tip);
    wrapper
}
