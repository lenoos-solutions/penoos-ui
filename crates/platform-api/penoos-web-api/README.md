# penoos-web-api

Browser adapters for the `penoos-platform` ports, built on `wasm-bindgen`.

| Item | Contents |
|------|----------|
| Clock | `WebClock` (`performance.now()`, monotonic) |
| Storage | `WebStorage::local()` and `WebStorage::session()`, with quota errors mapped to `StorageError::QuotaExceeded` |
| Network | `FetchNetwork` (`fetch` with headers, body, and abort mapping) |
| WebSocket | `WebSocket` (text and binary frames, callback events, drop-based cleanup) |
| Reconnect | `ReconnectPolicy` (exponential backoff with a cap and attempt limit) and `ReconnectingSocket` (socket plus policy, timer-driven retries, `close()` stops retries) |
| IndexedDB | `IndexedDb` (`open`, `get`, `put`, `delete`, `keys`; string keys and values; writes resolve on transaction commit) |
| DOM | `document`, `body`, `query`, and `Element` (class, attribute, and style helpers) |
| Events | `Listener::attach` (removed on drop) |
| Timers | `Timeout::after` and `Interval::every` (cancelled on drop) |
| History | `History` (`current`, `path`, `push`, `replace`, `on_pop`) |
| Media | `MediaQuery` (`matches`, `on_change`) |
| Errors | `WebError` (`Missing`, `Js`) and `SocketError` |

The adapters target `wasm32-unknown-unknown` only. Each one is a thin wrapper over `web-sys`, and each owns its JavaScript closures so that dropping the Rust value detaches them.

Known gaps:

- Binary receive (`SocketEvent::Binary`) has no browser test, because the test setup has no echo server. Binary send is only tested on a closed socket.
- Cleanup from inside a callback is not supported. Dropping a `WebSocket` or `Timeout` inside its own callback can invalidate the closure, so schedule the drop for a later task.

## Running the browser tests

The browser adapters compile only for `wasm32-unknown-unknown`. `.cargo/config.toml` sets `wasm-bindgen-test-runner` as the runner. Chrome needs a `chromedriver` that matches the installed Chrome major version on `PATH`. Firefox needs `GECKODRIVER` pointing at a geckodriver binary.

```sh
cargo test -p penoos-web-api --lib                                                  # host: backoff policy
PATH="$HOME/.local/bin:$PATH" cargo test -p penoos-web-api --target wasm32-unknown-unknown --test browser   # headless Chrome
GECKODRIVER=/snap/bin/geckodriver cargo test -p penoos-web-api --target wasm32-unknown-unknown --test browser  # headless Firefox
```

Firefox note: the local install is a snap, and the wasm-bindgen runner panics when it tears down the snap-confined geckodriver (`PermissionDenied` on `kill`). All 15 tests pass before that panic, so the non-zero exit comes from the environment and not from a failed test.
