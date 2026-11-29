# 08 — Tooling, CLI and Hot Reload

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.0      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. CLI (`penoos`)

| Command                                  | Purpose                                                        | Priority |
|------------------------------------------|----------------------------------------------------------------|----------|
| `penoos new <name> --template <t>`       | Create a project from a template                               | P0       |
| `penoos dev`                             | Dev server, file watcher, hot reload                           | P0       |
| `penoos build [--release] [--ssg]`       | Build for the configured targets                               | P0       |
| `penoos serve [dist]`                    | Serve a production build locally (SPA fallback, SSR runtime)   | P0       |
| `penoos add <component...>`              | Copy registry components into the project                      | P0       |
| `penoos update <component>`              | Show diff and apply upgrade                                    | P1       |
| `penoos test`                            | Run unit, DOM, SSR snapshot, and e2e tests with one command    | P0       |
| `penoos doctor`                          | Check toolchain, targets, wasm-bindgen version, SDKs           | P0       |
| `penoos native <gtk\|android\|ios\|desktop> <cmd>` | Native build, run, and package helpers                | P1       |
| `penoos pwa generate`                    | Generate manifest and service worker (also run by build)       | P1       |
| `penoos plugin <list\|install\|run>`     | Plugin management (see 09)                                     | P1       |
| `penoos bench`                           | Run the framework benchmark suite                               | P2       |

Rules:

- Every command has `--help` with examples, and a `--json` output mode for CI.
- Exit codes are documented and stable (0 success, 1 user error, 2 toolchain error, 3 internal error).
- Commands never modify files outside the project root without an explicit flag.
- Configuration comes from `penoos.toml`, then environment variables (`PENOOS_*`), then flags, in that order of increasing priority.

## 2. Dev server and hot reload

### 2.1 Goals

- Edit-to-screen time under 1 second for view and style changes.
- Under 5 seconds for logic changes on incremental builds, on a reference project of 20k lines.
- Preserve application state across hot reloads when the component shape is unchanged.

### 2.2 Change classes

| Change class                         | Example                                  | Reload strategy                                              |
|--------------------------------------|------------------------------------------|--------------------------------------------------------------|
| Static view structure and literals   | Text, class names, attribute values      | **Hot patch**: view template is re-sent as data and applied in place. No wasm rebuild. |
| Stylesheet or tokens                 | CSS, token values                        | **CSS hot swap**: stylesheet replaced without page reload.   |
| Dynamic view structure               | New conditional branch, new list block   | **Component remount**: the component's scope is replaced, state of the component is reset, siblings keep state. |
| Logic in Rust                        | Function bodies, types                   | **Wasm rebuild and module swap**, with a page-state snapshot restored when the component is compatible. Otherwise full reload with a visible notice. |
| Server function code                 | Server handler body                      | Restart of the native server process, client reloads the route. |
| Config (`penoos.toml`)               | Targets, features                        | Full restart of the dev server.                              |

### 2.3 How view hot patching works

1. The `view!` macro records a stable **template id** per view block, based on file path, block position, and a hash of the static structure.
2. On save, the devserver parses the changed file with the same parser as the macro (a shared crate `penoos-hot-reload`), extracts the view trees, and diffs them against the previous snapshot.
3. If only literal or static attributes changed, it sends a **patch** (`template id`, path into the template, new value) over WebSocket.
4. The client runtime applies the patch to the existing template nodes. Bindings remain connected.
5. If the structure changed, the devserver sends a **remount** instruction for the nearest component boundary, or a rebuild request when no boundary exists.

The patch protocol is versioned JSON with a schema. It is not an opaque binary blob, so it can be inspected and tested.

### 2.4 Logic hot reload

- Native rebuild uses incremental compilation with a separate `dev` profile (`opt-level = 1`, debug info, `incremental = true`).
- The wasm build uses `wasm-bindgen` in dev mode. The devserver hashes the output and, when compatible, swaps the module. Module swap relies on component boundaries, and where it cannot be done safely it falls back to a full reload.
- State preservation: the runtime serializes stores marked `#[devtools_persist]` and restores them after reload when the type hash matches.

Feasibility is not proven. The module-swap path is a research item (see the roadmap, phase 2 spike). Full reload is always the fallback, so the user experience never breaks.

### 2.5 Dev server architecture

```mermaid
flowchart LR
    FS[File watcher] --> DEB[Debouncer]
    DEB --> CL{Change classifier}
    CL -->|view patch| HP[Hot patch builder<br/>penoos-hot-reload]
    CL -->|css| CSS[CSS builder]
    CL -->|rust| RB[Cargo and wasm-bindgen build]
    HP --> WS[WebSocket channel]
    CSS --> WS
    RB --> WS
    WS --> C[Browser runtime]
    RB --> NS[Native server restart]
```

