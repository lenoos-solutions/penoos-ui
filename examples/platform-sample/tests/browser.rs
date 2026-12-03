//! Browser tests for the sample. They use the real fetch, storage, and socket adapters.
#![cfg(target_arch = "wasm32")]

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_platform::KeyValueStore;
use penoos_ui_platform_sample::{
    PROFILE_KEY, SOCKET_LOG_KEY, Source, load_profile, log_socket_event,
};
use penoos_ui_web_api::{
    FetchNetwork, ReconnectPolicy, ReconnectingSocket, SocketEvent, WebStorage,
};
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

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
async fn profile_is_cached_then_served_offline() {
    let store = WebStorage::local().expect("localStorage");
    store.remove(PROFILE_KEY);

    let online = load_profile(&FetchNetwork, &store, "data:text/plain,ada")
        .await
        .expect("fetched");
    assert_eq!(online.source, Source::Network);
    assert_eq!(online.body, "ada");
    assert_eq!(store.get(PROFILE_KEY).as_deref(), Some("ada"));

    // Port 1 refuses connections, which simulates being offline.
    let offline = load_profile(&FetchNetwork, &store, "http://127.0.0.1:1/me")
        .await
        .expect("cache fallback");
    assert_eq!(offline.source, Source::Cache);
    assert_eq!(offline.body, "ada");

    store.remove(PROFILE_KEY);
}

#[wasm_bindgen_test]
async fn socket_failures_are_logged_to_session_storage() {
    let session = WebStorage::session().expect("sessionStorage");
    session.remove(SOCKET_LOG_KEY);

    let closes = Rc::new(Cell::new(0_u32));
    let counter = Rc::clone(&closes);
    let policy = ReconnectPolicy::new(1, 1, Some(1));
    let _socket = ReconnectingSocket::connect("ws://127.0.0.1:1/", policy, move |event| {
        if let SocketEvent::Close { .. } = event {
            counter.set(counter.get() + 1);
            let store = WebStorage::session().expect("sessionStorage");
            log_socket_event(&store, "close").expect("log write");
        }
    })
    .expect("URL is valid");

    for _ in 0..100 {
        if closes.get() >= 2 {
            break;
        }
        sleep_ms(20).await;
    }
    assert_eq!(closes.get(), 2);
    assert_eq!(session.get(SOCKET_LOG_KEY).as_deref(), Some("close\nclose"));

    session.remove(SOCKET_LOG_KEY);
}
