//! Store behaviour: getters, actions, transactions, reset, and subscriptions (doc 05 §3.1).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_reactive::{Store, define_store, effect};

#[derive(Clone, PartialEq, Debug)]
struct Cart {
    items: Vec<u32>,
    coupon: Option<String>,
}

fn empty_cart() -> Store<Cart> {
    define_store("cart", || Cart {
        items: Vec::new(),
        coupon: None,
    })
}

#[test]
fn getter_is_cached_and_recomputes_only_when_its_fields_change() {
    let cart = empty_cart();
    let computed = Rc::new(Cell::new(0));
    let counter = computed.clone();
    let total = cart.getter(move |c| {
        counter.set(counter.get() + 1);
        c.items.iter().sum::<u32>()
    });
    assert_eq!(total.get(), 0);
    assert_eq!(total.get(), 0);
    assert_eq!(computed.get(), 1, "reads without a change reuse the cache");

    let add = cart.action("add", |c: &mut Cart, n: u32| c.items.push(n));
    add.call(4);
    assert_eq!(total.get(), 4);
    assert_eq!(computed.get(), 2);
}

#[test]
fn action_notifies_subscribers_once_per_call() {
    let cart = empty_cart();
    let runs = Rc::new(Cell::new(0));
    let counter = runs.clone();
    let state = cart.clone();
    effect(move || {
        state.read(|c| c.items.len());
        counter.set(counter.get() + 1);
    });
    assert_eq!(runs.get(), 1);

    let add = cart.action("add", |c: &mut Cart, n: u32| {
        c.items.push(n);
        c.items.push(n + 1);
    });
    add.call(1);
    assert_eq!(
        runs.get(),
        2,
        "two writes in one action run dependents once"
    );
}

#[test]
fn patch_writes_several_fields_in_one_transaction() {
    let cart = empty_cart();
    let runs = Rc::new(Cell::new(0));
    let counter = runs.clone();
    let state = cart.clone();
    effect(move || {
        state.read(|c| (c.items.len(), c.coupon.is_some()));
        counter.set(counter.get() + 1);
    });
    cart.patch(|c| {
        c.items.push(9);
        c.coupon = Some("SAVE".into());
    });
    assert_eq!(runs.get(), 2);
    assert_eq!(cart.state().coupon.as_deref(), Some("SAVE"));
}

#[test]
fn reset_restores_the_definition_default() {
    let cart = empty_cart();
    cart.patch(|c| {
        c.items.push(1);
        c.coupon = Some("X".into());
    });
    cart.reset();
    assert_eq!(
        cart.state(),
        Cart {
            items: Vec::new(),
            coupon: None
        }
    );
}

#[test]
fn subscribe_receives_only_changes_to_the_state() {
    let cart = empty_cart();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    cart.subscribe(move |c| sink.borrow_mut().push(c.items.len()));
    cart.patch(|c| c.coupon = Some("A".into()));
    cart.patch(|c| c.coupon = Some("A".into()));
    cart.patch(|c| c.items.push(2));
    assert_eq!(*seen.borrow(), vec![0, 1]);
}

#[test]
fn actions_keep_their_name_and_clones_share_state() {
    let cart = empty_cart();
    let clone = cart.clone();
    let add = cart.action("cart/add", |c: &mut Cart, n: u32| c.items.push(n));
    assert_eq!(add.name(), "cart/add");
    assert_eq!(cart.id(), "cart");
    add.call(3);
    assert_eq!(clone.state().items, vec![3]);
}
