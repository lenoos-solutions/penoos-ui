//! `Owner`: a copyable handle that lets later code build under an earlier scope.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_reactive::{Owner, Scope, Signal, effect};

#[test]
fn there_is_no_current_owner_outside_a_scope() {
    assert!(Owner::current().is_none());
}

#[test]
fn nodes_built_through_an_owner_belong_to_that_scope() {
    let scope = Scope::new();
    let owner = scope.run(Owner::current).expect("inside a scope");
    let signal = Signal::new(0);
    let runs = Rc::new(Cell::new(0));

    let other = Scope::new();
    other.run(|| {
        let runs = Rc::clone(&runs);
        owner
            .run(|| {
                effect(move || {
                    signal.get();
                    runs.set(runs.get() + 1);
                })
            })
            .expect("scope is alive");
    });
    other.dispose();
    signal.set(1);
    assert_eq!(runs.get(), 2, "disposing the other scope leaves the effect");

    scope.dispose();
    signal.set(2);
    assert_eq!(runs.get(), 2, "disposing the owner stops it");
}

#[test]
fn running_under_a_disposed_owner_does_nothing() {
    let scope = Scope::new();
    let owner = scope.run(Owner::current).unwrap();
    scope.dispose();
    let ran = Cell::new(false);
    assert!(owner.run(|| ran.set(true)).is_none());
    assert!(!ran.get());
}
