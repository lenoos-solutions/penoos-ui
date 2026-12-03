# 05 — Reactivity, Router and State

| Field        | Value      |
|--------------|------------|
| Version      | 0.6.16     |
| Status       | Draft      |
| Last updated | 2026-11-29 |

## 1. Reactive core (`penoos-ui-reactive`)

### 1.1 Primitives

| Primitive  | Purpose                                                | Notes                                             |
|------------|--------------------------------------------------------|---------------------------------------------------|
| `signal`   | Mutable source of truth                                | `get`, `set`, `update`, `with`; `Copy` handles via arena |
| `memo`     | Cached derived value (computed)                        | Recomputes lazily; skips propagation if value equal |
| `effect`   | Side effect tied to dependencies (auto-tracked)        | Runs after batch flush; disposed with owner        |
| `watch`    | Side effect on an explicit source, with old and new values | `immediate` option; runs after batch flush by default |
| `resource` | Async source keyed by a signal                         | States: `Idle`, `Loading`, `Ready(T)`, `Failed(E)` |
| `store`    | Nested reactive object                                 | Derive macro creates per-field signals; see §3     |
| `batch`    | Groups writes into one flush                           | Used by event handlers and router transitions      |
| `flush`    | Runs pending effects and watchers now, then returns    | Used in tests and after programmatic writes        |
| `untrack`  | Reads without subscribing                              | For side reads inside effects                      |

### 1.5 Vue-style concept mapping

The framework keeps Vue's mental model (reactive refs, computed values, props down and events up, directives, slots, Pinia-style stores) with Rust types and compile-time checks. Each row names the concept and where this document defines it.

| Vue concept                 | Penoos concept                          | Section |
|-----------------------------|-----------------------------------------|---------|
| `ref`                       | `signal`                                | 1.1     |
| `reactive`                  | `store` (field-level signals)           | 3       |
| `computed`                  | `memo`                                  | 1.1     |
| `watch`, `watchEffect`      | `watch`, `effect`                       | 1.1, 10 |
| `nextTick`                  | `flush()`                               | 1.1     |
| `defineProps`              | `#[derive(Props)]`                      | 2.1     |
| `emit`                      | typed event callbacks                   | 2.3     |
| `v-bind`, `:attr`           | `bind:attr`, `attr={expr}`              | 2.2, 9  |
| `v-model`                   | `model:prop`                            | 2.4     |
| `v-on`, `@event`            | `on:event`                              | 9.2     |
| `v-if`, `v-show`, `v-for`   | `if`, `show`, `for`                     | 9.2     |
| `v-slot`, `<slot>`          | `slot:name`, `Slot`, `ScopedSlot<T>`    | 2.5     |
| `v-*` custom directive      | `Directive` trait with `use:name`       | 9.3     |
| `provide` / `inject`        | `provide_context` / `use_context`       | 2       |
| `onMounted`, `onUnmounted`  | `on_mount`, `on_cleanup`                | 10      |
| `defineStore` (Pinia)       | `define_store`                          | 3.1     |
| Pinia modules                | `StoreModule` and `Stores` registry     | 3.2     |
| `pinia-plugin-persistedstate` | `persist` (`penoos-ui-state`)            | 11      |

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

## 2. Components, props, bindings and slots

### 2.1 Props

- Declared with `#[derive(Props)]` on a typed struct. A field is required unless it is `Option<T>` or has `#[prop(default = ...)]`.
- Implementation status (Phase 3 step 2): `#[derive(Props)]` generates a `<Name>Builder` whose `build()` returns `PropsError` for the first missing required prop. Validation is added in step 7 with `#[prop(validate = fn)]`, where `fn(&T) -> Result<(), String>`. Step 7 also adds `Prop<T>` (read-only, `get` and `with`) and `Model<T>` (adds `set`) in `penoos-ui-view` (`prop.rs`). A props field can be either type, and reactive updates reach it through the parent's signal. The `model:` macro syntax is still open.
- Implementation status (Phase 3 step 3): `show`, `switch`, and `for_each` in `penoos-ui-view`. Each branch or item is built in its own scope, and the scope is disposed when the branch or item is removed. `for_each` keys items by a unique key, rebuilds an item whose value changed, and keeps the node of an unchanged item. Reordering re-inserts retained nodes, which is O(n) per update. Macro syntax (`<Show>`, `<For>`) follows in step 6.
- Implementation status (Phase 3 step 4): `boundary` in `penoos-ui-view` catches a panic from the synchronous build of a subtree. The boundary disposes that subtree's scope and renders a fallback that receives the message. Panics in effects that run later are not caught here. Those errors are returned as `Result` values by the data source.
- Implementation status (Phase 3 step 5): `penoos-ui-backend-web` implements `Renderer` over `web-sys`. Event handlers are `FnMut()`, and the renderer stores each closure with its target and event name. When `remove_child` detaches a subtree, it calls `removeEventListener` for every listener inside that subtree and drops the closure. A browser test checks the release. Cleanup on scope disposal, which would also cover nodes removed without `remove_child`, follows in step 7.
- Implementation status (Phase 3 step 6): `view!` accepts `<Show when={expr}>` and `<For each={items} key={|item| key} item="name">`. Both are direct children of an element and take exactly one child. They expand to `show` and `for_each`. Compile-fail `trybuild` cases and behavior tests cover them. Expansion snapshots are not used.
- Each prop reaches the child as a read-only `Prop<T>` handle (`get`, `with`). It has no `set`, so a child cannot write a prop. This is the compile-time form of one-way data flow.
- Props are reactive. When the parent's value changes, only the bindings that read the prop update; the child is not re-created.
- `#[prop(validate = rule)]` uses the rules in `penoos-ui-validate`. In dev, a failed rule logs a warning with the component name. In release, a declared default is used; without a default, the error goes to the nearest error boundary.

