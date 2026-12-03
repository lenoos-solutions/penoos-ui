# 03 — Workspace and Scaffold

| Field        | Value      |
|--------------|------------|
| Version      | 0.3.6      |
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
│   │   ├── penoos-ui-reactive/      # signals, memos, effects, stores (no deps)
│   │   ├── penoos-ui-runtime/       # scheduler, owners, context, error boundary
│   │   └── penoos-ui-platform/      # platform traits (Renderer, Clock, Storage, Network)
│   ├── platform-api/
│   │   ├── penoos-ui-web-api/       # typed DOM, fetch, WebSocket, WebRTC, storage
│   │   ├── penoos-ui-json/          # JSON encode/decode (optional serde feature)
│   │   └── penoos-ui-validate/      # validation rules and typed errors
│   ├── framework/
│   │   ├── penoos-ui-view/          # view tree types and binding model
│   │   ├── penoos-ui-macros/        # proc macros: view!, component, route, server_fn
│   │   ├── penoos-ui-router/        # nested routes, params, guards, loaders
│   │   ├── penoos-ui-ssr/           # server rendering, streaming, hydration data
│   │   ├── penoos-ui-ssg/           # static pre-rendering
│   │   ├── penoos-ui-pwa/           # manifest, service worker, offline strategies
│   │   ├── penoos-ui-state/         # store persistence, migrations, journal and recovery
│   │   ├── penoos-ui-server-fn/     # RPC functions over HTTP, typed codecs
│   │   └── penoos/               # facade crate: re-exports with feature flags
│   ├── backends/
│   │   ├── penoos-ui-backend-web/   # DOM renderer (implemented in crates/platform-api/ with the other web crates)
│   │   ├── penoos-ui-backend-ssr/   # HTML string renderer
│   │   ├── penoos-ui-backend-gtk/   # GTK 4 renderer
│   │   ├── penoos-ui-backend-desktop/ # desktop window and webview or native widgets
│   │   ├── penoos-ui-backend-android/ # JNI bridge and Android views
│   │   └── penoos-ui-backend-ios/   # UIKit bridge
│   ├── ui/
│   │   ├── penoos-ui-tokens/     # design tokens, themes, CSS variables
│   │   └── penoos-ui-components/ # reference component set (also copy-in source)
│   └── tooling/
│       ├── penoos-ui-cli/           # `penoos` binary
│       ├── penoos-ui-devserver/     # file watch, rebuild, hot-reload channel
│       ├── penoos-ui-hot-reload/    # view diff and patch protocol
│       ├── penoos-ui-plugin-api/    # plugin traits and manifest
│       └── penoos-ui-test-utils/    # test harness, fake platform, snapshot helpers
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

Note: the current repository already uses `src/`, `modules/`, and `test/e2e/` placeholders. The migration to the layout above is a MAJOR decision for the first implementation milestone. The mapping is listed in [10-roadmap.md](./10-roadmap.md) (phase 0). The full target tree, with test and agent locations, is in [29-project-structure-plan.md](./29-project-structure-plan.md).

## 2. Crate map and responsibilities

