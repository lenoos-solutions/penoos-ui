# 03 — Workspace and Scaffold

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.0      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. Repository layout (proposed)

This is the proposed layout for the framework repository. Today the repository contains only placeholder folders (`modules/`, `scripts/`, `src/`, `test/e2e/`). The layout below replaces those placeholders when implementation starts.

```text
penoos-ui/
├── Cargo.toml                    # workspace root, shared lints, profiles
├── rust-toolchain.toml           # pinned stable toolchain and wasm target
├── deny.toml                     # cargo-deny: licenses, advisories, dependency rules
├── crates/
│   ├── core/
│   │   ├── penoos-reactive/      # signals, memos, effects, stores (no deps)
│   │   ├── penoos-runtime/       # scheduler, owners, context, error boundary
│   │   └── penoos-platform/      # platform traits (Renderer, Clock, Storage, Network)
│   ├── platform-api/
│   │   ├── penoos-web-api/       # typed DOM, fetch, WebSocket, WebRTC, storage
│   │   ├── penoos-json/          # JSON encode/decode (optional serde feature)
│   │   └── penoos-validate/      # validation rules and typed errors
│   ├── framework/
│   │   ├── penoos-view/          # view tree types and binding model
│   │   ├── penoos-macros/        # proc macros: view!, component, route, server_fn
│   │   ├── penoos-router/        # nested routes, params, guards, loaders
│   │   ├── penoos-ssr/           # server rendering, streaming, hydration data
│   │   ├── penoos-ssg/           # static pre-rendering
│   │   ├── penoos-pwa/           # manifest, service worker, offline strategies
│   │   ├── penoos-server-fn/     # RPC functions over HTTP, typed codecs
│   │   └── penoos/               # facade crate: re-exports with feature flags
│   ├── backends/
│   │   ├── penoos-backend-web/   # DOM renderer
│   │   ├── penoos-backend-ssr/   # HTML string renderer
│   │   ├── penoos-backend-gtk/   # GTK 4 renderer
│   │   ├── penoos-backend-desktop/ # desktop window and webview or native widgets
│   │   ├── penoos-backend-android/ # JNI bridge and Android views
│   │   └── penoos-backend-ios/   # UIKit bridge
│   ├── ui/
│   │   ├── penoos-ui-tokens/     # design tokens, themes, CSS variables
│   │   └── penoos-ui-components/ # reference component set (also copy-in source)
│   └── tooling/
│       ├── penoos-cli/           # `penoos` binary
│       ├── penoos-devserver/     # file watch, rebuild, hot-reload channel
│       ├── penoos-hot-reload/    # view diff and patch protocol
│       ├── penoos-plugin-api/    # plugin traits and manifest
│       └── penoos-test-utils/    # test harness, fake platform, snapshot helpers
├── templates/                    # project scaffolds used by `penoos new`
│   ├── csr/
│   ├── ssr/
│   ├── ssg/
│   ├── pwa/
│   ├── native-gtk/
│   ├── native-android/
│   └── native-ios/
├── examples/
│   ├── counter-csr/
│   ├── todo-ssr-hydrate/
│   ├── blog-ssg/
│   ├── pwa-offline/
│   ├── realtime-websocket/
│   ├── webrtc-call/
│   └── native-gtk-hello/
├── docs/
│   ├── architecture/             # this folder
│   ├── guides/                   # task-based guides per rendering mode
│   └── api/                      # generated rustdoc plus hand-written references
├── tests/
│   ├── e2e/                      # browser tests (Playwright or wasm-bindgen-test)
│   └── snapshots/                # SSR and hot-reload patch snapshots
├── scripts/                      # CI helper scripts (dependency-rule check, size budget)
└── .github/workflows/            # CI pipelines
```

Note: the current repository already uses `src/`, `modules/`, and `test/e2e/` placeholders. The migration to the layout above is a MAJOR decision for the first implementation milestone. The mapping is listed in [10-roadmap.md](./10-roadmap.md) (phase 0).

## 2. Crate map and responsibilities

| Crate                       | Layer         | Public | Default feature | Depends on (external)                  |
|-----------------------------|---------------|--------|-----------------|----------------------------------------|
| penoos-reactive             | Core          | yes    | on              | none                                   |
| penoos-runtime              | Core          | yes    | on              | none                                   |
| penoos-platform             | Core          | yes    | on              | none                                   |
| penoos-web-api              | Platform API  | yes    | on (web only)   | wasm-bindgen, web-sys                  |
| penoos-json                 | Platform API  | yes    | on              | none; optional serde                   |
| penoos-validate             | Platform API  | yes    | on              | none                                   |
| penoos-view                 | Framework     | yes    | on              | none                                   |
| penoos-macros               | Framework     | yes    | on              | syn, quote, proc-macro2 (build-time only) |
| penoos-router               | Framework     | yes    | on              | none                                   |
| penoos-ssr                  | Framework     | yes    | off             | none                                   |
| penoos-ssg                  | Framework     | yes    | off             | penoos-ssr                             |
| penoos-pwa                  | Framework     | yes    | off             | penoos-web-api                         |
| penoos-server-fn            | Framework     | yes    | off             | optional HTTP server adapters          |
| penoos (facade)             | Framework     | yes    | n/a             | feature-gated re-exports               |
| penoos-backend-web          | Backend       | yes    | on (wasm)       | wasm-bindgen, web-sys                  |
| penoos-backend-ssr          | Backend       | yes    | off             | none                                   |
| penoos-backend-gtk          | Backend       | yes    | off             | gtk4 bindings                          |
| penoos-backend-desktop      | Backend       | yes    | off             | window and webview bindings            |
| penoos-backend-android      | Backend       | yes    | off             | JNI bindings                           |
| penoos-backend-ios          | Backend       | yes    | off             | Objective-C bridge bindings            |
| penoos-ui-tokens            | UI            | yes    | on              | none                                   |
| penoos-ui-components        | UI            | yes    | off             | framework crates                       |
| penoos-cli                  | Tooling       | binary | n/a             | clap-free argument parser (see §5)     |
| penoos-devserver            | Tooling       | no     | n/a             | std networking, file watcher           |
| penoos-hot-reload           | Tooling       | yes    | off (dev only)  | penoos-view                            |
| penoos-plugin-api           | Tooling       | yes    | n/a             | none                                   |
| penoos-test-utils           | Tooling       | yes    | dev-dep only    | none                                   |

