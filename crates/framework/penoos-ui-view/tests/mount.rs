//! Mount hook timing: hooks run after their nodes are in the tree, never before.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::testing::RecordingRenderer;
use penoos_ui_view::{Shared, create_element, mount, on_mount, show};

#[test]
fn hooks_from_mount_wait_for_the_caller_to_attach_the_root() {
    let log = Rc::new(Cell::new(0u32));
    let hook_log = Rc::clone(&log);
    let m = mount(
        move |r| {
            let root = create_element(r, "div");
            on_mount(move || hook_log.set(hook_log.get() + 1));
            root
        },
        RecordingRenderer::new(),
    );
    assert_eq!(
        log.get(),
        0,
        "hook must not run before the caller attaches the root"
    );
    m.run_mount_hooks();
    assert_eq!(log.get(), 1);
    m.run_mount_hooks();
    assert_eq!(log.get(), 1, "a hook runs once");
}

#[test]
fn on_mount_outside_a_build_runs_immediately() {
    let ran = Rc::new(Cell::new(false));
    let flag = Rc::clone(&ran);
    on_mount(move || flag.set(true));
    assert!(ran.get());
}

#[test]
fn branch_hook_sees_its_node_in_the_tree_on_initial_and_later_builds() {
    // Child count of the root at hook time: the empty marker plus the branch element.
    let seen = Rc::new(Cell::new(0usize));
    let on = Signal::new(true);
    let seen_for_mount = Rc::clone(&seen);
    let m = mount(
        move |r| {
            let root = create_element(r, "div");
            let shared: Shared<RecordingRenderer> = Shared::clone(r);
            let branch_root = root;
            let branch_seen = Rc::clone(&seen_for_mount);
            show(
                r,
                &root,
                move || on.get(),
                move |r| {
                    let el = create_element(r, "p");
                    let shared = Shared::clone(&shared);
                    let root = branch_root;
                    let seen = Rc::clone(&branch_seen);
                    on_mount(move || {
                        seen.set(shared.borrow().children(root).len());
                    });
                    el
                },
            );
            root
        },
        RecordingRenderer::new(),
    );
    assert_eq!(seen.get(), 0, "initial branch hook waits for attach");
    m.run_mount_hooks();
    assert_eq!(seen.get(), 2);

    seen.set(0);
    on.set(false);
    on.set(true);
    assert_eq!(
        seen.get(),
        2,
        "a later build drains its own hooks after insertion"
    );
}
