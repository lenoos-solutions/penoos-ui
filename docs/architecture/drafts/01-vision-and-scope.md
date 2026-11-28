# 01 — Vision and Scope

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.0      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. Vision

Penoos UI is a Rust-first, fine-grained UI framework that lets one codebase and one component model target:

- **Web**: CSR (SPA), SSR, SSG, hydration, and installable PWA.
- **Native**: Android, iOS, GTK, and desktop (Windows, macOS, Linux).
- **Form factors**: desktop, tablet, mobile, with responsive layout as a first-class concern.

The framework is designed to be **simple at the surface, robust in the core, and flexible at the edges**.
Users can adopt the full stack or only selected parts (for example, only the reactive core, only the router,
or only the DOM/web-API layer) inside an existing project.

## 2. Goals

| ID   | Goal                                                                                              | Priority |
|------|---------------------------------------------------------------------------------------------------|----------|
| G1   | Fine-grained reactive core with no virtual DOM diffing on the hot path                            | P0       |
| G2   | Rendering modes: CSR, SSR, SSG, and hydration, sharing one component model                        | P0       |
| G3   | Low-level, typed Rust API for DOM, fetch, WebSocket, WebRTC, storage, JSON, and validation        | P0       |
| G4   | Lowest possible dependency footprint: the core has no third-party runtime crates beyond the wasm bridge | P0 |
| G5   | Copy-in component system with a registry and CLI, in the spirit of rust-ui                        | P0       |
| G6   | Styling via Tailwind or pure CSS, with design tokens as the shared contract                        | P0       |
| G7   | Hot reload in development (view and style changes applied without a full rebuild, when possible)  | P0       |
| G8   | Router with nested routes, lazy loading, and typed params for web and native                      | P0       |
| G9   | Native targets: Android, iOS, GTK, and desktop, behind a single backend trait                     | P1       |
| G10  | PWA support: manifest, service worker generation, offline caching, install prompt                 | P1       |
| G11  | Pluggable and extendable: plugins can add macros, components, renderers, middleware, and CLI commands | P1  |
| G12  | Best-in-class documentation, tests, and runnable examples for each rendering mode                 | P0       |
| G13  | Good runtime performance: small wasm bundles, fast first paint, and low update cost               | P0       |

## 3. Non-goals (for 1.0)

- Not a general-purpose game engine or GPU renderer. Canvas and WebGPU are accessible through the low-level API, but not wrapped as a UI toolkit.
- Not a backend framework. Server functions and SSR are provided, but databases, auth providers, and ORMs are out of scope.
- Not a full re-implementation of every browser API on day one. Coverage grows by phase (see [10-roadmap.md](./10-roadmap.md)).
- Not a clone of React or Vue APIs. Concepts are borrowed where they help (components, props, slots, context), but the Rust API is idiomatic.
- Not committed to one native rendering technology. The choice is a decision (see [11-recommendations-and-decisions.md](./11-recommendations-and-decisions.md), D2).

## 4. Target users and personas

| Persona                     | Needs                                                                 | Typical usage                          |
|-----------------------------|-----------------------------------------------------------------------|----------------------------------------|
| Rust backend developer      | Write UI in Rust with server functions and shared types               | Full-stack SSR app                     |
| Frontend developer (TS/Vue/React) | Familiar component model, good tooling, quick start              | SPA or PWA with CSS/Tailwind           |
| Mobile/desktop developer    | One codebase for native shells                                        | Android, iOS, GTK, desktop app        |
| Library author              | Stable extension points, plugin API                                   | Component kit, renderer, or CLI plugin |
| Enterprise team             | Predictable releases, docs, tests, security posture                   | Long-lived internal apps               |

## 5. Functional requirements

### 5.1 Core

- FR-1 (P0): Reactive primitives: signal, memo, effect, resource, and stores with fine-grained updates.
- FR-2 (P0): Component model with typed props, children, slots, and context.
- FR-3 (P0): Declarative view macro with compile-time checks for element and attribute names.
- FR-4 (P0): Lifecycle hooks: mount, cleanup, and error boundaries.

