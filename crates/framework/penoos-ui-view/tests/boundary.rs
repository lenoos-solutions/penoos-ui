//! Behavior tests for the error boundary.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_reactive::{Scope, Signal, effect};
use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
use penoos_ui_view::{Mounted, boundary, create_element, create_text, mount};

/// Returns the visible text children of the root, skipping the empty marker node.
fn texts(m: &Mounted<RecordingRenderer>) -> Vec<String> {
    let r = m.renderer.borrow();
    r.children(m.root)
        .iter()
        .filter_map(|c| r.text(*c))
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn successful_build_renders_without_fallback() {
    let scope = Scope::new();
    scope.run(|| {
        let m = mount(
            |r| {
                let root = create_element(r, "div");
                boundary(
                    r,
                    &root,
                    |r| create_text(r, "ok"),
                    |r, _| create_text(r, "fallback"),
                );
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(texts(&m), ["ok"]);
    });
    scope.dispose();
}

#[test]
fn panicking_build_renders_fallback_with_message() {
    let scope = Scope::new();
    scope.run(|| {
        let m = mount(
            |r| {
                let root = create_element(r, "div");
                boundary(
                    r,
                    &root,
                    |_| panic!("boom"),
                    |r, message| create_text(r, &format!("error: {message}")),
                );
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(texts(&m), ["error: boom"]);
    });
    scope.dispose();
}

#[test]
fn formatted_panic_message_is_forwarded() {
    let scope = Scope::new();
    scope.run(|| {
        let m = mount(
            |r| {
                let root = create_element(r, "div");
                boundary(r, &root, |_| panic!("code {}", 7), create_text);
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(texts(&m), ["code 7"]);
    });
    scope.dispose();
}

#[test]
fn effects_created_by_a_failed_build_are_disposed() {
    let runs = Rc::new(Cell::new(0));
    let trigger = Signal::new(0);
    let scope = Scope::new();
    scope.run(|| {
        let runs_in_build = Rc::clone(&runs);
        let _m = mount(
            |r| {
                let root = create_element(r, "div");
                boundary(
                    r,
                    &root,
                    move |_| {
                        let runs = Rc::clone(&runs_in_build);
                        effect(move || {
                            trigger.get();
                            runs.set(runs.get() + 1);
                        });
                        panic!("late failure");
                    },
                    |r, _| create_text(r, "fallback"),
                );
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(runs.get(), 1);

        trigger.set(1);
        assert_eq!(
            runs.get(),
            1,
            "effect from the failed build must be disposed"
        );
    });
    scope.dispose();
}

#[test]
fn fallback_is_placed_at_the_boundary_position() {
    let scope = Scope::new();
    scope.run(|| {
        let m = mount(
            |r| {
                let root = create_element(r, "div");
                let before = create_text(r, "before");
                penoos_ui_view::append_child(r, &root, &before);
                boundary(r, &root, |_| panic!("x"), |r, _| create_text(r, "fallback"));
                let after = create_text(r, "after");
                penoos_ui_view::append_child(r, &root, &after);
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(texts(&m), ["before", "fallback", "after"]);
        let nodes: Vec<RecordedNode> = m.renderer.borrow().children(m.root).to_vec();
        assert_eq!(nodes.len(), 4, "marker, fallback, and two siblings");
    });
    scope.dispose();
}