### 2.2 One-way binding (parent to child)

- In `view!`, `title={expr}` (or `bind:title={expr}`) passes an expression. Every signal read in `expr` is tracked, and only the bound attribute or prop updates.
- Data flows down. A child reads its props and never writes to parent state. Changes travel back only as events (2.3) or two-way model updates (2.4).

### 2.3 Events (child to parent)

- Events are typed callbacks declared on the component, for example `#[emits] save: Event<Draft>`. The parent listens with `on:save=handler`.
- The child calls `emit.save(payload)`. Event names are checked at compile time; there are no string names.

### 2.4 Two-way binding and `v-model`

Two-way binding is a one-way binding plus a write-back event. It is not a shared mutable reference.

- **Element**: `model:value=name`, where `name` is an `RwSignal<String>`. It expands to a one-way `bind:value` read plus an `on:input` write. Modifiers: `.trim`, `.number`, `.lazy` (write on change instead of on input).
- **Component**: `<TextField model=name />` expands to a `value` prop plus an `update:value` event. A component can choose its own model with `#[model(prop = "checked", event = "update:checked")]`.
- **Several models**: `model:title=title model:body=body` on one component, each with its own prop and event.
- The parent must pass a writable handle (`RwSignal<T>`). Passing a read-only `Signal<T>` to `model` is a compile error.

### 2.5 Slots

- **Default slot**: `children: Slot`. A `Slot` is a closure that returns a `View`. The content is written between the component's tags.
- **Named slots**: `#[slot] header: Slot`. The parent targets it with `slot:header` on a child element.
- **Scoped slots**: `#[slot] row: ScopedSlot<User>`. The child supplies data and the parent binds it with `slot:row="user"`.
- **Fallback**: `#[slot(fallback = view!{...})]` renders when the parent gives no content. `Slot::is_provided()` lets a component branch on whether a slot was filled.
- **Implemented (Phase 3)**: `Slot<R>` and `ScopedSlot<R, T>` hold the builder closure. Named slots are separate fields. `Slot::render_or` supplies a fallback. A slot builds one node, so several nodes go in one wrapper element. The `slot:name` template syntax and `#[slot]` attribute wait for component tags in `view!`.
- **Scope**: reactive reads inside slot content belong to the parent's owner scope. Disposing the parent disposes them. A child changes parent state only through events or `model`.

### 2.6 Context and error boundary

- Context: `provide_context::<T>(value)` and `use_context::<T>()`, resolved through the owner tree. Missing context returns a typed error, not a panic.
- Error boundary: a component that catches errors from its subtree and renders a fallback. Web catches panics through `catch_unwind` where the target supports it, and always catches errors returned from `Result`-based resources.

## 3. Stores and global state

Three levels of state, chosen by scope:

| Level      | Tool                           | Example                              |
|------------|--------------------------------|--------------------------------------|
| Local      | `signal` in a component        | Dropdown open state                  |
| Shared     | `store` provided via context   | Current user, cart                   |
| Global     | `global_store` (singleton, lazily created per runtime) | Theme, feature flags, locale |

Persistence is an adapter, not part of the store. Section 11 defines how a store is bound to `KeyValueStore` (see [04-platform-and-web-apis.md](./04-platform-and-web-apis.md) §3.6) to persist, restore, and recover state, with a version and migration hook.

Stores support:

- Field-level subscriptions. Reading `user.name` subscribes only to `name`.
- Transactions (`batch`) for multi-field writes.
- Devtools snapshots (dev only) for time-travel debugging (P2).

No hidden global state. A global store must be registered explicitly, and tests can create an isolated runtime per test.

### 3.1 Store definition (Pinia-style)