### 5.2 Platform

- FR-5 (P0): Typed DOM access (elements, events, attributes, classes, styles, refs) on web.
- FR-6 (P0): Fetch with typed request/response, streaming bodies, abort, and timeouts.
- FR-7 (P0): WebSocket client with reconnect policy and typed messages.
- FR-8 (P1): WebRTC data channels, media tracks, and signalling hooks.
- FR-9 (P0): Storage: `localStorage`, `sessionStorage`, IndexedDB, and Cache Storage, behind one trait.
- FR-10 (P0): JSON encode/decode with serde-compatible derive as an optional feature.
- FR-11 (P0): Validation: declarative rules and typed errors, usable on client and server.

### 5.3 Rendering and routing

- FR-12 (P0): CSR, SSR (streaming and non-streaming), SSG (build-time pre-render), and hydration.
- FR-13 (P0): Router with nested routes, params, guards, and loaders (see 05).
- FR-14 (P1): PWA: manifest, service worker, offline strategy, and update flow.
- FR-15 (P1): Native backends: Android, iOS, GTK, and desktop, with platform capability access.

### 5.4 Tooling

- FR-16 (P0): CLI to create, build, serve, and add components (`penoos new`, `penoos dev`, `penoos build`, `penoos add`).
- FR-17 (P0): Dev server with hot reload over WebSocket.
- FR-18 (P1): Macros for components, routes, and server functions.
- FR-19 (P1): Devtools: component tree, signal graph, and performance timeline.

### 5.5 Extensibility

- FR-20 (P1): Plugin API for CLI commands, build steps, macros, components, and renderers.
- FR-21 (P1): Feature flags so projects enable only the modules they use.

## 6. Non-functional requirements (quality attributes)

| Attribute       | Target (1.0)                                                                                 |
|-----------------|----------------------------------------------------------------------------------------------|
| Performance     | Hello-world CSR wasm bundle under 60 KB gzipped (core + DOM, no router). Update of one signal touches only its bound nodes. |
| Bundle size     | Each optional module is opt-in; unused modules are removed by the linker and must not appear in the bundle. |
| Dependencies    | Core crates: at most `wasm-bindgen` and `web-sys` on web targets. Other dependencies are optional features. |
| Compatibility   | Rust stable, the last two stable releases minimum. Modern evergreen browsers. Android API 26+, iOS 15+, GTK 4.10+. |
| Security        | No `unsafe` in public API surface without review. SSR escapes output by default. CSP-friendly output (no inline script without nonce). |
| Accessibility   | Components follow WAI-ARIA patterns. Focus management is tested.                              |
| Reliability     | Panics in one component subtree are isolated by error boundaries on web.                      |
| Observability   | Structured dev logs; optional tracing hooks behind a feature flag.                            |
| Maintainability | Crates have a single responsibility, documented public APIs, and semver discipline.           |
| Documentation   | Every public item documented. Every rendering mode has a runnable example and a guide.        |

## 7. Assumptions and constraints

- Web targets run on WebAssembly. Native targets run compiled Rust with platform UI bindings.
- "Lowest dependency" is interpreted as: the core has few and stable dependencies, and every heavier integration (serde, tokio, hyper, GTK, JNI, Objective-C bridges) is opt-in. A true zero-dependency build is not possible on web targets because DOM access requires `wasm-bindgen`/`web-sys`.
- Tailwind requires either the Tailwind CLI or a Node toolchain at build time. The framework must also support pure CSS without any Node dependency.

## 8. Success criteria

- A new user creates, runs, and hot-reloads a CSR app in under 5 minutes using only the docs.
- The same component code renders on web (CSR and SSR) and on at least one native target.
- Each rendering mode has a tested example in the repository.
- The core crates stay within the dependency budget defined in NFR "Dependencies".