Native backend crates are excluded from the default workspace members on Linux CI runners unless their system libraries are present. Their CI jobs run on matching hosts.

## 3. Feature flags

Flags are additive. A flag must never remove an item from the public API, and must never change behavior silently.

```toml
# Application Cargo.toml (illustrative)
[dependencies]
penoos = { version = "0.1", default-features = false, features = ["csr", "router", "tokens"] }
```

| Feature        | Enables                                              |
|----------------|------------------------------------------------------|
| `csr`          | Web backend and DOM renderer                         |
| `ssr`          | Server rendering and hydration markers               |
| `ssg`          | Static pre-rendering (build-time only)               |
| `hydrate`      | Client-side hydration of SSR output                  |
| `router`       | Router crate                                         |
| `server-fn`    | Server functions and RPC client/server pairs         |
| `pwa`          | Manifest and service worker generation               |
| `web-api`      | Typed browser APIs (DOM helpers, fetch, WebSocket)   |
| `webrtc`       | WebRTC API (requires `web-api`)                      |
| `json`         | JSON module without serde                            |
| `serde`        | serde derives for JSON, server functions, and forms  |
| `validate`     | Validation rules                                     |
| `tokens`       | Design tokens and theme CSS variables                |
| `components`   | Reference components (copy-in is the recommended path) |
| `gtk`          | GTK backend (native, Linux)                          |
| `desktop`      | Desktop window backend                               |
| `android`      | Android backend                                      |
| `ios`          | iOS backend                                          |
| `hot-reload`   | Dev-only hot reload runtime (never in release)       |
| `devtools`     | Devtools hooks (dev only)                            |

Rules:

- The default feature set is empty for `penoos`, except what a project template selects.
- Mutually exclusive backends are checked at compile time with `compile_error!` when two platform backends are enabled in one target.
- CI tests a feature matrix generated from this table (see [09-extensibility-testing-docs.md](./09-extensibility-testing-docs.md)).

## 4. Project template (scaffold)

`penoos new <name> --template <csr|ssr|ssg|pwa|native-gtk|native-android|native-ios>` creates:

```text
my-app/
├── penoos.toml                  # project config: targets, features, paths, build options
├── Cargo.toml                   # depends on the `penoos` facade with selected features
├── index.html                   # web entry (CSR, PWA); omitted for native
├── public/                      # static assets copied as-is
├── styles/
│   ├── tokens.css               # generated from design tokens
│   └── app.css                  # pure CSS entry, or Tailwind input when enabled
├── tailwind.config.*            # only when Tailwind is selected
├── src/
│   ├── main.rs                  # entry point per target
│   ├── app.rs                   # root component and router
│   ├── routes/                  # route modules
│   ├── components/              # copied-in UI components
│   └── server/                  # server functions (ssr and pwa templates)
├── tests/
│   ├── components.rs
│   └── e2e/
└── README.md
```

Each template includes:

- A runnable example page.
- A test that renders the root component (SSR snapshot or DOM test).
- A `penoos.toml` with commented options.
- A `.gitignore` for `target/`, `dist/`, and generated CSS.

## 5. Build and toolchain

| Concern             | Proposal                                                                                  |
|---------------------|-------------------------------------------------------------------------------------------|
| Rust toolchain      | Pinned stable in `rust-toolchain.toml`, plus `wasm32-unknown-unknown`.                    |
| Wasm bindgen        | Driven by the CLI, using the `wasm-bindgen` CLI version matching the crate version. Checked at startup. |
| Asset pipeline      | Copy and hash static files. CSS through the built-in pure CSS path, or the Tailwind CLI when configured. |
| Argument parsing    | Lightweight, hand-written parser for `penoos-cli` to keep dependencies minimal. Revisit if it becomes costly (see D3). |
| Linting             | `cargo clippy -- -D warnings`, `rustfmt`, `cargo deny`, and the dependency-rule script.  |
| Documentation       | `cargo doc` with `-D warnings` for missing docs on public items.                          |
| Release             | `cargo-release`-style flow, changelog per crate, semver checks with `cargo-semver-checks`. |
| Minimum Rust        | Declared as `rust-version` in the workspace. Raising it is a MINOR change with a changelog note. |

## 6. Workspace conventions

- One crate per responsibility. Crates are named `penoos-<area>`.
- Public API lives in `lib.rs` re-exports. Internal modules are `pub(crate)`.
- Each crate has a `README.md` with a purpose line, a feature table, and a minimal example.
- Tests live beside code (`#[cfg(test)]`) for unit tests, and in `tests/` for integration tests.
- Examples are workspace members, built and tested in CI so they never rot.
- Commit style follows Conventional Commits, scoped by crate (for example `feat(penoos-router): ...`).
