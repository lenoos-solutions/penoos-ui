//! The store registry and route-scoped modules.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_reactive::{Scope, Store, define_store, effect};
use penoos_ui_router::{MemoryHistory, RouteSpec, RouteTable, Router};
use penoos_ui_state::{StateError, Stores, provide_stores, scope_to_route, use_stores};

#[derive(Clone, Debug, PartialEq)]
struct Cart {
    items: u32,
}

fn cart() -> Store<Cart> {
    define_store("cart/items", || Cart { items: 0 })
}

fn router(start: &str) -> Router<()> {
    let mut table = RouteTable::<()>::new();
    for path in ["/", "/shop", "/shop/cart", "/about"] {
        table.add(RouteSpec::new(path)).unwrap();
    }
    Router::new(table, MemoryHistory::new(start))
}

#[test]
fn modules_register_once_and_come_back_typed() {
    let stores = Stores::new();
    stores.register("cart/items", cart).unwrap();
    assert!(stores.contains("cart/items"));
    let store = stores.get::<Store<Cart>>("cart/items").unwrap();
    store.patch(|c| c.items = 3);
    assert_eq!(
        stores
            .get::<Store<Cart>>("cart/items")
            .unwrap()
            .state()
            .items,
        3
    );

    assert_eq!(
        stores.register("cart/items", cart).unwrap_err(),
        StateError::Duplicate("cart/items".into())
    );
    assert!(
        stores.get::<Store<u8>>("cart/items").is_none(),
        "the wrong type is not a handle"
    );
    assert!(stores.get::<Store<Cart>>("missing").is_none());
}

#[test]
fn ids_are_namespaced_and_validated_before_the_module_is_built() {
    let stores = Stores::new();
    let built = Rc::new(Cell::new(false));
    for bad in ["", "/a", "a/", "a//b", "a b", "a.b", "../x"] {
        let flag = Rc::clone(&built);
        assert_eq!(
            stores.register(bad, move || flag.set(true)),
            Err(StateError::BadId(bad.into()))
        );
    }
    assert!(!built.get());
    stores.register("auth/session", || 1_u8).unwrap();
    stores.register("cart/items", || 2_u8).unwrap();
    assert_eq!(stores.ids(), ["auth/session", "cart/items"]);
}

#[test]
fn removing_a_module_disposes_its_effects() {
    let stores = Stores::new();
    let runs = Rc::new(Cell::new(0));
    let counter = Rc::clone(&runs);
    stores
        .register("cart/items", move || {
            let store = cart();
            let reader = store.clone();
            effect(move || {
                reader.state();
                counter.set(counter.get() + 1);
            });
            store
        })
        .unwrap();
    let store = stores.get::<Store<Cart>>("cart/items").unwrap();
    store.patch(|c| c.items = 1);
    assert_eq!(runs.get(), 2);

    assert!(stores.remove("cart/items"));
    assert!(!stores.remove("cart/items"));
    assert!(!stores.contains("cart/items"));
    assert_eq!(runs.get(), 2, "the module's effect stopped with its scope");

    // The id is free again, and a fresh module starts from its initial state.
    stores.register("cart/items", cart).unwrap();
    assert_eq!(
        stores
            .get::<Store<Cart>>("cart/items")
            .unwrap()
            .state()
            .items,
        0
    );
}

#[test]
fn registries_are_isolated_and_provided_through_context() {
    let (a, b) = (Stores::new(), Stores::new());
    a.register("x", || 1_u8).unwrap();
    assert!(!b.contains("x"));

    let scope = Scope::new();
    scope.run(|| {
        provide_stores(&a).unwrap();
        assert!(use_stores().unwrap().contains("x"));
    });
    assert!(use_stores().is_none(), "no provider outside the scope");
    scope.dispose();
}

#[test]
fn a_route_scoped_module_lives_while_the_route_is_active() {
    let (router, stores) = (router("/"), Stores::new());
    scope_to_route(&router, &stores, "/shop", "shop/cart", false, cart).unwrap();
    assert!(!stores.contains("shop/cart"));

    router.navigate("/shop");
    assert!(stores.contains("shop/cart"));
    stores
        .get::<Store<Cart>>("shop/cart")
        .unwrap()
        .patch(|c| c.items = 2);

    router.navigate("/shop/cart");
    assert_eq!(
        stores
            .get::<Store<Cart>>("shop/cart")
            .unwrap()
            .state()
            .items,
        2,
        "moving inside the route keeps the module and its state"
    );

    router.navigate("/about");
    assert!(
        !stores.contains("shop/cart"),
        "leaving the route removes it"
    );

    router.navigate("/shop");
    assert_eq!(
        stores
            .get::<Store<Cart>>("shop/cart")
            .unwrap()
            .state()
            .items,
        0
    );
}

#[test]
fn a_persisted_module_stays_after_the_route_is_left_and_prefixes_match_whole_segments() {
    let (router, stores) = (router("/shop"), Stores::new());
    scope_to_route(&router, &stores, "/shop", "shop/cart", true, cart).unwrap();
    assert!(
        stores.contains("shop/cart"),
        "the router was already inside the route"
    );
    router.navigate("/about");
    assert!(stores.contains("shop/cart"), "persist keeps it");

    let other = Stores::new();
    let router2 = self::router("/");
    scope_to_route(&router2, &other, "/shop", "s", false, || 1_u8).unwrap();
    router2.navigate("/shopping");
    assert!(!other.contains("s"), "/shopping is not under /shop");
}

#[test]
fn a_bad_id_is_an_error_at_setup() {
    let (router, stores) = (router("/"), Stores::new());
    assert_eq!(
        scope_to_route(&router, &stores, "/shop", "bad id", false, || 1_u8).unwrap_err(),
        StateError::BadId("bad id".into())
    );
}