A store has four parts: `state` (signals), `getters` (memos), `actions` (the only way to write), and an identifier. Stores are defined once and used through a typed handle.

```text
#[derive(Default, Clone, Store)]
struct CartState {
    items: Vec<CartItem>,
    coupon: Option<String>,
}

let cart = define_store("cart", CartState::default)
    .getter("total", |s| s.items.iter().map(|i| i.price).sum::<Money>())   // memo
    .action("add", |s, item: CartItem| s.items.push(item))                 // batched write
    .action_async("checkout", |s, api: Api| async move {                   // may return Result
        api.submit(&s.items).await
    });

// Use in any component, anywhere under the registry:
let cart = use_store::<CartState>("cart");
cart.total();                 // reactive read
cart.add(item);               // action
cart.patch(|s| s.coupon = None);   // multi-field transaction (one flush)
cart.reset();                 // back to the definition's default
cart.subscribe(|s| log(s));   // observe every committed change
```

- Getters are memos. They cache their result and re-run only when a field they read changes.
- Actions are the single write path. Each action runs in one `batch`, so subscribers see one committed change. Every action is named, which lets plugins, persistence (section 11), and devtools refer to it.
- Components read state through getters or field handles and write through actions. Direct field writes from outside the store are not allowed.

### 3.2 Modular stores

- A **`StoreModule`** is a unit of state with its own id namespace (`cart/items`, `auth/session`). A module exposes only its getters and actions, not its fields.
- The root **`Stores`** registry composes modules: `stores.register(cart::module())`. Modules can be registered lazily, for example when a route loads (see §4.5), and removed when no longer needed.
- Modules depend on each other only through public getters and actions. A module that needs data from another module calls its action or getter through `use_store`. Two modules never write each other's fields.
- Each module can declare its own persistence and migration policy (section 11).
- The registry is an explicit value. Tests create an isolated registry per test, as in section 3.

Implementation (`penoos-ui-state`, Phase 4 step 7): `Stores` is the explicit registry. A module has a namespaced id (`cart/items`, validated before the module is built), is created inside its own scope, and `remove` disposes that scope, so its signals and effects go with it. `get::<T>(id)` returns the handle only for the type it was registered with. `provide_stores` and `use_stores` follow the provider contract. `scope_to_route(router, stores, prefix, id, persist, make)` registers a module when the router enters `prefix` (by whole segments) and removes it when the router leaves, unless `persist` is set. Persistence and migration policies (§11), plugins (§3.3) and lazy loading of module code are open.

### 3.3 Store plugins

- A `StorePlugin` observes the store lifecycle with `on_init`, `on_action(name, args)`, `on_commit(snapshot)`, and `on_reset`.
- Persistence, recovery (section 11), and devtools snapshots (P2) are plugins. A plugin cannot change state directly; it can only observe or request an action.
- Plugins are registered on the registry, so a store gets the same plugins in the app, in SSR, and in tests unless a test opts out.

## 4. Router (`penoos-ui-router`)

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

### 4.5 Vue-style router concepts

- **Outlet and links**: `RouterView` is the outlet from §4.1, and `RouterLink` is the `Link` from §4.2 with an active-state signal (`is_active`) for styling.
- **Typed route meta**: each route declares a typed `meta` struct (title, layout, required role). Guards and layouts read `meta` without string keys.
- **Global and per-route guards**: `before_each` and `after_each` run for every navigation. Per-route guards from §4.3 run after them. A leaving component can register `on_before_leave` (for example, to ask about unsaved changes) and cancel the navigation.
- **Lazy components**: `component = lazy(|| import_chunk())` loads a route's code on demand. The outlet shows a `Loading` state until the chunk is ready, and a failed load goes to the route's error view.
- **Reactive params**: when only params change (`/users/1` to `/users/2`), the same component stays mounted and its params are signals. Components use `watch(params.id, ...)` to reload data rather than remounting.
- **Keep-alive**: a route marked `keep_alive` keeps its owner scope and state when the user navigates away. The cache is bounded (default 5 routes, least recently used evicted). Evicted scopes are disposed.
- **Route-scoped store modules**: a route can register store modules on enter and remove them on leave (§3.2), unless the module is marked `persist` (§11). This keeps route-only state out of memory after the user leaves.
- **Route access**: `meta.access` is checked by a guard before the route is entered. A denied route redirects to its fallback. See [22](./22-providers-i18n-and-access.md) §6.2.

### 4.6 Named routes, patterns, and globs

Each route can have a stable name. Code uses the name and typed params, never a literal path.

```text
let user_detail = route! {
    name = "user.detail",
    path = "/users/:id<u64>",
    component = UserDetail,
};

router.add_route(user_detail)?;          // error if the name already exists
router.remove_route("user.detail");      // see removal rules below

let url = router.url_for("user.detail", UserDetailParams { id: 7 })?; // "/users/7"
```

