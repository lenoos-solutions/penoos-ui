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

#[wasm_bindgen_test]
fn websocket_send_bytes_fails_when_not_open() {
    let socket =
        penoos_web_api::WebSocket::connect("ws://127.0.0.1:1/", |_| {}).expect("URL is valid");
    assert!(matches!(
        socket.send_bytes(&[1, 2, 3]),
        Err(penoos_web_api::SocketError::Send(_))
    ));
}

#[wasm_bindgen_test]
async fn reconnecting_socket_stops_after_policy_limit() {
    use std::cell::Cell;
    use std::rc::Rc;

    use penoos_web_api::{ReconnectPolicy, ReconnectingSocket, SocketEvent};

    let closes = Rc::new(Cell::new(0_u32));
    let counter = Rc::clone(&closes);
    // One retry at 1 ms, then give up. Port 1 refuses every attempt.
    let policy = ReconnectPolicy::new(1, 1, Some(1));
    let _socket = ReconnectingSocket::connect("ws://127.0.0.1:1/", policy, move |event| {
        if matches!(event, SocketEvent::Close { .. }) {
            counter.set(counter.get() + 1);
        }
    })
    .expect("URL is valid");

    // Browsers differ in how long a refused handshake takes to report, so poll with a deadline.
    for _ in 0..100 {
        if closes.get() >= 2 {
            break;
        }
        sleep_ms(20).await;
    }
    assert_eq!(closes.get(), 2, "one initial attempt plus one retry");
    sleep_ms(100).await;
    assert_eq!(closes.get(), 2, "no retries after the limit");
}

#[wasm_bindgen_test]
fn dom_creates_styles_and_queries_elements() {
    use penoos_web_api::{body, query, Element};

    let host = Element::create("div").expect("create div");
    host.set_attribute("data-penoos", "dom-test")
        .expect("attribute");
    host.set_text("hello");
    host.add_class("card").expect("class");
    assert_eq!(host.text().as_deref(), Some("hello"));
    assert_eq!(host.attribute("data-penoos").as_deref(), Some("dom-test"));
    assert!(host.has_class("card"));
    host.remove_class("card").expect("remove class");
    assert!(!host.has_class("card"));

    let root = Element::create("section").expect("section");
    root.set_attribute("id", "penoos-dom-test").expect("id");
    body().expect("body").append_child(&root).expect("append");
    assert!(query("#penoos-dom-test").expect("valid selector").is_some());
    assert!(query("[").is_err(), "invalid selector is an error");
    root.remove();
    assert!(query("#penoos-dom-test").expect("valid selector").is_none());
}

#[wasm_bindgen_test]
fn listener_stops_firing_after_drop() {
    use std::cell::Cell;
    use std::rc::Rc;

    use penoos_web_api::{Element, Listener};

    let target = Element::create("button").expect("button");
    let calls = Rc::new(Cell::new(0));
    let counter = Rc::clone(&calls);
    let listener = Listener::attach(target.raw(), "click", move |_| {
        counter.set(counter.get() + 1);
    })
    .expect("attach");
    target
        .raw()
        .dispatch_event(&web_sys::Event::new("click").unwrap())
        .unwrap();
    assert_eq!(calls.get(), 1);
    drop(listener);
    target
        .raw()
        .dispatch_event(&web_sys::Event::new("click").unwrap())
        .unwrap();
    assert_eq!(calls.get(), 1, "dropped listener must not fire");
}

#[wasm_bindgen_test]
async fn dropped_timeout_never_fires() {
    use std::cell::Cell;
    use std::rc::Rc;

    use penoos_web_api::Timeout;

    let fired = Rc::new(Cell::new(false));
    let flag = Rc::clone(&fired);
    let timer = Timeout::after(10, move || flag.set(true)).expect("timeout");
    drop(timer);
    sleep_ms(50).await;
    assert!(!fired.get());
}

#[wasm_bindgen_test]
fn history_push_replace_and_read_path() {
    use penoos_web_api::History;

    let history = History::current().expect("history");
    let original = history.path().expect("path");
    history.push("/penoos-history-test").expect("push");
    assert_eq!(history.path().expect("path"), "/penoos-history-test");
    history
        .replace("/penoos-history-replaced")
        .expect("replace");
    assert_eq!(history.path().expect("path"), "/penoos-history-replaced");
    history.replace(&original).expect("restore");
}

#[wasm_bindgen_test]
fn media_query_reports_match_state() {
    use penoos_web_api::MediaQuery;

    let everything = MediaQuery::new("(min-width: 0px)").expect("query");
    assert!(everything.matches());
    let nothing = MediaQuery::new("(max-width: 0px)").expect("query");
    assert!(!nothing.matches());
}

#[wasm_bindgen_test]
async fn indexed_db_round_trip_survives_commit() {
    use penoos_web_api::IndexedDb;

    let db = IndexedDb::open("penoos-web-api-test", "kv")
        .await
        .expect("open");
    db.put("alpha", "1").await.expect("put");
    db.put("beta", "2").await.expect("put");
    assert_eq!(db.get("alpha").await.expect("get").as_deref(), Some("1"));
    assert_eq!(db.get("missing").await.expect("get"), None);
    assert_eq!(db.keys().await.expect("keys"), vec!["alpha", "beta"]);
    db.delete("alpha").await.expect("delete");
    assert_eq!(db.get("alpha").await.expect("get"), None);
    db.delete("beta").await.expect("delete");
}
