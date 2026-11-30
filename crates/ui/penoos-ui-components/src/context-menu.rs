//! Context Menu component.

use super::dropdown_menu::dropdown_menu;
use penoos_view::{Renderer, Shared};

pub fn context_menu<R: Renderer>(r: &Shared<R>, items: &[&str]) -> R::Node {
    dropdown_menu(r, items)
}
