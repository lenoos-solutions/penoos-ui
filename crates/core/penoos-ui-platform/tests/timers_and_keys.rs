//! Timer and keyboard port tests, run against the fakes.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use penoos_ui_platform::fake::{FakeKeyboard, FakeTimers};
use penoos_ui_platform::{KeyPress, Keyboard, Timers};

#[test]
fn a_timer_fires_only_once_its_delay_has_passed() {
    let timers = FakeTimers::new();
    let fired = Rc::new(Cell::new(0));
    let seen = Rc::clone(&fired);
    timers.set_timeout(
        Duration::from_millis(500),
        Box::new(move || seen.set(seen.get() + 1)),
    );
    timers.advance(Duration::from_millis(499));
    assert_eq!(fired.get(), 0);
    timers.advance(Duration::from_millis(1));
    assert_eq!(fired.get(), 1);
    assert_eq!(timers.pending(), 0);
}

#[test]
fn timers_fire_in_due_order_not_scheduling_order() {
    let timers = FakeTimers::new();
    let order = Rc::new(RefCell::new(Vec::new()));
    for (delay, name) in [(300, "late"), (100, "early"), (200, "middle")] {
        let order = Rc::clone(&order);
        timers.set_timeout(
            Duration::from_millis(delay),
            Box::new(move || order.borrow_mut().push(name)),
        );
    }
    timers.advance(Duration::from_secs(1));
    assert_eq!(*order.borrow(), ["early", "middle", "late"]);
}

#[test]
fn a_cleared_timer_never_runs() {
    let timers = FakeTimers::new();
    let fired = Rc::new(Cell::new(false));
    let seen = Rc::clone(&fired);
    let id = timers.set_timeout(Duration::from_millis(10), Box::new(move || seen.set(true)));
    timers.clear_timeout(id);
    timers.advance(Duration::from_secs(1));
    assert!(!fired.get());
    timers.clear_timeout(id);
}

#[test]
fn a_callback_can_schedule_a_timer_that_fires_in_the_same_advance() {
    let timers = Rc::new(FakeTimers::new());
    let fired = Rc::new(Cell::new(0));
    let (inner_timers, inner_fired) = (Rc::clone(&timers), Rc::clone(&fired));
    timers.set_timeout(
        Duration::from_millis(100),
        Box::new(move || {
            let seen = Rc::clone(&inner_fired);
            inner_timers.set_timeout(
                Duration::from_millis(100),
                Box::new(move || seen.set(seen.get() + 1)),
            );
        }),
    );
    timers.advance(Duration::from_millis(250));
    assert_eq!(fired.get(), 1);
}

#[test]
fn every_key_listener_sees_a_press_until_it_is_removed() {
    let keyboard = FakeKeyboard::new();
    let hits = Rc::new(RefCell::new(Vec::new()));
    let first = Rc::clone(&hits);
    let first_id = keyboard.listen(Box::new(move |press: &KeyPress| {
        first.borrow_mut().push(format!("a:{}", press.key));
    }));
    let second = Rc::clone(&hits);
    keyboard.listen(Box::new(move |press: &KeyPress| {
        second.borrow_mut().push(format!("b:{}", press.key));
    }));

    keyboard.press(&KeyPress::new("Escape"));
    keyboard.unlisten(first_id);
    keyboard.press(&KeyPress::new("Enter"));

    assert_eq!(*hits.borrow(), ["a:Escape", "b:Escape", "b:Enter"]);
    assert_eq!(keyboard.listener_count(), 1);
}

#[test]
fn modifiers_reach_the_listener() {
    let keyboard = FakeKeyboard::new();
    let seen = Rc::new(Cell::new(false));
    let flag = Rc::clone(&seen);
    keyboard.listen(Box::new(move |press: &KeyPress| {
        flag.set(press.ctrl && press.key == "k");
    }));
    let mut shortcut = KeyPress::new("k");
    shortcut.ctrl = true;
    keyboard.press(&shortcut);
    assert!(seen.get());
}
