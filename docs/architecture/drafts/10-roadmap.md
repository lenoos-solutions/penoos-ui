# 10 — Roadmap

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.0      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

Durations are relative (weeks of focused work for a small core team of 3 to 5 engineers) and are estimates for planning, not commitments. Each phase ends with an exit gate. A phase is not complete until its gate passes.

## 1. Phase overview

```mermaid
gantt
    title Penoos UI draft roadmap (relative)
    dateFormat  YYYY-MM-DD
    axisFormat  W%W
    section Foundation
    P0 Repo and decisions          :p0, 2026-12-01, 2w
    P1 Core reactivity             :p1, after p0, 4w
    P2 Platform APIs and web target:p2, after p1, 5w
    section Web product
    P3 View macro and CSR          :p3, after p2, 5w
    P4 Router and SSR and hydration:p4, after p3, 6w
    P5 Components and styling      :p5, after p4, 5w
    P6 CLI, dev server, hot reload :p6, after p4, 6w
    section Breadth
    P7 SSG and PWA                 :p7, after p5, 4w
    P8 Native GTK and desktop      :p8, after p7, 6w
    P9 Android and iOS             :p9, after p8, 8w
    section Release
    P10 Hardening, docs, 1.0 RC    :p10, after p9, 5w
```

The web product (P3 to P7) can run in parallel with early native spikes (P8) once the platform traits are stable.

## 2. Phases

### Phase 0: Foundations (2 weeks)

**Goal**: repository ready for real work and decisions recorded.

Steps:
1. Accept or amend this draft set, and resolve decisions D1 to D4 (see [11](./11-recommendations-and-decisions.md)).
2. Create the workspace with the crate layout from [03](./03-workspace-and-scaffold.md), empty crates with docs.
3. Set up CI: format, clippy, tests, `cargo deny`, dependency-rule script, docs check.
4. Migrate the placeholder folders (`src/`, `modules/`, `scripts/`, `test/e2e/`) to the new layout, with a note in the changelog.
5. Write ADR-001 (reactive model) and ADR-002 (dependency policy) once accepted.

Exit gate: CI green on an empty workspace, decisions D1 to D4 recorded as ADRs.

### Phase 1: Core reactivity (4 weeks)

**Goal**: `penoos-reactive` and `penoos-runtime` with no third-party dependencies.

Steps:
1. Arena, signals, memos, effects, batching, and disposal.
2. Owner tree, context, and error values.
3. Property tests for glitch-freedom and disposal.
4. Benchmark harness for propagation cost (baseline numbers recorded).

Exit gate: core test suite passes, no dependencies in `penoos-reactive` and `penoos-runtime`, baseline benchmark published in the repo.

### Phase 2: Platform APIs and web target (5 weeks)

**Goal**: typed web APIs usable without the UI layer. Includes the platform-trait set.

Steps:
1. `penoos-platform` traits and a fake implementation for tests.
2. `penoos-web-api`: DOM, events, timers, history, media, fetch, storage (local, session, IndexedDB).
3. WebSocket with reconnect policy.
4. `penoos-json` and `penoos-validate`.
5. Browser test setup (`wasm-bindgen-test` in headless Chrome and Firefox).
6. Spike: module-swap feasibility for logic hot reload (time-boxed to 1 week, result recorded as a note).

Exit gate: each P0 module has browser tests; a sample app uses fetch, WebSocket, and storage without the UI layer.

### Phase 3: View macro and CSR (5 weeks)

**Goal**: components render in the browser with fine-grained updates.

Steps:
1. `view!` macro with compile-time element checks and bindings.
2. `#[component]` and `#[derive(Props)]`.
3. Keyed and conditional blocks (`For`, `Show`, `Switch`).
4. Error boundary on web.
5. `penoos-backend-web` and the `counter-csr` example.
6. Macro `trybuild` tests and expansion snapshots.

Exit gate: `counter-csr` and a 1000-row list benchmark run; update benchmark within target.

### Phase 4: Router, SSR, and hydration (6 weeks)

**Goal**: multi-page apps with server rendering.

Steps:
1. `penoos-router` with nested routes, typed params, guards, and loaders.
2. History and memory modes.
3. `penoos-ssr` with escaping, streaming, and serialized loader data.
4. Hydration with mismatch detection in dev.
5. `penoos-server-fn` and an HTTP adapter (one adapter first).
6. `todo-ssr-hydrate` example and Playwright test.

Exit gate: SSR snapshot tests pass, hydration round-trip test passes, example e2e passes.

### Phase 5: Components and styling (5 weeks)

**Goal**: usable component kit with both styling paths.

Steps:
1. Token pipeline: TOML to CSS variables and Rust constants, plus Tailwind preset.
2. Pure CSS path and Tailwind path, with visual parity test.
3. P0 components (see [07](./07-ui-components-and-styling.md) §4) with quality bar.
4. Registry format and index (static JSON).
5. `responsive-dashboard` example.

Exit gate: all P0 components meet the quality bar; visual parity checks pass.

