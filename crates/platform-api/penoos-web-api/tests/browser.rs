//! Browser tests. They run in headless Chrome through `wasm-bindgen-test-runner`.
#![cfg(target_arch = "wasm32")]

use penoos_platform::{Clock, KeyValueStore, Method, NetError, Network, Request};
use penoos_web_api::{FetchNetwork, WebClock, WebStorage};
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn clock_never_goes_backwards() {
    let clock = WebClock;
    let first = clock.now_ms();
    let second = clock.now_ms();
    assert!(first >= 0.0);
    assert!(second >= first);
}

#[wasm_bindgen_test]
fn local_storage_round_trip() {
    let store = WebStorage::local().expect("localStorage is available");
    store.set("penoos-web-api-test", "value").expect("set");
    assert_eq!(store.get("penoos-web-api-test").as_deref(), Some("value"));
    assert!(store.keys().contains(&"penoos-web-api-test".to_string()));
    store.remove("penoos-web-api-test");
    assert_eq!(store.get("penoos-web-api-test"), None);
}

#[wasm_bindgen_test]
async fn fetch_reads_body_from_data_url() {
    let response = FetchNetwork
        .send(Request::new(Method::Get, "data:text/plain,penoos"))
        .await
        .expect("data URL fetch succeeds");
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "penoos");
}

#[wasm_bindgen_test]
async fn fetch_reports_invalid_url_as_transport_error() {
    let error = FetchNetwork
        .send(Request::new(Method::Get, "http://[::1"))
        .await
        .expect_err("malformed URL must fail");
    assert!(matches!(error, NetError::Transport(_)), "got {error:?}");
}
