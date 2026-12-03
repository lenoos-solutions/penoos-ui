//! Behavior tests for the conditional and keyed blocks.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_reactive::{Scope, Signal, effect};
use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
use penoos_ui_view::{Branch, Mounted, create_element, create_text, for_each, mount, show, switch};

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

fn child_nodes(m: &Mounted<RecordingRenderer>) -> Vec<RecordedNode> {
    m.renderer.borrow().children(m.root).to_vec()
}

#[test]
fn show_adds_and_removes_its_branch() {
    let scope = Scope::new();
    scope.run(|| {
        let flag = Signal::new(false);
        let m = mount(
            |r| {
                let root = create_element(r, "div");
                show(r, &root, move || flag.get(), |r| create_text(r, "hi"));
                root
            },
            RecordingRenderer::new(),
        );
        assert!(texts(&m).is_empty());

        flag.set(true);
        assert_eq!(texts(&m), ["hi"]);

        flag.set(false);
        assert!(texts(&m).is_empty());
    });
    scope.dispose();
}

#[test]
fn switch_shows_the_chosen_arm_and_nothing_for_none() {
    let scope = Scope::new();
    scope.run(|| {
        let index = Signal::new(Some(0usize));
        let branches: Vec<Branch<RecordingRenderer>> = vec![
            Box::new(|r| create_text(r, "zero")),
            Box::new(|r| create_text(r, "one")),
        ];
        let m = mount(
            |r| {
                let root = create_element(r, "div");
                switch(r, &root, move || index.get(), branches);
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(texts(&m), ["zero"]);

        index.set(Some(1));
        assert_eq!(texts(&m), ["one"]);

        index.set(None);
        assert!(texts(&m).is_empty());
    });
    scope.dispose();
}

#[test]
fn branch_effects_are_disposed_when_the_branch_is_removed() {
    let scope = Scope::new();
    scope.run(|| {
        let flag = Signal::new(true);
        let tick = Signal::new(0u32);
        let runs = Rc::new(Cell::new(0u32));
        let counted = Rc::clone(&runs);
        let m = mount(
            |r| {
                let root = create_element(r, "div");
                show(
                    r,
                    &root,
                    move || flag.get(),
                    move |r| {
                        let node = create_text(r, "live");
                        let ticked = tick;
                        let counted = Rc::clone(&counted);
                        effect(move || {
                            ticked.get();
                            counted.set(counted.get() + 1);
                        });
                        node
                    },
                );
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(runs.get(), 1);

        tick.set(1);
        assert_eq!(runs.get(), 2);

        flag.set(false);
        tick.set(2);
        assert_eq!(
            runs.get(),
            2,
            "the removed branch must not keep its effect running"
        );
        assert!(texts(&m).is_empty());
    });
    scope.dispose();
}

#[test]
fn keyed_reorder_keeps_node_identity() {
    let scope = Scope::new();
    scope.run(|| {
        let items = Signal::new(vec![(1u32, "a"), (2, "b"), (3, "c")]);
        let m = mount(
            |r| {
                let root = create_element(r, "ul");
                for_each(
                    r,
                    &root,
                    move || items.get(),
                    |item| item.0,
                    |r, item| create_text(r, item.1),
                );
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(texts(&m), ["a", "b", "c"]);
        let b_node = child_nodes(&m)[1];

        items.set(vec![(3, "c"), (2, "b"), (1, "a")]);
        assert_eq!(texts(&m), ["c", "b", "a"]);
        assert_eq!(child_nodes(&m)[1], b_node, "a retained item keeps its node");
    });
    scope.dispose();
}

#[test]
fn removed_items_dispose_their_effects() {
    let scope = Scope::new();
    scope.run(|| {
        let items = Signal::new(vec![1u32, 2]);
        let tick = Signal::new(0u32);
        let runs = Rc::new(Cell::new(0u32));
        let counted = Rc::clone(&runs);
        let m = mount(
            |r| {
                let root = create_element(r, "ul");
                for_each(
                    r,
                    &root,
                    move || items.get(),
                    |item| *item,
                    move |r, _item| {
                        let node = create_text(r, "row");
                        let ticked = tick;
                        let counted = Rc::clone(&counted);
                        effect(move || {
                            ticked.get();
                            counted.set(counted.get() + 1);
                        });
                        node
                    },
                );
                root
            },
            RecordingRenderer::new(),
        );
        assert_eq!(runs.get(), 2);

        items.set(vec![1]);
        assert_eq!(child_nodes(&m).len(), 2, "one row plus the marker");
        let before = runs.get();
        tick.set(1);
        assert_eq!(runs.get(), before + 1, "only the surviving row reacts");
    });
    scope.dispose();
}

#[test]
fn changed_item_value_rebuilds_the_node() {
    let scope = Scope::new();
    scope.run(|| {
        let items = Signal::new(vec![(1u32, "old")]);
        let m = mount(
            |r| {
                let root = create_element(r, "ul");
                for_each(
                    r,
                    &root,
                    move || items.get(),
                    |item| item.0,
                    |r, item| create_text(r, item.1),
                );
                root
            },
            RecordingRenderer::new(),
        );
        let first = child_nodes(&m)[0];

        items.set(vec![(1, "new")]);
        assert_eq!(texts(&m), ["new"]);
        assert_ne!(child_nodes(&m)[0], first, "a changed value is rebuilt");
    });
    scope.dispose();
}

#[test]
#[should_panic(expected = "duplicate key")]
fn duplicate_keys_panic() {
    let scope = Scope::new();
    scope.run(|| {
        let _m = mount(
            |r| {
                let root = create_element(r, "ul");
                for_each(
                    r,
                    &root,
                    || vec![1u32, 1],
                    |item| *item,
                    |r, _| create_text(r, "x"),
                );
                root
            },
            RecordingRenderer::new(),
        );
    });
}