- The server listens on localhost by default. Binding to other interfaces requires an explicit flag.
- The WebSocket channel is authenticated with a per-session token printed at start-up, so other local origins cannot connect.
- Errors are shown in an overlay in the browser and in the terminal, with file, line, and the first compiler message.

### 2.6 Native hot reload

- GTK and desktop: the webview or widget tree uses the same patch protocol where the backend supports it. Otherwise the app restarts with state restore.
- Android and iOS: patch protocol through the debug build with a dev connection to the host machine. Restart fallback. Device connection setup is documented per platform.

## 3. Macros

| Macro                 | Purpose                                                            | Output                                              |
|-----------------------|--------------------------------------------------------------------|-----------------------------------------------------|
| `view!`               | Declarative view tree                                              | Template, bindings, and hot-reload metadata          |
| `#[component]`        | Component function to props struct and registration                | Props type, builder, and component id               |
| `#[derive(Props)]`    | Props builder with defaults                                        | Typed builder                                       |
| `#[derive(Store)]`    | Store with field-level signals                                     | Field handles and subscriptions                      |
| `routes!`             | Route table                                                        | Typed route enum and matcher                         |
| `#[server]`           | Server function                                                    | Client stub and server handler                       |
| `#[derive(Validate)]` | Validation schema from struct attributes                          | `Schema` implementation                              |
| `class!` / `style!`  | Typed class and style lists                                        | Strings with compile-time name checks where possible  |

Macro rules:

- Every macro has a documented expansion example in its rustdoc and a snapshot test of the expansion.
- Macros produce compile errors with spans pointing at the user's code. Error message tests use `trybuild`, as a dev-only dependency.
- Macros never call the network or read files outside the crate.
- `view!` checks element and attribute names against the HTML and SVG catalogues at compile time. Custom elements are allowed with a `custom:` prefix.

## 4. Devtools

| Tool                    | Scope  | Priority |
|-------------------------|--------|----------|
| Component tree inspector| Dev    | P1       |
| Signal graph view       | Dev    | P1       |
| Render and update profiler | Dev | P1       |
| Hydration mismatch report | Dev  | P0       |
| Route and loader timeline | Dev  | P1       |
| Time-travel for stores  | Dev    | P2       |
| Network and WebSocket inspector | Dev | P2  |

Devtools are a separate crate and a browser extension (optional). The runtime exposes a `DevHook` trait. In release builds the hooks compile to no-ops and the devtools crate is not linked.

## 5. Build pipeline

```mermaid
flowchart LR
    SRC[Rust sources] --> CARGO[cargo build<br/>wasm32 or native]
    CARGO --> BG[wasm-bindgen]
    BG --> OPT[wasm-opt, optional]
    OPT --> ASSETS[Assets, CSS, tokens]
    ASSETS --> HASH[Hashing and manifest]
    HASH --> SSR[SSR server build, optional]
    HASH --> SSG[SSG pre-render, optional]
    HASH --> PWA[Service worker, optional]
    HASH --> OUT[dist/]
```

- `wasm-opt` is optional and enabled in release builds only.
- Build steps are plugin hooks (see 09).
- Packaging, Docker, Kubernetes, and CI/CD outputs are defined in [24](./24-build-package-deploy-and-cicd.md). The `penoos build` and `penoos package` commands consume this manifest.
- Build output includes a `build-manifest.json` with file hashes, sizes, and the route list, used by `serve`, the PWA generator, and the bundle size budget check.

## 6. Diagnostics and error UX

- Compile errors from the macro layer use the user's spans.
- Runtime warnings (for example, hydration mismatch, unknown context) appear in the dev console and the devtools overlay, with a stable code (`PENOOS-W001`).
- `penoos doctor` checks: Rust version, wasm target, `wasm-bindgen` CLI version, Android SDK and NDK for Android, Xcode for iOS, GTK 4 libraries for GTK, and Node only if Tailwind is configured.

## 7. Testing the tooling

- CLI: golden tests for generated project trees per template.
- Hot reload: unit tests on the diff algorithm with fixtures (before and after source pairs) and an end-to-end test that edits a file in a copy of the example and checks that the DOM updates without reload.
- Dev server: test with a simulated file watcher and client, checking the protocol messages.
- Macros: `trybuild` compile tests and expansion snapshots.

## 8. Open items

Register IDs: OQ-TOOL-01 and OQ-TOOL-02 in [20](./20-decisions-and-open-questions.md).

- Feasibility of module-swap logic hot reload (spike in phase 2). Fallback is full reload.
- Whether the CLI should use `clap` or a custom parser (D3 scope).
