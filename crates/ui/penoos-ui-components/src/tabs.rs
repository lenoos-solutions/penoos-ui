//! Accessible tablist with indexed panels.

use crate::util::{el, text_in};
use penoos_view::{
    add_listener, append_child, set_attribute, set_class, Model, Renderer, Shared, Slot,
};

/// Builds tabs.
pub fn tabs<R: Renderer>(
    r: &Shared<R>,
    active: Model<usize>,
    labels: &[&str],
    panels: &[Slot<R>],
) -> R::Node {
    let root = el(r, "div", &[("class", "penoos-tabs")]);
    let list = el(r, "div", &[("role", "tablist")]);
    append_child(r, &root, &list);
    for (i, label) in labels.iter().enumerate() {
        let tab = el(r, "button", &[("role", "tab"), ("class", "penoos-tab")]);
        text_in(r, &tab, label);
        set_attribute(
            r,
            &tab,
            "aria-selected",
            if i == active.get() { "true" } else { "false" },
        );
        let v = active;
        add_listener(r, &tab, "click", Box::new(move || v.set(i)));
        append_child(r, &list, &tab)
    }
    for (i, panel) in panels.iter().enumerate() {
        if let Some(node) = panel.render(r) {
            let panel_el = el(
                r,
                "div",
                &[("role", "tabpanel"), ("class", "penoos-tab-panel")],
            );
            set_class(r, &panel_el, "is-hidden", i != active.get());
            append_child(r, &panel_el, &node);
            append_child(r, &root, &panel_el)
        }
    }
    root
}