| Crate                       | Layer         | Public | Default feature | Depends on (external)                  |
|-----------------------------|---------------|--------|-----------------|----------------------------------------|
| penoos-ui-reactive             | Core          | yes    | on              | none                                   |
| penoos-ui-runtime              | Core          | yes    | on              | none                                   |
| penoos-ui-platform             | Core          | yes    | on              | none                                   |
| penoos-ui-web-api              | Platform API  | yes    | on (web only)   | wasm-bindgen, web-sys                  |
| penoos-ui-json                 | Platform API  | yes    | on              | none; optional serde                   |
| penoos-ui-validate             | Platform API  | yes    | on              | none                                   |
| penoos-ui-view                 | Framework     | yes    | on              | none                                   |
| penoos-ui-macros               | Framework     | yes    | on              | syn, quote, proc-macro2 (build-time only) |
| penoos-ui-router               | Framework     | yes    | on              | none                                   |
| penoos-ui-ssr                  | Framework     | yes    | off             | none                                   |
| penoos-ui-ssg                  | Framework     | yes    | off             | penoos-ui-ssr                             |
| penoos-ui-pwa                  | Framework     | yes    | off             | penoos-ui-web-api                         |
| penoos-ui-state                | Framework     | yes    | off             | penoos-ui-reactive, penoos-ui-platform (traits) |
| penoos-ui-server-fn            | Framework     | yes    | off             | optional HTTP server adapters          |
| penoos (facade)             | Framework     | yes    | n/a             | feature-gated re-exports               |
| penoos-ui-backend-web          | Backend       | yes    | on (wasm)       | wasm-bindgen, web-sys                  |
| penoos-ui-backend-ssr          | Backend       | yes    | off             | none                                   |
| penoos-ui-backend-gtk          | Backend       | yes    | off             | gtk4 bindings                          |
| penoos-ui-backend-desktop      | Backend       | yes    | off             | window and webview bindings            |
| penoos-ui-backend-android      | Backend       | yes    | off             | JNI bindings                           |
| penoos-ui-backend-ios          | Backend       | yes    | off             | Objective-C bridge bindings            |
| penoos-ui-tokens            | UI            | yes    | on              | none                                   |
| penoos-ui-components        | UI            | yes    | off             | framework crates                       |
| penoos-ui-web-ext              | Platform API  | yes    | off             | wasm-bindgen, web-sys (see [12](./12-web-apis-extended.md)) |
| penoos-ui-ai-local             | Platform API  | yes    | off             | optional local runtime (see R13 in [11](./11-recommendations-and-decisions.md)) |
| penoos-ui-pdf-core             | Domain        | yes    | off             | none (std only)                        |
| penoos-ui-pdf-render           | Domain        | yes    | off             | penoos-ui-pdf-core, rasterizer (see [13](./13-pdf-subsystem.md)) |
| penoos-ui-pdf-annot            | Domain        | yes    | off             | penoos-ui-pdf-core                        |
| penoos-ui-pdf-sign             | Domain        | yes    | off             | crypto crate (optional, see [13](./13-pdf-subsystem.md) §3.3) |
| penoos-ui-pdf-viewer           | Domain        | yes    | off             | penoos-ui-view, penoos-ui-pdf-render         |
| penoos-ui-pdf-media            | Domain        | yes    | off             | penoos-ui-web-ext (sandboxed media)       |
| penoos-ui-3d-math              | Domain        | yes    | off             | none                                   |
| penoos-ui-3d-scene             | Domain        | yes    | off             | penoos-ui-3d-math                         |
| penoos-ui-3d-loaders           | Domain        | yes    | off             | penoos-ui-3d-scene                        |
| penoos-ui-3d-gfx               | Domain        | yes    | off             | wgpu or WebGL bindings (see [14](./14-model-3d-renderer.md)) |
| penoos-ui-3d-view              | Domain        | yes    | off             | penoos-ui-view, penoos-ui-3d-gfx             |
| penoos-ui-a11y-check           | Quality       | yes    | dev and test    | none (rule engine in-house)            |
| penoos-ui-security-tests       | Quality       | no     | dev only        | none                                   |
| penoos-ui-bench                | Quality       | no     | dev only        | none (std timers)                      |
| penoos-ui-cli                  | Tooling       | binary | n/a             | clap-free argument parser (see §5)     |
| penoos-ui-devserver            | Tooling       | no     | n/a             | std networking, file watcher           |
| penoos-ui-hot-reload           | Tooling       | yes    | off (dev only)  | penoos-ui-view                            |
| penoos-ui-plugin-api           | Tooling       | yes    | n/a             | none                                   |
| penoos-ui-test-utils           | Tooling       | yes    | dev-dep only    | none                                   |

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
| `canvas`       | Canvas 2D and WebGL/WebGPU surfaces (requires `web-api`) |
| `cookie`       | Cookie API with typed attributes and Cookie Store API |
| `svg`          | SVG create, query, and animate helpers, with sanitization |
| `location`     | Geolocation and location permission handling         |
| `navigation`   | Navigation API integration and history helpers       |
| `speech`       | Text-to-speech and speech recognition (consent required) |
| `ai-local`     | Local model runtime behind a trait (consent required) |
| `storage`      | Local, session, and Cache Storage behind one trait   |
| `storage-idb`  | IndexedDB adapter (requires `storage`)               |
| `pdf`          | PDF core, render, and viewer (default off in all presets) |
| `pdf-sign`     | Digital signature verification and signing (requires `pdf`) |
| `3d`           | 3D scene, loaders, and renderer (default off)        |
| `a11y-check`   | Accessibility rule checks in dev and test builds     |
| `security-tests` | OWASP test suite (test builds only)                |
| `bench`        | Benchmark and profiling hooks (never in release)     |

Rules:

- The default feature set is empty for `penoos`, except what a project template selects.
- Mutually exclusive backends are checked at compile time with `compile_error!` when two platform backends are enabled in one target.
- CI tests a feature matrix generated from this table (see [09-extensibility-testing-docs.md](./09-extensibility-testing-docs.md)).
- Heavy modules (`pdf`, `3d`, `ai-local`) must not be enabled by a preset. They are added explicitly.
- Dev-only features (`hot-reload`, `devtools`, `a11y-check`, `bench`) fail the release build if they are enabled in a release profile.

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
| Rust toolchain      | Stable, pinned in `rust-toolchain.toml` with `rustfmt`, `clippy`, `rust-src`, and `wasm32-unknown-unknown`. Reference toolchain is rustc 1.100. `scripts/install-dev-tools.sh` checks and installs the rest (mobile targets, `cargo-deny`, `wasm-bindgen-cli`). |
| Wasm bindgen        | Driven by the CLI, using the `wasm-bindgen` CLI version matching the crate version. Checked at startup. |
| Asset pipeline      | Copy and hash static files. CSS through the built-in pure CSS path, or the Tailwind CLI when configured. |
| Argument parsing    | Lightweight, hand-written parser for `penoos-ui-cli` to keep dependencies minimal. Revisit if it becomes costly (see D3). |
| Linting             | `cargo clippy -- -D warnings`, `rustfmt`, `cargo deny`, and the dependency-rule script. `penoos fmt` and `penoos lint` cover `view!` bodies ([08](./08-tooling-cli-devtools.md) §3.1). |
| Documentation       | `cargo doc` with `-D warnings` for missing docs on public items.                          |
| Release             | `cargo-release`-style flow, changelog per crate, semver checks with `cargo-semver-checks`. |
| Minimum Rust        | Declared as `rust-version = "1.100"` in `[workspace.package]`, inherited by every member (approved). Raising it is a MINOR change with a changelog note. |

## 6. Workspace conventions

- One crate per responsibility. Crates are named `penoos-ui-<area>`. Every crate and example follows this prefix (doc 29 §1).
- Public API lives in `lib.rs` re-exports. Internal modules are `pub(crate)`.
- Each crate has a `README.md` with a purpose line, a feature table, and a minimal example.
- Tests live beside code (`#[cfg(test)]`) for unit tests, and in `tests/` for integration tests.
- Examples are workspace members, built and tested in CI so they never rot.
- Commit style follows Conventional Commits, scoped by crate (for example `feat(penoos-ui-router): ...`).
