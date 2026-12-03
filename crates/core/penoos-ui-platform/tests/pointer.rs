//! Pointer port tests against the fake: containment and press delivery.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_platform::fake::FakePointer;
use penoos_ui_platform::{Pointer, PointerPress};

#[test]
fn containment_follows_declared_ancestors_and_includes_the_container_itself() {
    let pointer = FakePointer::new();
    pointer.attach(3, 2);
    pointer.attach(2, 1);
    assert!(pointer.contains(&1, &3), "grandchild is inside the root");
    assert!(pointer.contains(&1, &1), "a node contains itself");
    assert!(
        !pointer.contains(&3, &1),
        "the root is not inside its child"
    );
}

#[test]
fn an_unrelated_node_is_not_inside_the_container() {
    let pointer = FakePointer::new();
    pointer.attach(3, 2);
    pointer.attach(9, 8);
    assert!(!pointer.contains(&2, &9));
    assert!(!pointer.contains(&2, &8));
}

#[test]
fn a_cycle_in_the_declarations_terminates_with_no_containment() {
    let pointer = FakePointer::new();
    pointer.attach(1, 2);
    pointer.attach(2, 1);
    assert!(!pointer.contains(&7, &1));
    assert!(pointer.contains(&2, &1));
}

#[test]
fn a_press_reaches_listeners_with_position_and_target_until_removed() {
    let pointer = FakePointer::new();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    let id = pointer.listen(Box::new(move |press: &PointerPress<u32>| {
        log.borrow_mut().push((press.x, press.y, press.target));
    }));

    pointer.press(10.0, 20.0, 5);
    pointer.unlisten(id);
    pointer.press(30.0, 40.0, 6);

    assert_eq!(*seen.borrow(), [(10.0, 20.0, 5)]);
    assert_eq!(pointer.listener_count(), 0);
}

#[test]
fn drag_events_reach_listeners_until_removed() {
    use penoos_ui_platform::Drag;
    let pointer = FakePointer::<u32>::new();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    let id = pointer.listen_drag(Box::new(move |event: &Drag| log.borrow_mut().push(*event)));

    pointer.move_to(12.0, 3.0);
    pointer.release_at(14.0, 3.0);
    pointer.unlisten(id);
    pointer.move_to(99.0, 99.0);

    assert_eq!(
        *seen.borrow(),
        [
            Drag::Move { x: 12.0, y: 3.0 },
            Drag::End { x: 14.0, y: 3.0 },
        ]
    );
}