Pattern syntax (matched in this priority order, highest first):

| Segment or pattern | Matches | Captured as | Example |
|--------------------|---------|-------------|---------|
| Static text        | Exact text | nothing | `/users` |
| `:name`            | One segment | `name` (typed with `<T>`) | `/users/:id<u64>` |
| `*.ext` or `file-?` | One segment with glob characters (`*`, `?`, `[abc]`, `{a,b}`) | nothing | `/files/*.pdf` |
| `**` or `*rest`    | Zero or more segments (glob across `/`) | `rest` as a path string | `/docs/**`, `/*` is shorthand for `/**` |

- A static segment beats `:name`, which beats a segment glob, which beats `**`. Ties between two routes that match the same URL shape are a registration error, not a silent first-match.
- `**` may appear only at the end of a pattern.
- Glob matching is case-sensitive and does not decode `%2F` into a path separator.
- Patterns compile at build time when declared with `routes!`. Runtime `add_route` compiles the same way and returns the same errors.

Removal rules:

- Removing a name unregisters its pattern. Children of a removed route are removed with it.
- If the current location matches a removed route, the router navigates to the fallback (`/`, or `meta.access.fallback` for access denial) with `replace`, not `push`.
- A navigation that is pending for a removed route is cancelled (same rule as §4.2).
- Named routes contributed by a module are removed when the module unregisters (see §4.8 and [23](./23-modules-and-micro-frontends.md) §5).

### 4.7 Route ACL guard example

The access check is one guard, placed on a parent so every child inherits it. It uses the same `acl` engine as the `can` directive ([22](./22-providers-i18n-and-access.md) §6.2 and §6.5).

```text
let routes = routes! {
    "/admin" => Admin (
        meta = Meta { title: "Admin", access: Access::action("admin.read") },
        guard = acl_guard,
    ) {
        "/users"                 => AdminUsers   (meta = Meta { access: Access::action("user.list") }),
        "/users/:id<u64>/delete" => DeleteUser   (meta = Meta { access: Access::action("user.delete") }),
    },
    "/403"  => Forbidden,
    "/*"    => NotFound,
};

async fn acl_guard(ctx: &RouteContext) -> Result<(), Redirect> {
    let acl = use_acl();
    match acl.check_route(&ctx.meta().access).await {   // sync rules return at once; async rules await
        Decision::Allow => Ok(()),
        Decision::Deny | Decision::Undecided => Err(Redirect::to("/403")),
    }
}
```

- The guard is `async` only when a rule may call a data source. Sync-only rules resolve in the same tick, so there is no flash of protected content.
- While an async check is pending, the outlet shows the route's `Loading` state. A check that finishes after a newer navigation started is dropped (§4.2).
- The guard is a UI convenience. The server still enforces the rule for every server function (A01 in [15](./15-quality-security-accessibility.md) §3).
- Test cases: a denied child redirects to `/403`, an allowed parent with a denied child redirects, a subject change while on the page re-runs the check, and a protected path that matches the `/*` catch-all still runs the guard before `NotFound` renders.

### 4.9 Implementation status (Phase 4 steps 1 and 2)

`penoos-ui-router` (`crates/framework/penoos-ui-router`) implements:

- Patterns: static, `:name` and typed `:name<type>` (`str`, `u64`, `i64`, `u32`, `i32`, `f64`, `bool`), segment globs (`*`, `?`, `[abc]`, `[a-z]`, `[!a]`, `{a,b}`), and a trailing rest (`**`, `*`, `*name`). Matching is case-sensitive and decodes per segment, so `%2F` is not a separator. Glob matching is linear-time backtracking on `*` only.
- Priority: static, then typed parameter, parameter, glob, rest, compared per segment from the left. A shorter pattern beats the same pattern with a rest. Two routes with the same shape (parameter names ignored) are a registration error, and registration of a nested spec is atomic.
- A typed parameter that does not parse is `Resolution::BadParam` when no other route matches, so the route's error view can show it.
- Named routes and `url_for` with percent-encoding and type checks. Round trip is tested: a built URL always resolves back to its route and params.
- Guards (`before_each`, per-route, outermost first), `after_each`, `on_before_leave` (removed with its scope), redirects with a loop limit of 10, and `Outcome` for navigated, cancelled, no history, and loop.
- History: the `History` trait, `MemoryHistory`, and `BrowserHistory` with `follow_popstate` in `penoos-ui-backend-web`. An external move (back button) runs guards through `Router::handle_external`, and a cancel undoes the move.
- Runtime `add_route`, `add_route_under`, and `remove_route` (replaces the location with a fallback when the current route is removed).
- `Outlet` (view per route pattern and depth, with not-found and error views; same view stays mounted when only params change) and `link` (anchor with `active` class, `aria-current`, and a click handler that prevents the default).

