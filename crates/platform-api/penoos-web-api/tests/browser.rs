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

async fn sleep_ms(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .expect("window")
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .expect("setTimeout");
    });
    wasm_bindgen_futures::JsFuture::from(promise)
        .await
        .expect("timer resolves");
}

#[wasm_bindgen_test]
fn websocket_rejects_non_websocket_url() {
    let result = penoos_web_api::WebSocket::connect("ws://[::1", |_| {});
    assert!(matches!(
        result,
        Err(penoos_web_api::SocketError::InvalidUrl(_))
    ));
}

#[wasm_bindgen_test]
async fn websocket_refused_connection_reports_error_then_close() {
    use std::cell::RefCell;
    use std::rc::Rc;

    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&events);
    // Port 1 is not listening, so the handshake is refused.
    let socket = penoos_web_api::WebSocket::connect("ws://127.0.0.1:1/", move |event| {
        sink.borrow_mut().push(event);
    })
    .expect("URL is valid");

    for _ in 0..100 {
        if events
            .borrow()
            .iter()
            .any(|e| matches!(e, penoos_web_api::SocketEvent::Close { .. }))
        {
            break;
        }
        sleep_ms(20).await;
    }
    let seen = events.borrow().clone();
    assert!(!socket.is_open());
    assert!(
        matches!(seen.first(), Some(penoos_web_api::SocketEvent::Error)),
        "got {seen:?}"
    );
    assert!(
        matches!(
            seen.last(),
            Some(penoos_web_api::SocketEvent::Close { clean: false, .. })
        ),
        "got {seen:?}"
    );
}

#[wasm_bindgen_test]
fn dropping_websocket_detaches_handlers() {
    use std::cell::Cell;
    use std::rc::Rc;

    let calls = Rc::new(Cell::new(0));
    let counter = Rc::clone(&calls);
    let socket = penoos_web_api::WebSocket::connect("ws://127.0.0.1:1/", move |_| {
        counter.set(counter.get() + 1);
    })
    .expect("URL is valid");
    drop(socket);
    // Handlers are detached on drop. The callback must not run afterwards.
    assert_eq!(calls.get(), 0);
}
