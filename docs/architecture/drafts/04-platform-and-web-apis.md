# 04 — Platform and Web APIs

| Field        | Value      |
|--------------|------------|
| Version      | 0.7.0      |
| Status       | Draft      |
| Last updated | 2026-12-01 |

This document defines the low-level, typed Rust API for browser and platform capabilities. It is the layer that lets users work with DOM elements, network protocols, storage, JSON, and validation directly, without going through the UI layer.

## 1. Goals

- Typed wrappers over `web-sys` that hide `JsValue` casts and expose Rust types and `Result`.
- Consistent error model across modules.
- Async APIs as `Future`s, with cancellation through drop or an explicit `AbortHandle`.
- Usable without the UI framework (a plain `penoos-ui-web-api` crate), and used by the framework through the same API.
- Testable: each module has a trait boundary so tests can run with fakes.

## 2. Module overview

| Module                | Scope                                                                     | Priority |
|-----------------------|---------------------------------------------------------------------------|----------|
| `dom`                 | Document, element queries, typed element handles, attributes, classes, styles, events, observers | P0 |
| `events`              | Typed event wrappers (pointer, keyboard, input, focus, custom), listener guard with drop-based removal | P0 |
| `fetch`               | HTTP client: request builder, headers, body types, streaming, abort, timeout, retry policy | P0 |
| `websocket`           | Client with state machine, reconnect policy with backoff, typed messages, ping | P0 |
| `webrtc`              | Peer connection, data channel, media tracks, ICE config, signalling trait   | P1       |
| `storage`             | `localStorage`, `sessionStorage`, IndexedDB, Cache Storage behind one trait | P0     |
| `json`                | Encode, decode, streaming parse, typed errors, optional serde integration  | P0       |
| `validate`            | Rules, composite schemas, field-level and form-level errors                 | P0       |
| `url`                 | URL and query builder, path params                                          | P0       |
| `timers`              | `set_timeout`, `set_interval`, `request_animation_frame`, cancel guards     | P0       |
| `observers`           | `IntersectionObserver`, `ResizeObserver`, `MutationObserver`               | P1       |
| `media`               | `matchMedia`, orientation, prefers-color-scheme, reduced motion            | P0       |
| `geolocation`, `notification`, `clipboard`, `share` | Permissioned device APIs                       | P2       |
| `service_worker`      | Registration, messaging, update flow (used by PWA)                         | P1       |
| `history`             | `pushState`, `replaceState`, `popstate` (used by router)                   | P0       |
| `performance`         | `performance.now`, marks, measures (see [15](./15-quality-security-accessibility.md) §4 for profiling and tracing) | P1 |
| `canvas`, `svg`, `cookie`, `location`, `navigation`, `speech`, `ai-local` | Extended APIs, each behind its own feature flag (see [12](./12-web-apis-extended.md)) | P1–P2 |

## 3. Design of key APIs

### 3.1 DOM

Elements are typed by tag. Queries return typed handles or `None`. Mutation methods are chainable and return `Result` only where the browser can fail.

```text
let input: HtmlInputElement = dom::query::<HtmlInputElement>("#name")?;
input.set_value("Ada");
input.class_list().add("is-valid")?;
input.style().set("color", "red")?;
```

Rules:

- No raw `JsValue` in the public API. Conversion is done inside the module.
- Handles are `!Send` on web, which matches the browser's single-threaded model.
- Element handles store the node reference only. They do not own the DOM node.

### 3.2 Events

```text
let _guard = button.on::<ClickEvent>(|e| { /* e.prevent_default() */ });
```

`_guard` removes the listener when dropped. This avoids the common leak of forgotten `removeEventListener` calls.

### 3.3 Fetch

```text
let user: User = Request::get("/api/users/1")
    .timeout(Duration::from_secs(10))
    .header("accept", "application/json")
    .send()
    .await?
    .json::<User>()
    .await?;
```

- Body types: text, bytes, JSON (through `json`), form data, `Blob`, and streams.
- Abort: `AbortHandle` or drop-to-cancel for the request future.
- Retry: a policy trait with default exponential backoff, applied only to idempotent methods unless configured.
- Errors: `FetchError` with variants `Network`, `Timeout`, `Aborted`, `Status { code, body }`, `Decode`.

### 3.4 WebSocket

- States: `Connecting`, `Open`, `Closing`, `Closed`, exposed as a signal in the reactive layer.
- Reconnect: a backoff policy with jitter and a maximum attempt count. Reconnect emits events so the UI can show status.
- Messages: text and binary. Typed messages go through a codec trait (JSON or a custom codec).
- Heartbeat: optional ping and pong timeout.

### 3.5 WebRTC (P1)

- `PeerConnection` with offer and answer helpers, ICE candidate handling, and connection state.
- `DataChannel` with typed messages and backpressure signal.
- Media: local and remote tracks as streams, with device selection.
- Signalling is a trait. The framework does not pick a server. An example uses WebSocket as signalling.

### 3.6 Storage

```text
trait KeyValueStore {
    fn get<T: Decode>(&self, key: &str) -> Result<Option<T>, StorageError>;
    fn set<T: Encode>(&self, key: &str, value: &T) -> Result<(), StorageError>;
    fn remove(&self, key: &str) -> Result<(), StorageError>;
}
```

- Implementations: `LocalStorage`, `SessionStorage`, `IndexedDb` (async), `CacheStorage` (async, used by PWA), and `MemoryStore` (tests and SSR).
- Quota errors are typed (`StorageError::QuotaExceeded`).
- Versioned values: an optional schema version with a migration hook.
- Storage for personal data follows the consent and retention rules in [12](./12-web-apis-extended.md) §1 and §4. Cookies and storage are never written before the user consents where the law requires it.

### 3.7 JSON