Not yet: async loaders and pending-navigation cancel (they need the SSR data path), `keep_alive`, lazy routes, hash and static modes, `routes!` macro, route-scoped stores, scroll restoration, and modifier-key clicks on `link` (the handler has no event payload).

### 4.8 Register and unregister at runtime

Routes, store modules, directives, i18n catalogs, and ACL rules can be added to a running app. This is the mechanism that micro-frontend modules use ([23](./23-modules-and-micro-frontends.md) §5).

```text
let handle = app.register(ModuleContribution {
    routes: vec![user_detail],
    stores: vec![ReportsStore::module()],
    directives: vec![],
    catalogs: vec![("en", reports_en)],
    rules: vec![],
})?;

// later
app.unregister(handle);
```

- `register` returns a handle. `unregister` is idempotent.
- Order on unregister is the reverse of register: unmount scopes, remove routes, remove directives, remove catalogs and rules, then dispose stores.
- A store with `persist` (§11) keeps its persisted data on unregister. Only its in-memory state is dropped. The data is restored on the next register.
- A failed `register` rolls back everything it added in that call.

## 5. Data loading and server functions

- `resource(source, fetcher)` for client-side async data. It handles loading state, cancellation on source change, and error state.
- Server functions (`penoos-ui-server-fn`): a function marked `#[server]` compiles to an RPC stub on the client and a handler on the server. Arguments and return values use the codec (JSON by default). Validation runs on both sides.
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
- Benchmarks (krausest-style js-framework-benchmark and a memory benchmark) run in CI nightly. A statistically significant regression above 5 percent blocks merge, and a budget breach above 10 percent blocks release (see [15](./15-quality-security-accessibility.md) §4.3).

## 8. Testing

- Reactive core is tested with pure unit tests and property tests for propagation order (no glitches, no lost updates).
- Router is tested with the memory mode and a table of route cases (match, params, guards, redirects).
- Pattern tests: static beats `:param`, `:param` beats segment glob, glob beats `**`; equal-shape conflicts fail at registration; `url_for` round-trips every named route; `%2F` is not a separator.
- Runtime registration tests: `register` then `unregister` leaves the router, stores, and catalogs as they were; a failed `register` rolls back; removing the current route navigates to the fallback with `replace`.
- Loader and SSR hydration tests verify that serialized data equals client-side data.
- Race tests: rapid navigation and source changes must not show stale data.
- Binding tests: one-way props cannot be written (compile-fail tests), `model` writes reach the parent signal once per input, and two-way updates do not loop.
- Slot tests: default, named, and scoped slots render; fallbacks render only when the slot is empty; slot reads are disposed with the parent.
- Directive tests: `if` and `show` differ in scope lifetime, keyed `for` keeps nodes by key, custom directives receive `mounted`, `updated`, and `unmounted` in order, and cleanup runs on dispose.
- Store tests: actions commit once per call, getters are memoized, modules cannot write each other's fields, and `reset` restores the definition default.
- Persistence tests: round-trip equals the live state, migrations run in order, a corrupt payload falls back to defaults with a backup, and journal replay after a simulated crash reproduces the last committed state.

## 9. Template and directives

### 9.1 Template model

- `view!` compiles to fine-grained bindings: each bound attribute, text node, or directive is one effect that updates only its target when its signals change.
- Directive names, prefixes (`on:`, `bind:`, `model:`, `use:`, `slot:`), and modifier names are checked at compile time. An unknown name is a compile error with a suggestion.
- Text is escaped by default. Raw HTML needs the `html` directive and a sanitizer (see [15](./15-quality-security-accessibility.md), OWASP A03).

### 9.2 Built-in directives

| Directive | Syntax | Behavior |
|-----------|--------|----------|
| `if` / `else` | `if={cond}` | Creates and disposes the node and its scope when `cond` changes |
| `show` | `show={cond}` | Keeps the node and its scope; toggles visibility only |
| `for` | `for={item in items key=item.id}` | Keyed list; nodes are reused by key. Unkeyed lists warn in dev |
| `bind:attr` | `bind:attr={expr}` or `attr={expr}` | One-way attribute or prop binding (§2.2) |
| `on:event` | `on:click={handler}` | Event listener with modifiers `.prevent`, `.stop`, `.once`, `.passive` |
| `model:prop` | `model:value={signal}` | Two-way binding (§2.4) |
| `class:name` | `class:active={cond}` | Adds or removes a class by condition |
| `style:prop` | `style:width={expr}` | Sets one style property; values are typed, not raw strings |
| `slot:name` | `slot:header` or `slot:row="user"` | Targets a named or scoped slot (§2.5) |
| `can:action` | `can:delete={post}` | Shows, disables, or removes an element by an authorization decision (see [22](./22-providers-i18n-and-access.md) §6.3). Not a `v-` prefix form |
| `ref` | `ref={handle}` | Stores a platform-neutral element handle (see [06](./06-rendering-modes-and-targets.md)) |
| `once` | `once` | Renders the bound value once and never updates it |
| `text` / `html` | `text={expr}` / `html={expr}` | `text` is the default. `html` is off unless a sanitizer is configured |

