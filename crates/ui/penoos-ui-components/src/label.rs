//! Label component.

use crate::util::{el, text_in};
use penoos_view::{Renderer, Shared};

/// Builds a label for `for_id`.
pub fn label<R: Renderer>(r: &Shared<R>, for_id: &str, text: &str) -> R::Node {
    let n = el(r, "label", &[("for", for_id), ("class", "penoos-label")]);
    text_in(r, &n, text);
    n
}
