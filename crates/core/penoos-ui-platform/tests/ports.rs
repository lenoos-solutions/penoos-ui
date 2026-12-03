//! Behaviour of the platform ports as seen through their fakes.

use penoos_ui_platform::fake::{FakeClock, FakeNetwork, MemoryStore};
use penoos_ui_platform::{
    Clock, KeyValueStore, Method, NetError, Network, Request, Response, StorageError,
};
use penoos_ui_runtime::block_on;
use std::time::Duration;

#[test]
fn clock_only_moves_forward_and_measures_elapsed_time() {
    let clock = FakeClock::new(100.0);
    clock.advance(-50.0);
    assert_eq!(clock.now_ms(), 100.0);
    clock.advance(1_500.0);
    assert_eq!(clock.elapsed_since(100.0), Duration::from_millis(1_500));
    assert_eq!(clock.elapsed_since(9_999.0), Duration::ZERO);
}

#[test]
fn store_round_trips_overwrites_and_lists_keys_in_order() {
    let store = MemoryStore::new();
    store.set("b", "2").unwrap();
    store.set("a", "1").unwrap();
    store.set("a", "one").unwrap();
    assert_eq!(store.get("a").as_deref(), Some("one"));
    assert_eq!(store.keys(), vec!["a", "b"]);
    store.remove("a");
    store.remove("missing");
    assert_eq!(store.get("a"), None);
}

#[test]
fn failing_store_keeps_its_previous_value() {
    let store = MemoryStore::new();
    store.set("draft", "kept").unwrap();
    store.fail_writes_with(Some(StorageError::QuotaExceeded));
    assert_eq!(store.set("draft", "lost"), Err(StorageError::QuotaExceeded));
    assert_eq!(store.get("draft").as_deref(), Some("kept"));
}

#[test]
fn network_records_requests_and_replays_queued_results() {
    let net = FakeNetwork::new();
    net.enqueue(Ok(Response {
        status: 201,
        body: "{}".to_owned(),
    }));
    net.enqueue(Err(NetError::Aborted));

    let mut first = Request::new(Method::Post, "/api/cart");
    first.body = Some("{\"sku\":1}".to_owned());
    let (ok, failed) = block_on(async {
        let ok = net.send(first.clone()).await;
        let failed = net.send(Request::new(Method::Get, "/api/cart")).await;
        (ok, failed)
    });

    assert!(ok.unwrap().is_success());
    assert_eq!(failed, Err(NetError::Aborted));
    assert_eq!(
        net.sent(),
        vec![first, Request::new(Method::Get, "/api/cart")]
    );
}

#[test]
fn unqueued_request_is_a_transport_error_not_a_panic() {
    let net = FakeNetwork::new();
    let result = block_on(net.send(Request::new(Method::Get, "/offline")));
    assert!(matches!(result, Err(NetError::Transport(_))));
}

#[test]
fn storage_errors_have_readable_messages() {
    assert_eq!(
        StorageError::Unavailable("disabled".into()).to_string(),
        "storage unavailable: disabled"
    );
}