- Core encoder and decoder with no dependency. Supports the JSON data model, string escaping, and numbers with explicit precision choices.
- Derive macro for structs and enums, behind the `serde` feature, which delegates to serde. Without the feature, a small derive in `penoos-ui-macros` covers plain structs.
- Streaming parser for large payloads (P1).
- Errors carry a path (`$.items[3].price`) for good messages.

Decision for serde integration is tracked as D3 in [11-recommendations-and-decisions.md](./11-recommendations-and-decisions.md).

### 3.8 Validation

```text
let schema = Schema::object()
    .field("email", Rule::string().email().required())
    .field("age", Rule::integer().range(18..=120));

let result: Result<Valid<UserForm>, ValidationErrors> = schema.validate(&input);
```

- Rules are composable and return a list of field errors, not the first error only.
- Same schema runs on client and server. Server functions reject invalid input with the same errors.
- Custom rules implement a `Rule` trait and register through the plugin API.
- Messages are keys, translated by the i18n hook.
- Errors are addressed by path and returned as a nested tree that mirrors the submitted data (`result.products[3].name.errors`). Each `FieldError` carries `code`, `type`, `field`, and `message`. The client and server share this shape. The full model is in [07](./07-ui-components-and-styling.md) §9.2.

### 3.9 Timers and document keys

Two ports in `penoos-ui-platform` (core layer, std only) give components timers and document-level key presses without a renderer call:

```text
trait Timers   { fn set_timeout(&self, delay, callback) -> TimerId; fn clear_timeout(&self, id); }
trait Keyboard { fn listen(&self, handler: FnMut(&KeyPress)) -> KeyListenerId; fn unlisten(&self, id); }
```

A component receives a port through a prop, not through global state: `toast.auto_dismiss(timers, after)` and `command_palette.shortcut(keyboard)`. `penoos-ui-web-api` implements both over `setTimeout` and the document `keydown` event. `FakeTimers` (virtual time) and `FakeKeyboard` (synthetic presses) in `penoos-ui-platform::fake` drive tests. A key press carries no `prevent_default`, so a listener cannot cancel the browser's default action. A third port, `Pointer`, delivers document presses with their target node. Its `contains(container, node)` method answers whether a press landed inside a component, so the core stays independent of the backend's node type: the trait is generic over `Target`, and the web adapter uses `Node`. `FakePointer` declares containment with `attach`. `listen_drag` reports pointer moves and the release (`Drag::Move`, `Drag::End`) for drags such as column resizing. The web adapter feeds it from the document `pointermove` and `pointerup` events, and a press still starts a drag only where the listener decides to. `listen_focus` reports the node that gains focus anywhere in the document (`focusin`), so dialogs, sheets, and menus can close or keep focus inside when focus moves outside them. `KeyPress` carries `composing`, which is true while an input method is composing text, so a listener can leave an IME key press alone.

## 4. Error model

Each module defines its own error enum. The facade crate exposes `penoos::Error` with a `From` conversion for each. Every error implements `Display`, `std::error::Error`, and a stable `code()` method for logs and telemetry.

## 5. Concurrency and async

- Single-threaded on web (`wasm32-unknown-unknown`). Futures use `spawn_local`.
- Native backends use the platform's event loop. Async work runs on a minimal executor provided by `penoos-ui-runtime`, with an adapter for `tokio` as an optional feature.
- No thread-safety assumptions in web APIs. `Send` bounds appear only in native-facing traits.

## 6. Testing strategy for platform APIs

| Level            | Method                                                            |
|------------------|--------------------------------------------------------------------|
| Unit             | Pure logic (JSON, validation, URL building, backoff) with `cargo test`. |
| Browser          | `wasm-bindgen-test` in headless Chrome or Firefox for DOM, storage, fetch. |
| Fakes            | Trait-based fakes for fetch, WebSocket, and storage in app tests.   |
| Contract         | Each `KeyValueStore` implementation runs the same contract test suite. |
| Interop          | Server functions round-trip with the native server in an integration test. |

## 7. Security considerations

- Storage APIs do not store secrets by default. The docs recommend HTTP-only cookies for auth tokens.
- Fetch and WebSocket accept absolute URLs only through an explicit allowlist when used from SSR to avoid SSRF through user input.
- JSON parsing limits depth and size by default.
- Validation errors never echo raw secrets back to the client.

## 8. Open items

Register IDs: OQ-WEB-01 and OQ-WEB-02 in [20](./20-decisions-and-open-questions.md).

- OQ-WEB-01 (decided): `penoos-ui-web-api` exposes concrete typed handles as the public API. One sealed marker trait, `Element`, is exported for generic bounds only. Downstream crates cannot implement it. Native backends use an internal trait behind the same handles, so the D2 outcome does not change the public API. D4 does not affect it.
- Scope of WebRTC signalling helpers in 1.0 (OQ-WEB-02, accepted: minimal helpers, signalling app-owned).

## 9. Change log for this document

| Version | Date       | Change |
|---------|------------|--------|
| 0.7.0   | 2026-12-01 | Focus-in listener (`listen_focus`) on the Pointer port, and `KeyPress::composing` for IME composition. |
| 0.6.0   | 2026-12-01 | Pointer drag events (`listen_drag`, `Drag::Move` and `Drag::End`) added to the Pointer port (section 3.9). |
| 0.5.0   | 2026-12-01 | Pointer port added (section 3.9): document presses with a target, and containment for outside-press handling. |
| 0.4.0   | 2026-12-01 | Timers and document keys ports added as prop-injected traits (section 3.9). |
| 0.3.1   | 2026-11-29 | OQ-WEB-01 decided: concrete typed handles plus a sealed `Element` marker trait (register 20 v0.11.0). |
| 0.3.0   | 2026-11-28 | Previous revision. |

