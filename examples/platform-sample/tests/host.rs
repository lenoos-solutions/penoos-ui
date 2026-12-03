//! Host tests for the sample logic, using the platform fakes.

use penoos_ui_platform::fake::{FakeNetwork, MemoryStore};
use penoos_ui_platform::{KeyValueStore, NetError, Response, StorageError};
use penoos_ui_platform_sample::{
    LoadError, PROFILE_KEY, SOCKET_LOG_KEY, Source, load_profile, log_socket_event,
};
use penoos_ui_runtime::block_on;

fn ok(body: &str) -> Result<Response, NetError> {
    Ok(Response {
        status: 200,
        body: body.to_owned(),
    })
}

#[test]
fn fresh_response_is_cached_for_later_offline_use() {
    let net = FakeNetwork::new();
    let store = MemoryStore::new();
    net.enqueue(ok("{\"name\":\"ada\"}"));

    let loaded = block_on(load_profile(&net, &store, "/me")).expect("loaded");

    assert_eq!(loaded.source, Source::Network);
    assert_eq!(loaded.body, "{\"name\":\"ada\"}");
    assert_eq!(
        store.get(PROFILE_KEY).as_deref(),
        Some("{\"name\":\"ada\"}")
    );
}

#[test]
fn transport_failure_falls_back_to_cache() {
    let net = FakeNetwork::new();
    let store = MemoryStore::new();
    net.enqueue(ok("cached"));
    block_on(load_profile(&net, &store, "/me")).expect("first load");

    net.enqueue(Err(NetError::Transport("offline".to_owned())));
    let loaded = block_on(load_profile(&net, &store, "/me")).expect("cache fallback");

    assert_eq!(loaded.source, Source::Cache);
    assert_eq!(loaded.body, "cached");
}

#[test]
fn server_error_falls_back_to_cache() {
    let net = FakeNetwork::new();
    let store = MemoryStore::new();
    store.set(PROFILE_KEY, "cached").expect("seed");

    net.enqueue(Ok(Response {
        status: 503,
        body: String::new(),
    }));
    let loaded = block_on(load_profile(&net, &store, "/me")).expect("cache fallback");

    assert_eq!(loaded.source, Source::Cache);
}

#[test]
fn failure_without_cache_is_reported() {
    let net = FakeNetwork::new();
    let store = MemoryStore::new();
    net.enqueue(Ok(Response {
        status: 500,
        body: String::new(),
    }));

    let error = block_on(load_profile(&net, &store, "/me")).expect_err("no cache");

    assert_eq!(error, LoadError::Status(500));
}

#[test]
fn full_storage_does_not_hide_a_fresh_response() {
    let net = FakeNetwork::new();
    let store = MemoryStore::new();
    store.fail_writes_with(Some(StorageError::QuotaExceeded));
    net.enqueue(ok("fresh"));

    let loaded = block_on(load_profile(&net, &store, "/me")).expect("loaded");

    assert_eq!(loaded.source, Source::Network);
    assert_eq!(loaded.body, "fresh");
}

#[test]
fn socket_log_keeps_event_order() {
    let store = MemoryStore::new();
    log_socket_event(&store, "open").expect("write");
    log_socket_event(&store, "close").expect("write");

    assert_eq!(store.get(SOCKET_LOG_KEY).as_deref(), Some("open\nclose"));
}