Implemented in `view!` (Phase 3): `class:`, `on:`, `model:value`, `style:prop`, `show`, `ref`, and `use:`. `if`, `for` and `can` use the `<Show>`/`<For>` tags and the ACL provider, so they are not separate attributes yet.

Capability checks (Phase 5 step 6): `Directive::requires()` lists the `Capability` values it needs (`Focus`, `Layers`, `Clipboard`, `Pointer`), and `Renderer::supports` says which a backend has. `use_directive` applies nothing and returns `UnsupportedCapability` when one is missing. The `view!` macro drops that error on purpose: the server renderer supports none, so browser-only directives are skipped on the server, and the element is still rendered. The directive test suite covers `mounted`, `updated`, and `unmounted` order, cleanup on dispose, and the capability skip.

### 9.3 Custom directives

A custom directive attaches behavior to an element. The element is a platform-neutral handle, so directives work on every backend that supports their capabilities.

```text
trait Directive {
    type Value;
    fn mounted(&self, el: ElementRef, value: Self::Value, cx: &DirectiveCtx) {}
    fn updated(&self, el: ElementRef, value: Self::Value, cx: &DirectiveCtx) {}
    fn unmounted(&self, el: ElementRef, cx: &DirectiveCtx) {}
}

struct Tooltip;
impl Directive for Tooltip {
    type Value = Signal<String>;              // reactive value
    fn mounted(&self, el: ElementRef, text: Self::Value, cx: &DirectiveCtx) {
        let tip = cx.tooltip_layer().attach(el, text);
        cx.on_cleanup(move || tip.detach());
    }
}

app.directive("tooltip", Tooltip);            // global (registry: later)
// or: directives! { "tooltip" => Tooltip }   // local to one component
// usage: <button use:tooltip={hint}>Save</button>
```

- **Hooks**: `mounted` runs after the element is attached, `updated` runs when the bound value changes, and `unmounted` runs when the owner scope is disposed. `cx.on_cleanup` registers extra cleanup that runs in the same order.
- **Capabilities**: a directive declares the capabilities it needs (for example `Focus`, `Hover`, `Resize`). On a backend without a capability, the directive is a no-op with a dev warning, and the build fails if the target is known at compile time.
- **Safety**: directives set attributes and properties only through the typed `ElementRef` API. They have no raw HTML or script access.

### 9.4 Template lint and format

- `penoos fmt` and `penoos lint` apply to every `view!` body. The full rule table and formatter rules are in [08](./08-tooling-cli-devtools.md) §3.1.
- Rules that depend on this document's model:
  - `for` needs a `key` (PENOOS-L001), so the diff can reuse nodes.
  - Bindings and `model:` must match the declared props and their direction (PENOOS-L004 and L005).
  - Slot names must match the component's declared slots (PENOOS-L006).
  - Unused props and slots are reported (PENOOS-L013).
- Formatting may reorder attributes (08 §3.1) but never changes which bindings or directives apply to an element.

## 10. Composable hooks and lifecycle

### 10.1 Hooks

- A hook is a function named `use_*` that creates signals, registers lifecycle callbacks, reads context, or starts listeners. It returns values, not components.
- A hook must run during setup, while an owner is active. Calling one outside setup returns a typed `NoActiveOwner` error.
- Hooks are called at the top level of setup, never inside conditionals or loops. A `penoos-ui-macros` lint enforces this, the same rule React uses for its hooks.

```text
fn use_mouse() -> (Signal<f64>, Signal<f64>) {
    let x = signal(0.0);
    let y = signal(0.0);
    let listener = listen(window(), "mousemove", move |e| {
        x.set(e.x());
        y.set(e.y());
    });
    on_cleanup(move || listener.remove());
    (x.read_only(), y.read_only())
}
```

### 10.2 Lifecycle

| Stage | Registration | When it runs |
|-------|--------------|--------------|
| Setup | the component function | Once, before the first render |
| Mounted | `on_mount(closure)` (`penoos-ui-view`) | Once, after nodes are in the tree. `mount` hooks run when the caller calls `Mounted::run_mount_hooks` after attaching the root |
| Updated | `watch` or `effect` on a source | After a batch that changes the source |
| Unmounted | `on_cleanup(closure)` (`penoos-ui-reactive`) | When the owner scope is disposed, LIFO, after child scopes |
| Error | error boundary (§2.6) | When a descendant fails |

