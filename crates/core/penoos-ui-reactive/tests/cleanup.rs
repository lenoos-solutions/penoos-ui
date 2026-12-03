//! Cleanup ordering: callbacks run on disposal, last registered first, children before parents.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_reactive::{ReactiveError, Scope, Signal, on_cleanup};

fn log() -> Rc<RefCell<Vec<&'static str>>> {
    Rc::new(RefCell::new(Vec::new()))
}

#[test]
fn cleanups_run_last_registered_first_on_dispose() {
    let events = log();
    let scope = Scope::new();
    scope.run(|| {
        for name in ["first", "second", "third"] {
            let events = Rc::clone(&events);
            on_cleanup(move || events.borrow_mut().push(name)).unwrap();
        }
    });
    assert!(
        events.borrow().is_empty(),
        "cleanups must not run before disposal"
    );
    scope.dispose();
    assert_eq!(*events.borrow(), ["third", "second", "first"]);
}

#[test]
fn child_cleanups_run_before_parent_cleanups() {
    let events = log();
    let parent = Scope::new();
    parent.run(|| {
        let e = Rc::clone(&events);
        on_cleanup(move || e.borrow_mut().push("parent")).unwrap();
        let child = Scope::new();
        child.run(|| {
            let e = Rc::clone(&events);
            on_cleanup(move || e.borrow_mut().push("child")).unwrap();
        });
    });
    parent.dispose();
    assert_eq!(*events.borrow(), ["child", "parent"]);
}

#[test]
fn cleanup_outside_a_scope_is_an_error() {
    assert_eq!(on_cleanup(|| {}), Err(ReactiveError::NoOwner));
}

#[test]
fn cleanup_may_write_a_signal_during_disposal() {
    let count = Signal::new(0);
    let scope = Scope::new();
    scope.run(|| {
        on_cleanup(move || count.set(count.get() + 1)).unwrap();
    });
    scope.dispose();
    assert_eq!(count.get(), 1);
}
