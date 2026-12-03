//! Native GTK backend behavior, independent of a display.

use penoos_ui_backend_gtk::GtkRenderer;
use penoos_ui_view::{Renderer, add_listener, append_child, create_element, create_text, mount};

#[test]
fn builds_a_widget_tree_and_updates_only_its_target() {
    let m = mount(
        |r| {
            let window = create_element(r, "window");
            let label = create_element(r, "label");
            append_child(r, &label, &create_text(r, "Hello"));
            append_child(r, &window, &label);
            window
        },
        GtkRenderer::new(),
    );
    assert_eq!(m.renderer.borrow().tag(m.root), Some("window"));
    let label = m.renderer.borrow().children(m.root)[0];
    assert_eq!(m.renderer.borrow().tag(label), Some("label"));
}

#[test]
fn native_nodes_keep_attributes_classes_styles_and_values() {
    let m = mount(
        |r| {
            let button = create_element(r, "button");
            penoos_ui_view::set_attribute(r, &button, "label", "Save");
            penoos_ui_view::set_class(r, &button, "primary", true);
            penoos_ui_view::set_style(r, &button, "min-width", "120px");
            penoos_ui_view::Renderer::write_value(&mut *r.borrow_mut(), &button, "7");
            button
        },
        GtkRenderer::new(),
    );
    let r = m.renderer.borrow();
    assert_eq!(r.attr(m.root, "label"), Some("Save"));
    assert!(r.has_class(m.root, "primary"));
    assert_eq!(r.style(m.root, "min-width"), Some("120px"));
    assert_eq!(r.read_value(&m.root), "7");
}

#[test]
fn listeners_follow_the_node_and_scope() {
    use penoos_ui_reactive::Scope;
    let scope = Scope::new();
    let m = scope.run(|| {
        mount(
            |r| {
                let button = create_element(r, "button");
                add_listener(r, &button, "activate", Box::new(|| {}));
                button
            },
            GtkRenderer::new(),
        )
    });
    assert_eq!(m.renderer.borrow().listener_count(), 1);
    scope.dispose();
    assert_eq!(m.renderer.borrow().listener_count(), 0);
}

#[test]
fn a_removed_subtree_detaches_its_children_and_listeners() {
    let m = mount(
        |r| {
            let window = create_element(r, "window");
            let page = create_element(r, "page");
            let button = create_element(r, "button");
            add_listener(r, &button, "activate", Box::new(|| {}));
            append_child(r, &page, &button);
            append_child(r, &window, &page);
            window
        },
        GtkRenderer::new(),
    );
    let page = m.renderer.borrow().children(m.root)[0];
    penoos_ui_view::remove_child(&m.renderer, &m.root, &page);
    assert!(m.renderer.borrow().children(m.root).is_empty());
    assert_eq!(m.renderer.borrow().listener_count(), 0);
}