### 10.3 Watchers

- `watch(source, |new, old| ..., WatchOptions { immediate, flush })` observes one explicit source and receives old and new values. This is the choice when the handler needs the previous value.
- `effect(|| ...)` tracks its reads automatically. This is the choice when the handler only needs the current values.
- `flush` is `Post` by default (runs once after the outermost batch ends, so the observer sees a consistent state) or `Sync` for the rare case that must run on every write, including each write inside a batch.
- Watching a store field (`watch(cart.coupon, ...)`) subscribes to that field only, following §3.

## 11. Durable, persisted and recoverable state

State has three tiers, and each store declares one:

| Tier | Survives reload | Survives crash | Typical use |
|------|-----------------|----------------|-------------|
| Ephemeral | no | no | Dropdown open state, hover |
| Persisted | yes | last complete write | Theme, draft form, filters |
| Recoverable | yes | yes, by replay | Cart, offline edits, in-progress document |

The engine lives in a framework crate, `penoos-ui-state` (see [03](./03-workspace-and-scaffold.md)). It depends on `penoos-ui-reactive` (the store API) and on the storage traits in `penoos-ui-platform`. The reactive core stays dependency-free (rule D1 in [02](./02-architecture-overview.md)).

### 11.1 Persist

```text
persist(cart, PersistOptions {
    key: "cart",                       // namespaced by scope, see §11.6
    storage: Storage::Local,           // KeyValueStore, IndexedDB, or native file
    include: &["items", "coupon"],     // fields to write; default is none
    serializer: Json,
    debounce: Millis(100),             // coalesce rapid writes
    version: 2,
    migrate: migrations![1 => v1_to_v2],
});
```

- **Opt-in**: a store persists nothing unless `persist` is called. Fields are chosen with `include` or `exclude`.
- **Secrets**: tokens and keys are never written to plain storage. The leaning for encrypted storage is the platform keystore (Keychain, Android Keystore, Secret Service, Credential Manager). On web it is non-extractable WebCrypto keys in IndexedDB. Envelopes carry a key ID so keys can rotate (OQ-CORE-04, Accepted).
- **Writes**: a write happens after the debounce, and also on `pagehide`, on app background, and before shutdown. Each write is atomic: a temp file and rename on native, one transaction on IndexedDB.

### 11.2 Hydration on startup

- The store has a status: `Hydrating`, then `Ready`, `Recovered` (a migration or replay ran), or `Failed` (the store runs on defaults and reports the error).
- `store.ready()` returns a future. Route guards and loaders await it, so the first render never shows defaults for persisted data.
- **SSR**: state serialized into the HTML (see [06](./06-rendering-modes-and-targets.md)) wins over local storage during hydration. A mismatch between the two is reported in dev, not silently overwritten.

### 11.3 Versioning and migration

- `version` is an integer stored with the payload. On load, `migrations!` runs each step in order (`1 => v1_to_v2`, `2 => v2_to_v3`) and writes the result.
- If a migration fails or the payload cannot be parsed, the raw payload is copied to a backup key (`key#backup-<version>`), the store loads its defaults, and its status is `Recovered`. Data is never deleted before the backup exists.

### 11.4 Recoverable state (journal)

- A recoverable store writes a **journal** before it applies an action: each entry is `{seq, action, args, checksum}`. The write completes before the in-memory change is committed.
- A **snapshot** is written every N actions (default 100) and when idle. The journal is trimmed after a snapshot is committed.
- On startup, the engine loads the last snapshot and replays journal entries after it. Replay runs the same named actions, so actions used in recoverable stores must be deterministic or declare their arguments as serializable (`#[journaled]`).
- A journal entry with a bad checksum ends replay. Entries after it are discarded, and the engine reports a `RecoveryReport { replayed, discarded }`. The user can review the report before the data is used.

### 11.5 Failure handling

- **Quota exceeded**: the store keeps working in memory, its status becomes `Degraded`, and writes retry with backoff. Nothing is dropped silently.
- **Cross-tab sync** (web, optional): changes are broadcast with a version counter. Conflicts resolve as last-write-wins by version, and the losing write is logged.

### 11.6 Scope, reset and sign-out

- Keys are namespaced by scope (`user:<id>/cart`). When the user signs out, `clear_persisted(scope)` removes that scope's data. A second user on the same device cannot read the first user's state.
- `store.reset()` returns the store to its default and clears its key. Reset is an action, so it is also journaled.

### 11.7 Performance and privacy

