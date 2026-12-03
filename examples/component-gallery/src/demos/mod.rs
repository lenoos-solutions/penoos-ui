//! Live demos. Each component in the catalog renders several variants, so a reader can see what
//! it looks like and how it is used. The demos run in the browser and in host tests.

mod actions;
mod chat;
mod data;
mod display;
mod feedback;
mod forms;
mod layout;
mod loading;
mod media;
mod navigation;
mod overlays;

use penoos_ui_view::{Renderer, Shared};

/// Renders the demo for the catalog entry `id`, or `None` when no demo has that id.
pub fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    actions::render(id, r)
        .or_else(|| forms::render(id, r))
        .or_else(|| display::render(id, r))
        .or_else(|| feedback::render(id, r))
        .or_else(|| layout::render(id, r))
        .or_else(|| navigation::render(id, r))
        .or_else(|| overlays::render(id, r))
        .or_else(|| data::render(id, r))
        .or_else(|| media::render(id, r))
        .or_else(|| chat::render(id, r))
        .or_else(|| loading::render(id, r))
}

/// A container for the variants of one demo.
pub(crate) fn group<R: Renderer>(r: &Shared<R>, children: Vec<R::Node>) -> R::Node {
    let node = r.borrow_mut().create_element("div");
    r.borrow_mut().set_class(&node, "gallery-demo", true);
    for child in &children {
        r.borrow_mut().append_child(&node, child);
    }
    node
}

/// A slot whose content is a `span` holding the text. Components may set attributes on slot
/// content, and only element nodes accept them.
pub(crate) fn text_slot<R: Renderer>(text: &'static str) -> penoos_ui_view::Slot<R> {
    penoos_ui_view::Slot::new(move |r: &Shared<R>| {
        let span = r.borrow_mut().create_element("span");
        let node = r.borrow_mut().create_text(text);
        r.borrow_mut().append_child(&span, &node);
        span
    })
}

/// One variant with a visible caption, so the reader knows what is shown.
pub(crate) fn variant<R: Renderer>(r: &Shared<R>, caption: &str, node: R::Node) -> R::Node {
    let figure = r.borrow_mut().create_element("figure");
    r.borrow_mut().set_class(&figure, "gallery-variant", true);
    let label = r.borrow_mut().create_element("figcaption");
    let text = r.borrow_mut().create_text(caption);
    r.borrow_mut().append_child(&label, &text);
    r.borrow_mut().append_child(&figure, &label);
    r.borrow_mut().append_child(&figure, &node);
    figure
}
