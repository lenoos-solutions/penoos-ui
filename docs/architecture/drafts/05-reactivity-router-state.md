# 05 — Reactivity, Router and State

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. Reactive core (`penoos-reactive`)

### 1.1 Primitives

| Primitive  | Purpose                                                | Notes                                             |
|------------|--------------------------------------------------------|---------------------------------------------------|
| `signal`   | Mutable source of truth                                | `get`, `set`, `update`, `with`; `Copy` handles via arena |
| `memo`     | Cached derived value                                   | Recomputes lazily; skips propagation if value equal |
| `effect`   | Side effect tied to dependencies                       | Runs after batch flush; disposed with owner        |
| `resource` | Async source keyed by a signal                         | States: `Idle`, `Loading`, `Ready(T)`, `Failed(E)` |
| `store`    | Nested reactive object                                 | Derive macro creates per-field signals             |
| `batch`    | Groups writes into one flush                           | Used by event handlers and router transitions      |
| `untrack`  | Reads without subscribing                              | For side reads inside effects                      |

### 1.2 Propagation algorithm

- Push-dirty, pull-value: writes mark dependents dirty, then effects run in one flush.
- Each node stores a version. Memos compare new and old values before notifying their subscribers, which stops unnecessary work.
- Cycles are detected in debug builds and reported with the node name.
- Flush order is topological, so an effect never sees a glitch (a half-updated state).

### 1.3 Arena and handles

Nodes live in a per-runtime arena. Signal handles are small `Copy` indexes with a generation counter, so a disposed handle is detected rather than becoming a dangling reference. This avoids `Rc<RefCell<..>>` cycles in user code and keeps the API ergonomic.

### 1.4 Ownership

```text
fn Counter() -> View {
    let count = signal(0);                 // owned by the component scope
    effect(move || log(count.get()));     // disposed with the component
    view! { <button on:click=move |_| count.update(|c| *c += 1)>{count}</button> }
}
```

Scopes are a tree. Disposing a parent disposes all children. The router, error boundaries, and `Show`/`For` blocks create child scopes.

## 2. Components and context

- Props: typed struct with `#[derive(Props)]`, with optional fields and defaults.
- Children and slots: `children: View` or named slots as typed fields.
- Context: `provide_context::<T>(value)` and `use_context::<T>()`, resolved through the owner tree. Missing context returns a typed error, not a panic.
- Error boundary: a component that catches errors from its subtree and renders a fallback. Web catches panics through `catch_unwind` where the target supports it, and always catches errors returned from `Result`-based resources.

## 3. Stores and global state

Three levels of state, chosen by scope:

| Level      | Tool                           | Example                              |
|------------|--------------------------------|--------------------------------------|
| Local      | `signal` in a component        | Dropdown open state                  |
| Shared     | `store` provided via context   | Current user, cart                   |
| Global     | `global_store` (singleton, lazily created per runtime) | Theme, feature flags, locale |

Persistence is an adapter, not part of the store. A store can be bound to `KeyValueStore` (see [04-platform-and-web-apis.md](./04-platform-and-web-apis.md) §3.6) to persist and restore state, with a version and migration hook.

Stores support:

- Field-level subscriptions. Reading `user.name` subscribes only to `name`.
- Transactions (`batch`) for multi-field writes.
- Devtools snapshots (dev only) for time-travel debugging (P2).

No hidden global state. A global store must be registered explicitly, and tests can create an isolated runtime per test.

## 4. Router (`penoos-router`)

### 4.1 Route definition

```text
let routes = routes! {
    "/"              => Home,
    "/users"         => Users {
        "/:id"       => UserDetail (loader = load_user),
        "/:id/edit"  => UserEdit  (guard = require_auth),
    },
    "/*"             => NotFound,
};
```

- Nested routes render into an outlet.
- Params are typed: `:id` becomes `u64` when declared as `:id<u64>`. Parsing failure goes to the route's error view.
- Query strings are parsed into a typed struct with the same validation layer.
- Named routes produce typed URLs (no string concatenation).

### 4.2 Navigation

- `navigate(path)`, `replace(path)`, and `Link` component.
- Transitions are async: loaders run, guards run, then the new scope mounts and the old one is disposed.
- Pending navigation is cancelled when a newer navigation starts (no race conditions).
- Scroll restoration and focus management are provided by default and can be turned off.

### 4.3 Guards and loaders

- **Guard**: `fn(&RouteContext) -> Result<(), Redirect>`. Runs before entering a route.
- **Loader**: async function that returns data for the route. Data is available through `use_route_data::<T>()`.
- Loaders run on the server during SSR and are serialized into the HTML for hydration, so the client does not refetch on first load.

### 4.4 Modes

| Mode        | Used by                | Behavior                                                |
|-------------|------------------------|---------------------------------------------------------|
| History     | web SPA, PWA, SSR      | `pushState` and `popstate`                              |
| Hash        | static hosting fallback | `#/path` routing                                        |
| Memory      | native and tests        | In-memory stack with back and forward                   |
| Static      | SSG                     | Enumerates routes at build time                         |

Native targets use memory routing and map platform back gestures to `back()`.

## 5. Data loading and server functions

- `resource(source, fetcher)` for client-side async data. It handles loading state, cancellation on source change, and error state.
- Server functions (`penoos-server-fn`): a function marked `#[server]` compiles to an RPC stub on the client and a handler on the server. Arguments and return values use the codec (JSON by default). Validation runs on both sides.
- Form handling: `action` with progressive enhancement (works without wasm when the server supports it).
- Caching: resources have a key and optional stale-time. Duplicate requests with the same key are deduplicated.

## 6. Optimistic updates and mutations

- `mutation(fn)` returns a handle with `pending`, `error`, and `value`.
- Optimistic writes apply to a store and roll back on error.
- Retries use the same backoff policy as fetch (see 04 §3.3).

## 7. Performance rules

- No re-render for signal writes outside the bound nodes.
- Keyed lists reuse nodes by key. Unkeyed lists are allowed but documented as slower.
- Large stores use field-level signals, not one signal for the whole object.
- Benchmarks (krausest-style js-framework-benchmark and a memory benchmark) run in CI nightly. Regression above 10 percent blocks release.

## 8. Testing

- Reactive core is tested with pure unit tests and property tests for propagation order (no glitches, no lost updates).
- Router is tested with the memory mode and a table of route cases (match, params, guards, redirects).
- Loader and SSR hydration tests verify that serialized data equals client-side data.
- Race tests: rapid navigation and source changes must not show stale data.

## 9. Open items

Register IDs: OQ-CORE-01 and OQ-CORE-02 in [20](./20-decisions-and-open-questions.md).

- Whether `resource` should integrate with an external query cache (decide later, not in 1.0).
- Persistence of router state across native app restarts (P2).