- Writes are per store and per field set, not one blob for the whole app. Debouncing keeps write volume low.
- Persisted data is part of the privacy review in [15](./15-quality-security-accessibility.md). It is listed in the data inventory and cleared by the scope rules above.

## 12. Open items

Register IDs: OQ-CORE-01 to OQ-CORE-05 in [20](./20-decisions-and-open-questions.md).

- Whether `resource` should integrate with an external query cache (decide later, not in 1.0). OQ-CORE-01.
- Persistence of router state across native app restarts (P2). OQ-CORE-02.
- Journal replay conflicts and cross-tab ordering for recoverable stores. OQ-CORE-03.
- Key management for encrypted persisted secrets. OQ-CORE-04.
- Which directive capabilities each native backend must provide (Android and iOS). OQ-CORE-05.

### 11.8 Implementation status (Phase 7 step 6)

`penoos-ui-state` (`crates/framework/penoos-ui-state`) implements the persisted and recoverable tiers through `KeyValueStore`:

- `Persisted<T>` holds a reactive value and writes a versioned JSON snapshot. `hydrate` reads it, runs migrations in order, backs up a bad payload, and reports `Hydrating`, `Ready`, `Recovered`, `Failed`, or `Degraded`. A storage write failure keeps the state in memory and sets `Degraded`; a later write can recover it.
- `Migration` steps are closure functions over the JSON payload. Migration `1` to `2` runs with no later gaps; a missing step or a migration error backs up the raw snapshot and leaves the store on defaults.
- `Recoverable<T>` writes every action before it applies it. A journal entry carries sequence, action, args, and an exact-checksum string. `snapshot_every` checkpoints with the default 100 actions; `checkpoint` writes the snapshot and trims the journal. `hydrate` loads the snapshot and replays journal entries through the named action callback.
- Replay stops at the first malformed or bad-checksum entry and reports `replayed` and `discarded`. It never silently accepts an entry after a bad checksum.
- `clear_persisted(storage, scope_key)` removes both the snapshot and the journal. `snapshot_key`, `journal_key`, and `backup_key` name the three parts deterministically. The key is passed to `Persisted::new` and `Recoverable::new`, so callers namespace it by `user:<id>/cart` themselves.

Not yet: debounced writes (writes are synchronous), page-hide and shutdown hooks (the app calls `checkpoint`), IndexedDB/native file adapters (they implement `KeyValueStore` and need no state change), cross-tab last-write-wins sync, encrypted secrets, and the `#[journaled]` macro. The test suite covers snapshot round trips, migrations, backup, quota degradation, reset/clear, journal ordering, checkpoint trimming, replay, and bad checksums.

## 13. Change log for this document

- 0.6.16 (2026-11-29): persisted and recoverable state implementation (§11.8).
- 0.6.15 (2026-11-29): capability checks for directives (§9.3).
- 0.6.14 (2026-11-29): `penoos-state` implementation notes in §3.2.
- 0.6.13 (2026-11-29): router implementation notes (§4.9). Implementation notes for slots, directives, and lifecycle hooks are in §2.5, §9.2, and §10.2 (0.6.2 to 0.6.12).
- 0.6.1 (2026-11-29): OQ-CORE-04 accepted (platform keystore, non-extractable WebCrypto keys on web, key IDs for rotation). Register status is Accepted (20 v0.10.0).
- 0.6.0 (2026-11-29): secrets section records the leaning for encrypted storage: platform keystore, non-extractable WebCrypto keys on web, and key IDs for rotation (OQ-CORE-04, Leaning, not Accepted).
- 0.5.0 (2026-11-28): template lint and format rules for `view!` bodies, linked to [08](./08-tooling-cli-devtools.md) §3.1 (§9.4).
- 0.4.0 (2026-11-28): named routes with add and remove, typed `url_for` (§4.6). Pattern and glob syntax with priority and conflict rules (§4.6). Route ACL guard example, sync and async (§4.7). Runtime register and unregister for routes, stores, directives, catalogs, and rules (§4.8). Test plan extended (§8). Benchmark gate aligned with 15 §4.3 (§7). Module loading and micro-frontend design is in [23](./23-modules-and-micro-frontends.md).
- 0.3.0 (2026-11-28): route access (`meta.access`) cross-link to [22](./22-providers-i18n-and-access.md). `can:action` added to the built-in directive table (§9.2).
- 0.2.0 (2026-11-28): Vue-style concepts added. Props, one-way and two-way binding, `model`, slots, and events (§2). Pinia-style stores, modules, and plugins (§3). Router concepts: meta, guards, lazy routes, keep-alive, route-scoped modules (§4.5). Template and directives, including custom directives (§9). Hooks and lifecycle (§10). Durable, persisted, and recoverable state (§11). Test plan extended (§8). Open items moved to §12 with OQ-CORE-03 to OQ-CORE-05.