### Phase 6: CLI, dev server, and hot reload (6 weeks)

**Goal**: developer experience that makes the framework enjoyable to use.

Steps:
1. `penoos new`, `build`, `serve`, `doctor`, `test` with golden tests.
2. `penoos add` and `update` with checksums.
3. Dev server with file watcher, debouncer, and WebSocket channel.
4. View hot patch protocol and client runtime support.
5. CSS hot swap and component remount.
6. Error overlay.

Exit gate: edit-to-screen under 1 second for view and style changes on the reference project; protocol tests pass.

### Phase 7: SSG and PWA (4 weeks)

**Goal**: static output and installable offline apps.

Steps:
1. SSG pre-render with dynamic path enumeration and `hydrate = false` option.
2. `blog-ssg` example.
3. PWA manifest and service worker generation with precache and strategies.
4. Update flow and install prompt hook.
5. `pwa-offline` example with offline e2e test.

Exit gate: `blog-ssg` ships zero wasm when configured; `pwa-offline` passes offline navigation test.

### Phase 8: Native GTK and desktop (6 weeks)

**Goal**: first native targets.

Steps:
1. `penoos-backend-gtk` implementing the platform traits for the view tree.
2. Desktop window backend with webview (phase 1 of D2), tokens mapped to CSS.
3. Capability layer: clipboard, file dialog, notifications.
4. `native-gtk-hello` and a desktop example.
5. Packaging helper (Flatpak manifest template).

Exit gate: `native-gtk-hello` runs on Linux CI; backend contract tests pass.

### Phase 9: Android and iOS (8 weeks)

**Goal**: mobile targets with lifecycle and form-factor support.

Steps:
1. Android build via `cargo-ndk` and a host Activity template.
2. Android backend (phase 1 webview; phase 3 native views if D2 chooses it).
3. iOS static library build and Xcode template.
4. iOS backend (WKWebView first).
5. Lifecycle signals, safe areas, and form factor detection on both.
6. `native-android-hello` and `native-ios-hello`.
7. Device and emulator test runs in CI (where hosts are available).

Exit gate: both hello apps run on emulator or simulator; lifecycle test passes.

### Phase 10: Hardening and 1.0 release candidate (5 weeks)

**Goal**: stable, documented, and secure release.

Steps:
1. Public API review and semver freeze for 1.0 crates.
2. Documentation completion: guides per rendering mode, cookbook, migration notes.
3. Security review of SSR escaping, server functions, storage, and plugin permissions.
4. Performance pass on bundle size and update cost.
5. Plugin API documentation and one sample plugin.
6. Release candidate, feedback period, final fixes.

Exit gate: all P0 and P1 requirements in [01](./01-vision-and-scope.md) are met or formally deferred; security review has no open high-severity findings.

## 3. Milestones summary

| Milestone | Phase  | What users can do                                                  |
|-----------|--------|--------------------------------------------------------------------|
| M1        | 2      | Use typed browser APIs (fetch, WebSocket, storage) without the UI  |
| M2        | 3      | Build a CSR counter and lists with fine-grained updates            |
| M3        | 4      | Build a multi-page SSR app with hydration and server functions     |
| M4        | 6      | Create, run, and hot-reload a project from the CLI                 |
| M5        | 7      | Ship a static site and an offline PWA                              |
| M6        | 8      | Run a native GTK or desktop app from the same components           |
| M7        | 9      | Run Android and iOS apps                                           |
| 1.0-rc    | 10     | Release candidate with docs and security review                    |

## 4. Risks and mitigations

| Risk                                              | Likelihood | Impact | Mitigation                                                              |
|---------------------------------------------------|------------|--------|-------------------------------------------------------------------------|
| Logic hot reload via module swap is not feasible  | High       | Medium | Time-boxed spike in phase 2; full reload fallback; view hot patch first |
| Native scope creep (four targets at once)        | High       | High   | Phases 8 and 9 sequential; webview first; capability layer shared       |
| Tailwind dependency on Node slows adoption        | Medium     | Medium | Pure CSS path is first-class; Tailwind CLI standalone binary option      |
| Team lacks mobile expertise                      | Medium     | High   | Hire or contract for Android and iOS; start with webview targets        |
| Performance regressions in core                  | Medium     | High   | Benchmarks in CI from phase 1; regression gate                          |
| Documentation falls behind code                  | High       | Medium | Doc tests and example builds in CI; docs are part of each phase's gate  |
| Scope of "lowest dependency" is misread          | Medium     | Medium | Define the dependency budget explicitly (see [01](./01-vision-and-scope.md)) |

## 5. Steps for the next 30 days (proposal)

1. Review this draft set with the team; collect comments per document.
2. Decide D1 to D4 in a single review session (see [11](./11-recommendations-and-decisions.md)).
3. Create the workspace skeleton and CI (phase 0).
4. Start the core reactivity prototype (phase 1) in a branch, with property tests.
5. Write the counter example as the first acceptance test for the view design.
