# penoos-web-api

Browser adapters for the `penoos-platform` ports, built on `wasm-bindgen`.

| Item | Contents |
|------|----------|
| Clock | `WebClock` (`performance.now()`, monotonic) |
| Storage | `WebStorage::local()` and `WebStorage::session()`, with quota errors mapped to `StorageError::QuotaExceeded` |
| Network | `FetchNetwork` (`fetch` with headers, body, and abort mapping) |
| WebSocket | `WebSocket::connect` (text frames, callback events, drop-based cleanup). Binary frames and the reconnect driver are pending |
| Reconnect | `ReconnectPolicy` (pure exponential backoff with a cap and attempt limit, runs on every target) |

Not yet implemented: DOM, events, timers, history, media, IndexedDB, binary WebSocket frames, and the reconnect driver.

## Running the browser tests

The browser adapters compile only for `wasm32-unknown-unknown`. `.cargo/config.toml` sets `wasm-bindgen-test-runner` as the runner, which needs a `chromedriver` that matches the installed Chrome major version on `PATH`.

```sh
cargo test -p penoos-web-api --lib                                   # host: backoff policy
cargo test -p penoos-web-api --target wasm32-unknown-unknown --test browser   # headless Chrome
```

Firefox is not covered yet. The local Firefox install is a broken snap, so Firefox is a documented gap.
