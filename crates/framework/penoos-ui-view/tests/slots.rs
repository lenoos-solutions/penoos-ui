//! Slots: default, scoped, fallback, and scope ownership.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_reactive::{Scope, Signal, effect, provide, use_context};
use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
use penoos_ui_view::{ScopedSlot, Shared, Slot, create_element, create_text};

type R = RecordingRenderer;

fn shared() -> Shared<R> {
    Rc::new(std::cell::RefCell::new(RecordingRenderer::new()))
}

fn label(r: &Shared<R>, text: &str) -> RecordedNode {
    create_text(r, text)
}

#[test]
fn a_default_slot_renders_what_the_parent_gave() {
    let r = shared();
    let slot = Slot::<R>::new(|r| label(r, "from parent"));
    assert!(slot.is_provided());
    let node = slot.render(&r).expect("content");
    assert_eq!(r.borrow().text(node), Some("from parent"));
}

#[test]
fn an_empty_slot_renders_the_fallback() {
    let r = shared();
    let slot = Slot::<R>::empty();
    assert!(!slot.is_provided());
    assert!(slot.render(&r).is_none());
    let node = slot.render_or(&r, |r| label(r, "fallback"));
    assert_eq!(r.borrow().text(node), Some("fallback"));
}

#[test]
fn a_scoped_slot_receives_the_childs_value() {
    let r = shared();
    let slot = ScopedSlot::<R, String>::new(|r, name| {
        let li = create_element(r, "li");
        let text = create_text(r, &format!("user {name}"));
        penoos_ui_view::append_child(r, &li, &text);
        li
    });
    let row = slot.render(&r, "ada".to_owned()).expect("content");
    let text = r.borrow().children(row)[0];
    assert_eq!(r.borrow().text(text), Some("user ada"));
}

#[test]
fn slot_content_reads_the_parents_context_not_the_childs() {
    let r = shared();
    let parent = Scope::new();
    let child = Scope::new();
    let seen = Rc::new(Cell::new(0));
    let slot = parent.run(|| {
        provide(7_i32).unwrap();
        let seen = Rc::clone(&seen);
        Slot::<R>::new(move |r| {
            seen.set(*use_context::<i32>().unwrap());
            label(r, "x")
        })
    });
    // The child provides a different value, which the slot must not see.
    child.run(|| {
        provide(99_i32).unwrap();
        slot.render(&r);
    });
    assert_eq!(seen.get(), 7);
}

/// Builds a slot whose content runs an effect that counts runs of `signal`.
fn counting_slot(parent: &Scope, signal: Signal<i32>, runs: &Rc<Cell<u32>>) -> Slot<R> {
    parent.run(|| {
        let runs = Rc::clone(runs);
        Slot::<R>::new(move |r| {
            let runs = Rc::clone(&runs);
            effect(move || {
                signal.get();
                runs.set(runs.get() + 1);
            });
            label(r, "x")
        })
    })
}

#[test]
fn slot_effects_stop_when_the_parent_is_disposed() {
    let r = shared();
    let signal = Signal::new(0);
    let runs = Rc::new(Cell::new(0));
    let parent = Scope::new();
    let slot = counting_slot(&parent, signal, &runs);
    let child = Scope::new();
    child.run(|| slot.render(&r));
    assert_eq!(runs.get(), 1);

    signal.set(1);
    assert_eq!(runs.get(), 2);

    parent.dispose();
    signal.set(2);
    assert_eq!(runs.get(), 2);
    assert!(
        slot.render(&r).is_none(),
        "a slot of a disposed parent has no content"
    );
}

#[test]
fn slot_effects_stop_when_the_child_is_disposed() {
    let r = shared();
    let signal = Signal::new(0);
    let runs = Rc::new(Cell::new(0));
    let parent = Scope::new();
    let slot = counting_slot(&parent, signal, &runs);
    let child = Scope::new();
    child.run(|| slot.render(&r));
    assert_eq!(runs.get(), 1);

    child.dispose();
    signal.set(1);
    assert_eq!(runs.get(), 1, "removing the content stops its effects");
}
