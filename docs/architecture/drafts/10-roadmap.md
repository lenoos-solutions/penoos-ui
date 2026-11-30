# 10 — Roadmap

| Field        | Value      |
|--------------|------------|
| Version      | 0.67.0      |
| Status       | Draft      |
| Last updated | 2026-11-29 |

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
    section 1.x feature train
    P11 PDF core and extended web APIs :p11, after p10, 6w
    P12 PDF interactive and 3D core    :p12, after p11, 6w
    P13 PDF signing and 3D animation   :p13, after p12, 6w
    P14 Local AI, speech, native 3D    :p14, after p13, 6w
    P15 Rendering and theming tests    :p15, after p14, 4w
    P16a Rich editor and onscreen keyboard  :p16a, after p15, 3w
    P16b Components, gestures, APIs         :p16b, after p15, 3w
```

The web product (P3 to P7) can run in parallel with early native spikes (P8) once the platform traits are stable.

Phases 11 to 16 are the 1.x feature train. They start after the 1.0 release candidate and do not block 1.0, except where a feature is listed as P0 in [01](./01-vision-and-scope.md). Durations are estimates. Phase 14 covers native 3D on desktop, and WebXR and AR or VR remain post-1.0 (see [14](./14-model-3d-renderer.md) §14). Phase 15 completes the rendering, display, and theming test suite (see [18](./18-rendering-and-displays.md) §10 and [19](./19-theming-and-configuration.md)). Phase 16 adds the rich editor, onscreen keyboard, gesture directives, composables, and the P1 and P2 items from [25](./25-ui-components-catalog.md) and [26](./26-web-platform-api-catalog.md). The P0 responsive primitive is in phase 5, so the 1.0 path does not wait for phase 16.

## 2. Phases

### Phase 0: Foundations (2 weeks)

**Goal**: repository ready for real work and decisions recorded.

Steps:
1. Accept or amend this draft set. Decisions D1 to D4 are accepted (see [11](./11-recommendations-and-decisions.md)).
2. Create the workspace with the crate layout from [03](./03-workspace-and-scaffold.md), empty crates with docs.
3. Set up CI: format, clippy, tests, `cargo deny`, dependency-rule script, docs check.
4. Migrate the placeholder folders (`src/`, `modules/`, `scripts/`, `test/e2e/`) to the new layout, per [29](./29-project-structure-plan.md) §5, with a note in the changelog.
5. Write ADR-001 (reactive model) and ADR-002 (dependency policy) once accepted.
6. Install the git hooks with `scripts/install-hooks.sh` and check that they match the CI checks in [AGENTS.md](../../../AGENTS.md) §4.

Exit gate: CI green on an empty workspace, decisions D1 to D4 recorded as ADRs, and the hooks run on a clean clone.

### Phase 1: Core reactivity (4 weeks)

**Goal**: `penoos-reactive` and `penoos-runtime` with no third-party dependencies.

Steps:
1. Arena, signals, memos, effects, batching, and disposal (done in `penoos-reactive`).
2. Owner tree, context, and error values (done in `penoos-reactive`: `provide`, `use_context`, and `ReactiveError`).
3. Property tests for glitch-freedom and disposal (done: randomised graph model test and diamond, disposal tests in `penoos-reactive/tests/behaviour.rs`).
4. Watchers (`watch` with `Post` and `Sync` flush) and Pinia-style stores with state, getters, actions, and reset (done in `penoos-reactive`, 05 §1.1, §3.1).
5. `penoos-runtime`: a single-threaded executor for `!Send` futures and an error boundary (`guard`) for `Result` and panics, with no dependencies (done, 04 §5, 05 §2.6).

Exit gate: core test suite passes, no dependencies in `penoos-reactive` and `penoos-runtime`, baseline benchmark published in the repo.

### Phase 2: Platform APIs and web target (5 weeks)

**Goal**: typed web APIs usable without the UI layer. Includes the platform-trait set.

Steps:
1. `penoos-platform` traits and a fake implementation for tests. (Done: `Clock`, `KeyValueStore`, and `Network` ports in `crates/core/penoos-platform`, with `FakeClock`, `MemoryStore`, and `FakeNetwork` in `fake`, and tests in `tests/ports.rs`.)
2. `penoos-web-api`: done. `WebClock`, `WebStorage` (local and session), `FetchNetwork`, `WebSocket` (text and binary frames), `ReconnectingSocket`, `IndexedDb`, DOM helpers, `Listener`, `Timeout`/`Interval`, `History`, and `MediaQuery`, all in `crates/platform-api/penoos-web-api`. Each module has browser tests in `tests/browser.rs`: 15 tests, passing in headless Chrome and Firefox.
3. WebSocket with reconnect policy. Done: `ReconnectPolicy` (host-tested backoff), `WebSocket` (text and binary frames, drop-based cleanup), and `ReconnectingSocket` (socket plus policy, timer-driven retries, `close()` stops retries). Known gap: binary receive has no browser test because there is no echo server.
4. `penoos-json` and `penoos-validate`. (Both done. `penoos-json`: strict parser with depth and size limits, path-aware `Decode`, and a junk-input test in `crates/platform-api/penoos-json/tests/json.rs`. `penoos-validate`: rules, schema, and nested error tree in `crates/platform-api/penoos-validate/tests/validation.rs`.)
5. Browser test setup. Done: `wasm-bindgen-test` runs in headless Chrome (`.cargo/config.toml` runner) and Firefox (`GECKODRIVER`). Firefox runs pass every test, but the runner exits non-zero after teardown because the local geckodriver is a snap. That is an environment gap, documented in `crates/platform-api/penoos-web-api/README.md`.
6. Spike: module-swap feasibility for logic hot reload. Done in `examples/module-swap-spike` (`penoos-module-swap-spike`). A wasm logic module is replaced by a new instance over one host-owned memory, and state survives the swap in both directions. Rule: state lives at host-reserved addresses, not in module data segments. Node harness: `node examples/module-swap-spike/swap-test.mjs`. Limits and what Phase 4 must still build (the CLI pipeline, layout migrations, and full-reload fallback) are in that crate's README. Closes OQ-TOOL-01.

Exit gate: met. Each P0 module has browser tests, and `examples/platform-sample` uses fetch, WebSocket, and storage through the ports with no UI layer. Its host tests run with fakes, and its browser tests use the real adapters in Chrome and Firefox. Step 6 (module-swap spike) is also done, so Phase 2 is complete.

### Phase 3: View macro and CSR (5 weeks)

**Goal**: components render in the browser with fine-grained updates.

Steps:
1. `view!` macro with compile-time element checks and bindings. Done: `penoos-macros` (parser, expansion, catalogue) and `penoos-view` (renderer trait, mount, recording renderer). Behavior tests and `trybuild` compile-fail tests pass.
2. `#[component]` and `#[derive(Props)]`. Done: `#[derive(Props)]` generates a `<Name>Builder` with `build()` returning `PropsError` for a missing required prop, `Option` fields default to `None`, and `#[prop(default = expr)]` sets a default. `#[component]` checks PascalCase, one props argument, and synchronous. Tests and `trybuild` cases pass. Props validation (`#[prop(validate)]`) is done in step 7.
3. Keyed and conditional blocks. Done: `show`, `switch`, and `for_each` in `penoos-view` (`block.rs`). Each branch or item has its own scope that is disposed on removal. `for_each` keys items, keeps nodes of unchanged items, and rebuilds changed values. Behavior tests cover toggling, arm switching, identity after reorder, effect disposal, and duplicate keys. Macro syntax follows in step 6.
4. Error boundary. Done: `boundary` in `penoos-view` (`boundary.rs`) builds its subtree in a scope under `catch_unwind`. A panic disposes that scope, so its effects stop, and the fallback renders with the panic message at the boundary's position. Behavior tests cover success, `&str` and formatted panic payloads, effect disposal, and placement. Guarding late effect errors and the web target follow in step 5.
5. `penoos-backend-web` and the `counter-csr` example. Done: `WebRenderer` in `penoos-backend-web` implements the `Renderer` trait over `web-sys` and keeps event closures alive. Five browser tests cover elements, text, attributes, classes, listeners, `insert_before`/`remove_child` ordering, `show`, and keyed `for_each` reordering on real nodes. `examples/counter-csr` is the Phase 3 exit gate. A click updates only the text binding, and a browser test checks that. Handlers stay `FnMut()` until a web-only payload API is added. The crate lives in `crates/platform-api/` next to the other web crates.
6. Macro syntax and tests. Done: `view!` accepts `<Show when={expr}>` and `<For each={items} key={|item| key} item="name">`. Each must be a direct child of an element and takes exactly one child. Both expand to the `show` and `for_each` blocks. Behavior tests cover toggling and list updates. `trybuild` cases cover a missing `when` and a missing `item`. Expansion snapshots are not used: the behavior and compile-fail tests check the generated code, so no separate expansion crate or `cargo expand` step is needed.
7. Props (one-way and validated), `model` two-way binding, default, named, and scoped slots, built-in directives, and hooks with lifecycle (05 §2, §9, §10). Partly done: `#[prop(validate = fn)]` runs after the values are built and reports a rejected value through `PropsError::invalid`. `WebRenderer` releases the listeners of a removed subtree when `remove_child` detaches it, and a browser test checks it. `Prop<T>` (read-only) and `Model<T>` (two-way) are in `penoos-view` (`prop.rs`). Tests show that a child effect follows parent updates, that a model write reaches the parent once, and that both work as `#[derive(Props)]` fields. Lifecycle hooks are done. `on_cleanup` (`penoos-reactive`) runs LIFO when a scope is disposed, after its child scopes. `on_mount` (`penoos-view`) runs once the nodes are in the tree. Tests cover cleanup order, child-before-parent order, that `mount` hooks wait for the caller to attach the root, and that a branch hook sees its node. `model:value={model}` binds a form control to a `Model<String>` in both directions. The renderer gained `read_value` and `write_value`. Tests cover the initial value, model writes reaching the control, and an `input` event writing back. Listeners now follow scopes: `Renderer::add_listener` returns a `ListenerId`, and the `add_listener` helper removes it when the owning scope is disposed. Slots are done: `Slot` and `ScopedSlot` in `penoos-view` (`slot.rs`) build content under the parent's scope (through the new `penoos_reactive::Owner`) and stop it when either the parent or the rendering scope is disposed. Built-in directives done: `style:prop={expr}`, `show={cond}`, `ref={handle}`, and custom `use:name={value}` with the `Directive` trait (`mounted`, `updated`, `unmounted`). Browser tests cover scope-disposal listener cleanup, `model:` on a real `<input>`, and style properties. The 1000-row list benchmark is done: `cargo bench -p penoos-view` (recording renderer, every scenario within a 250 ms budget) and a Chrome test on the real DOM (create and clear 1000 rows under a 1 s budget). Deferred inside step 7: the `slot:` template syntax and `can:` (they need component tags in `view!` and the ACL provider, Phase 4 step 10), and `once`/`html`. Event modifiers are done (`on:click.prevent` and the others) through `ListenerOptions`, without an event payload API.

Exit gate: met. `counter-csr` and the 1000-row list benchmark run, and the update scenarios are within budget. Phase 3 is complete apart from the deferred items listed in step 7.

### Phase 4: Router, SSR, and hydration (6 weeks)

**Goal**: multi-page apps with server rendering.

Steps:
1. `penoos-router` with nested routes, typed params, guards, and loaders. Partly done: nested and named routes, typed params, glob and rest patterns, priority and conflict detection, `url_for`, guards and hooks, runtime route changes, `Outlet` and `link`. Loaders wait for step 3 (they need the SSR data path). See doc 05 §4.9.
2. History and memory modes. Done: `History`, `MemoryHistory`, and `BrowserHistory` (`penoos-backend-web`) with popstate handling and undo of a cancelled move. Hash and static modes are open.
3. `penoos-ssr` with escaping, streaming, and serialized loader data. Partly done: escaping, the HTML renderer, the document shell with safe loader-data embedding, and shell/tail split for streaming (06 §3.2.1). Async loaders and suspended regions are open.
4. Hydration with mismatch detection in dev. Done: compare-and-swap hydration with a DOM-path mismatch report (06 §3.3.1). Adopting server nodes in place is open.
5. `penoos-server-fn` and an HTTP adapter (one adapter first). Done: `penoos-server-fn` has `ServerFns` (typed and raw JSON functions, content-type and same-origin checks, panic and internal-error masking), a strict HTTP/1.1 parser and writer with hard limits, a std-only `Server` (read timeout, connection limit, 503 when busy), and the client `call` over any `Network`. The built-in server is the first adapter. 403 for a denied call is covered by `ServerFnError::Forbidden`; the ACL provider arrives with step 12.
6. `todo-ssr-hydrate` example and Playwright test. Done: `examples/todo-ssr-hydrate` (server, view, hydration, server function) with 7 server tests and a 7-step Chrome test driven by `playwright-core` (`e2e/todo.spec.mjs`).
7. Modular stores, route-scoped store modules, and Vue-style router concepts (05 §3.2, §4.5). Partly done: `penoos-state` (registry, namespaced ids, scopes, route-scoped modules with `persist`). Keep-alive, lazy routes, and the other Vue-style router items are open.
8. Provider contract for theme, locale, layout, and ACL, with nesting rules (22 §2). Done for theme, layout, and ACL (`penoos-providers`, `penoos-acl`); locale arrives with Phase 5 step 7.
9. Layout provider with named shells and `meta.layout` (22 §5). Done: `LayoutProvider` and `follow_router`. The shell components themselves are Phase 5.
10. `can:action` directive and route and feature access checks (05 §9.2, 22 §6.2, §6.3, §6.5). Done: `can:verb`, `access_guard`, and `Acl::check` for features. `Gate` needs the UI kit (Phase 5).
11. ACL provider with sync and async rules, caching, and timeouts (22 §6.4). Done except timeouts, which need a timer port.
12. Server-side re-check of access in server functions, returning 403 (22 §6.6). Done: `Policy::require`, `From<Denied>`, and a test that an action with no rule is refused.

Exit gate: SSR snapshot tests pass, hydration round-trip test passes, example e2e passes. Met for steps 1 to 6. Steps 7 to 12 are done apart from keep-alive, lazy routes, async loaders and suspended regions, hash and static router modes, ACL timeouts, and `Gate`, which are tracked in the step notes above.

### Phase 5: Components and styling (5 weeks)

**Goal**: usable component kit with both styling paths.

Steps:
1. Token pipeline: TOML to CSS variables and Rust constants, plus Tailwind preset. Done: `penoos-ui-tokens` (19 §4.1).
2. Pure CSS path and Tailwind path, with visual parity test. Partly done: the pure CSS path is complete and tested in Chrome. The Tailwind preset exists, but components have no Tailwind classes yet, so there is no parity test (07 §8.1).
3. P0 components (see [07](./07-ui-components-and-styling.md) §4) with quality bar. Done for P0 code and tests: 23 registry entries include base plus the P0 kit. The P1/P2 pass adds 31 catalogue entries, for 54 registry entries total. Remaining work is the Tailwind visual-parity test and final reference-browser checks.
4. Registry format and index (static JSON). Done: `registry/`, `penoos-registry` (07 §8.1). `penoos add` and `update` are Phase 6.
5. `responsive-dashboard` example. Done: `examples/responsive-dashboard` (components, providers, English and Persian catalogs with right-to-left, `layout_switch`, theme), with 8 server-render tests. A browser resize test is open because a wasm test cannot resize its window.
6. Custom directives with capability checks and the directive test suite (05 §9.3). Done: `Capability`, `Directive::requires`, `Renderer::supports`; the server skips browser-only directives. The app-wide `app.directive("name", ..)` registry is open.
7. `LocaleProvider`, typed message catalogs from TOML, and the `t!` macro, with fallback chains (22 §4). Done (22 §4.8), except that typed keys are constants and not yet a generated `Key` enum.
8. Theme handle `use_theme` on top of the theme provider (22 §3). Done (22 §3.1).
9. Responsive primitive: breakpoint tokens, the layout switch, and the Penoos `useMediaQuery` composable. Done (22 §3.1) (not a Quasar composable; see [25](./25-ui-components-catalog.md) Responsive and [27](./27-ui-directives-and-composables.md) §4).

Exit gate: all P0 component code is present: all 25 P0 entries are represented in `penoos-ui-components` or `text_field`/`form` behavior, and 54 registry entries are registered. Public components are one Rust module per component file; private implementation breadth does not change the public layout. The pure CSS path is tested; the Tailwind component utility layer and visual parity reference suite remain open. Steps 1, 3 to 9 are done.

### Phase 6: CLI, dev server, and hot reload (6 weeks)

**Goal**: developer experience that makes the framework enjoyable to use.

Steps:
1. `penoos new`, `build`, `serve`, `doctor`, `test` with golden tests. Done for first pass: `new`, `doctor`, `build`, `serve`, and `test` are in `penoos-cli` (08 §1.1). Live static serving and watch integration remain follow-ups.
2. `penoos add` and `update` with checksums. Partly done: `add` and `list` with checksums, edit detection, and `penoos.lock`. `update` with a diff is open.
3. Dev server with file watcher, debouncer, and WebSocket channel. First pass: `penoos-hot-reload` and `penoos-devserver` implement snapshots, patches, change classes and coalescing; WebSocket I/O and the file watcher are follow-ups.
4. View hot patch protocol and client runtime support. Partly done: the protocol and remount/value patches exist in `penoos-hot-reload`; client runtime support is pending.
5. CSS hot swap and component remount.
6. Error overlay.
7. `penoos i18n check` for missing keys, unused keys, and placeholder mismatches across locales (22 §4). Done (08 §1.1).
8. `penoos fmt` and `penoos lint` for `view!` bodies and components, with the rule set in 08 §3.1 and golden and idempotence tests.

Exit gate: edit-to-screen under 1 second for view and style changes on the reference project; protocol tests pass.

### Phase 7: SSG and PWA (4 weeks)

**Goal**: static output and installable offline apps.

Steps:
1. SSG pre-render with dynamic path enumeration and `hydrate = false` option. Done (06 §4.1).
2. `blog-ssg` example. Done.
3. PWA manifest and service worker generation with precache and strategies. Done (06 §5.1).
4. Update flow and install prompt hook. Done as page attributes and functions (06 §5.1). A Rust hook is open.
5. `pwa-offline` example with offline e2e test. Done.
6. Persisted and recoverable state in `penoos-state`: versioned persistence, migrations, journal, snapshots, and replay (05 §11). Done: `Persisted`, `Recoverable`, migration closures, snapshot and journal keys, backup, quota degradation, reset and clear, replay and bad-checksum reports (05 §11.8).

Exit gate: `blog-ssg` ships zero wasm when configured (met); `pwa-offline` passes offline navigation test (met). Step 6 is done, so Phase 7 is complete. Debounced writes and the cross-tab adapter remain follow-ups.

### Phase 8: Native GTK and desktop (6 weeks)

**Goal**: first native targets.

Steps:
1. `penoos-backend-gtk` implementing the platform traits for the view tree. Done: native tree, attributes, classes, styles, form values, listeners, capability support, and subtree listener cleanup. The `gtk4` feature opens a real GTK 4 window when `libgtk-4-dev` is present.
2. Desktop window backend with webview (phase 1 of D2), tokens mapped to CSS. Partly done: `penoos-backend-desktop` has an explicit `Native` or `Webview` mode and the native GTK renderer. Webview execution needs `wry`/platform window dependencies.
3. Capability layer: clipboard, file dialog, notifications. Partly done: GTK capabilities are declared. Real clipboard, file-dialog and notification adapters remain platform bindings.
4. `native-gtk-hello` and a desktop example. Done.
5. Packaging helper (Flatpak manifest template).
6. Native number, date, and plural formatting through ICU4X behind the opt-in feature `i18n-icu`, since `Intl` is not available on native targets (22 §4, OQ-I18N-01).

Exit gate: `native-gtk-hello` runs on Linux CI; backend contract tests pass. Contract tests pass in the host and the GTK 4 feature is ready. A display and `libgtk-4-dev` are required for the real window run and could not be installed through sudo here.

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
8. Dependency spikes recorded as ADRs: WGSL to GLSL translation tool (D3, see [14](./14-model-3d-renderer.md) §2.3), signature crates (D3, see [13](./13-pdf-subsystem.md) §3.3), and local AI runtime comparison, ONNX Runtime versus candle (R13, see [12](./12-web-apis-extended.md) §9).

Exit gate: both hello apps run on emulator or simulator; lifecycle test passes; dependency spikes recorded.

### Phase 10: Hardening and 1.0 release candidate (5 weeks)

**Goal**: stable, documented, and secure release.

Steps:
1. Public API review and semver freeze for 1.0 crates. Started: all shipped crates keep 0.1.0 and patch SemVer until release, as recorded in the root README and the drafts.
2. Documentation completion: guides per rendering mode, cookbook, migration notes.
3. Security review of SSR escaping, server functions, storage, and plugin permissions. Partly done: OWASP-mapped test helpers and a permissioned plugin registry are implemented; the final security review remains.
4. Performance pass on bundle size and update cost.
5. Plugin API documentation and one sample plugin. Partly done: `penoos-plugin-api` and tests are implemented; the sample plugin and host protocol are open.
6. Release candidate, feedback period, final fixes.

Exit gate: all P0 and P1 requirements in [01](./01-vision-and-scope.md) are met or formally deferred; security review has no open high-severity findings.

### Phase 11: PDF core and extended web APIs (6 weeks, 1.x)

**Goal**: open, render, and read PDF documents, and ship the first extended web APIs.

Steps:
1. `penoos-pdf-core` parser. Partly done: with resource limits and fuzz targets (see [13](./13-pdf-subsystem.md) §2.2 and §8). Fonts for the standard 14 and embedded TrueType and CFF. The dependency-free core parses headers, bounded indirect objects, pages, text, search, links, annotations, attachments and signatures; stream filters, full font parsing and fuzzing remain open.
2. Canvas 2D render, vertical continuous mode, text layer, and search. Done: renderer-neutral `penoos-pdf-viewer` owns search, continuous and canvas-page text state. Canvas2D/GPU painting remains in the backend layer.
3. Horizontal, single, dual, book, and presentation modes. Done in viewer state: vertical/horizontal, dual, book, presentation, notebook, slide, card and continuous layouts, plus page flip effects. Table of contents, links, thumbnails, and read-only forms.
4. Extended web APIs in priority order: cookie, navigation, location, canvas, and svg modules (see [12](./12-web-apis-extended.md) §2).
5. Parser fuzzing in CI with a corpus of valid and malicious files.

Exit gate: a public PDF test corpus renders with no crashes; fuzzing runs clean for the agreed time budget; the viewer passes keyboard and screen-reader checks in [17](./17-component-behavior.md) §1.

### Phase 12: PDF interactive and 3D core (6 weeks, 1.x)

First implementation pass: `penoos-3d-core` has the scene graph, transforms, cube geometry, cameras, CPU/GPU mode and frame budgets. `penoos-webgl-api` validates shaders and chooses GPU or CPU frame loops. PDF interactive layers and digital signing are not yet implemented.

**Goal**: flip book, annotations, and first 3D models.

Steps:
1. Flip engine for single and dual pages, with shadow, pointer, touch, and keyboard events (see [13](./13-pdf-subsystem.md) §4).
2. Slide and card modes, transitions, and reduced-motion handling.
3. Annotations (highlight, shapes, pop-ups), watermark, layers, and attachments.
4. Signature verification (read only), form writing, notebook mode, GIF and media.
5. 3D math, scene graph, primitives, PBR material, perspective camera, orbit controls, and WebGL2 backend.
6. glTF (`.glb`) loader, picking, asset registry, WebGPU backend, and shadows (see [14](./14-model-3d-renderer.md) §14).

Exit gate: flip interaction tests pass in headless browsers; a reference glTF set loads and renders on WebGL2 and WebGPU; keyboard and reduced-motion checks pass for the flip book and 3D viewer.

### Phase 13: PDF signing and 3D animation (6 weeks, 1.x)

**Goal**: signed and exported documents, animated and streamed 3D content.

Steps:
1. Digital signing. Partial foundation: PDF signatures are recorded and the security review helpers exist; cryptographic signing needs an audited PKCS#7/CMSS library. with audited crates only, and encryption on write (see [13](./13-pdf-subsystem.md) §3.3).
2. Print and export. Partial foundation: the viewer exposes canvas pages and read-only form fields; print/export requires a print backend., CMYK and ICC refinement, and PDF/UA reflow.
3. 3D animation clips. Partial foundation: 3D scene graph and frame budgets exist; timeline, skinning and animation are open., skinning, timeline, OBJ and STL, and progressive loading.
4. Streaming updates. Partial foundation: frame-loop metrics exist; streaming textures and post-processing are open., KTX2 textures, and post-processing (see [14](./14-model-3d-renderer.md) §8.1).
5. Security review. OWASP and parser helpers exist; a final external audit remains. of signing, the parser, and model loaders before exit.

Exit gate: signed output validates in a reference validator; signing test vectors pass; the security review has no open high-severity findings.

### Phase 14: Local AI, speech, and native 3D (6 weeks, 1.x)

**Goal**: speech input and output, embedded model inference, and desktop GPU rendering.

Steps:
1. Speech module: TTS and ASR per platform. First pass: `penoos-speech-api` has voice, TTS and bounded ASR contracts. (see [12](./12-web-apis-extended.md) §8).
2. Local AI module. First pass: `penoos-local-ai` has model hashes, licences, consent, budgets and measured inference results. on the runtime chosen in R13 (see [12](./12-web-apis-extended.md) §9), with model budgets, consent flow, and a model licence check in the registry (see [15](./15-quality-security-accessibility.md) §6.1).
3. Native GPU backend for 3D on desktop (see [14](./14-model-3d-renderer.md) §14, stage D).
4. Energy and safety measurement. First pass: `penoos-bench` frame/energy budgets and `penoos-a11y-check` WCAG checks are implemented. for AI and 3D features (see [15](./15-quality-security-accessibility.md) §4.1 and §5).

Exit gate: speech tests pass on web and one native target; a reference local model runs within the energy budget; the consent flow is tested; the native 3D backend passes the backend conformance tests.

### Phase 15: Rendering and theming test suite (4 weeks, 1.x)

**Goal**: prove that frame pacing, displays, themes, and the component catalog hold up across backends.

Steps:
1. Frame pacing tests. Done: `penoos-bench` frame, drop and energy budgets are implemented.: key-frame budget and dropped-frame counts on each backend (see [18](./18-rendering-and-displays.md) §5 and §10).
2. Reference-image tests across Canvas 2D, WebGL2, WebGPU, and the native GPU backend, with the CPU rasterizer as the oracle where it ships (OQ-RND-02).
3. Multi-monitor, HiDPI, and screen-share tests on the platforms in [18](./18-rendering-and-displays.md) §7 and §8.
4. Theme tests. Partly done: token contrast and preference output exist; cross-backend reference matrices remain.: contrast build check, high-contrast and reduced-motion variants, and system mode switching (see [19](./19-theming-and-configuration.md) §9).
5. Catalog checks. Done: the registry verifies manifest titles by version and source checksums; preview/title/description coverage remains the catalog quality gate.: every component in [21](./21-component-catalog.md) has a title, description, preview, hook list, and event list, verified in CI.

Exit gate: every catalog component passes the accessibility checks in [15](./15-quality-security-accessibility.md); frame budgets and contrast checks have no open failures on the reference devices.

### Phase 16a: Rich editor and onscreen keyboard (3 weeks, 1.x)

**Goal**: ship the Rich Editor and the onscreen keyboard from [28](./28-rich-editor-and-onscreen-keyboard.md). Their open questions are accepted (OQ-EDT-01 to OQ-EDT-05 and OQ-KBD-01 to OQ-KBD-03 in [20](./20-decisions-and-open-questions.md) §3). In other drafts, "Phase 16" means 16a and 16b together.

Steps:
1. Rich Editor core. Open: document model, sanitizer and export implementation require the rich-editor follow-up crate. from 28 §2: document model, toolbar, paste sanitization, and the sanitizer corpus. The 1.0 feature scope and export formats follow OQ-EDT-01 and OQ-EDT-04. The sanitizer crate is evaluated under OQ-EDT-03.
2. Onscreen keyboard. Open: system keyboard/platform integration requires native SDK adapters. from 28 §3: system keyboard by default, the language packs from OQ-KBD-02, and no IME plugin contract in 1.0 (OQ-KBD-03).

Exit gate: the sanitizer corpus has no open cases, and the editor and keyboard pass the accessibility checks in [15](./15-quality-security-accessibility.md).

### Phase 16b: Components, gestures, and API breadth (3 weeks, 1.x)

**Goal**: ship the gesture and composable set, the proposed catalog components, and the P1 and P2 browser APIs from [26](./26-web-platform-api-catalog.md). The catalog priorities are accepted under OQ-CAT-04.

Steps:
1. Gesture directives. Open: gestures exist in the architecture, but keyboard and pointer alternative implementations remain. from [27](./27-ui-directives-and-composables.md) §2 (ripple, touch pan and swipe, touch hold and repeat, scroll fire), with the tests in 27 §6. Scroll fire is for thresholds only (OQ-UIX-05), and defaults come from design tokens (OQ-UIX-02).
2. Composables. First pass: signals, media queries and router composables exist; extended WebSocket and utility composables remain. from 27 §4 and the Penoos additions in 27 §5, with timing and event tests. `useWebSocket` reconnects only when the app opts in (OQ-UIX-04).
3. P1 and P2 proposed components. Partly done: P0 components and the registry exist; P1/P2 component implementations remain. from [25](./25-ui-components-catalog.md): Rating, Floating Action Button, Time Picker, List, Virtual Scroll, Infinite Scroll (Intersection Observer, OQ-UIX-05), Knob, Parallax, Popup Edit, Popup Proxy, Pull to Refresh, Slide Item, and Timeline.
4. P1 and P2 browser and Penoos utility rows. Platform APIs and security foundations exist; long-tail APIs remain. and Penoos utility rows from [26](./26-web-platform-api-catalog.md) §2 and §3, using the phasing in 26 §5 and the Baseline check in OQ-API-01.

Exit gate: every component in this phase passes the accessibility checks in [15](./15-quality-security-accessibility.md), and gestures have a keyboard or single-pointer alternative and respect reduced motion.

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
| M8        | 11     | Open and read PDFs in page modes with search; cookie, navigation, location, canvas, and svg APIs |
| M9        | 12     | Read a PDF as a flip book with annotations; view glTF models in 3D |
| M10       | 13     | Sign and export PDFs; play animated and streamed 3D content        |
| M11       | 14     | Use speech input and output, run a local model, and render 3D natively on desktop |
| M12       | 15     | Ship rendering, display, and theme features with frame and contrast tests in CI   |
| M13       | 16a, 16b | Use a rich editor, onscreen keyboard, gesture directives, and the extended component and API set |

## 4. Risks and mitigations

| Risk                                              | Likelihood | Impact | Mitigation                                                              |
|---------------------------------------------------|------------|--------|-------------------------------------------------------------------------|
| Logic hot reload via module swap is not feasible  | High       | Medium | Spike done in phase 2 (`examples/module-swap-spike`): feasible for logic modules with host-owned state; full reload fallback; view hot patch first |
| Native scope creep (four targets at once)        | High       | High   | Phases 8 and 9 sequential; webview first; capability layer shared       |
| Tailwind dependency on Node slows adoption        | Medium     | Medium | Pure CSS path is first-class; Tailwind CLI standalone binary option      |
| Team lacks mobile expertise                      | Medium     | High   | Hire or contract for Android and iOS; start with webview targets        |
| Performance regressions in core                  | Medium     | High   | Benchmarks in CI from phase 1; regression gate                          |
| Documentation falls behind code                  | High       | Medium | Doc tests and example builds in CI; docs are part of each phase's gate  |
| Scope of "lowest dependency" is misread          | Medium     | Medium | Define the dependency budget explicitly (see [01](./01-vision-and-scope.md)) |
| PDF parser exploited by malicious files          | High       | High   | Resource limits, fuzzing in CI, worker isolation (see [13](./13-pdf-subsystem.md) §8), security review in phase 13 |
| 3D backend differences (WebGL2, WebGPU, native)  | High       | Medium | WebGL2 first; shared conformance scenes per backend; reference images in CI |
| Local AI model size, licence, and energy cost    | High       | Medium | Model budgets and consent (see [15](./15-quality-security-accessibility.md) §4.1 and §6.1); runtime chosen by spike (R13) |
| Incorrect digital signature handling             | Medium     | High   | Audited crates only, signing test vectors, security review; no legal-validity claims |
| Accessibility effort for viewer and 3D content   | High       | High   | Per-component accessibility contract (see [17](./17-component-behavior.md)); a11y tests gate each phase |
| Feature train grows faster than the team         | High       | High   | Priorities P0 to P2 per feature; phase gates; WebXR and AR or VR stay post-1.0 |
| Frame drops and key-frame stalls on low-end hardware | High   | High   | Frame budgets per backend; tile and mesh work off the UI thread; CPU fallback (see [18](./18-rendering-and-displays.md) §5, §6) |
| Backend parity drift (Canvas 2D, WebGL2, WebGPU, native) | High | Medium | Reference-image tests in phase 15; a documented fallback order with feature gaps listed (see [18](./18-rendering-and-displays.md) §3) |
| Screen capture and sharing privacy misuse         | Medium     | High   | User gesture and consent on every capture; visible capture indicator; no silent capture (see [18](./18-rendering-and-displays.md) §8) |
| Theme contrast failures for custom themes         | Medium     | High   | Build-time contrast check with a hard failure by default (OQ-THM-02); high-contrast variant (see [19](./19-theming-and-configuration.md) §4) |
| Component catalog drifts from the code            | High       | Medium | Catalog checks in CI (phase 15); previews generated from examples (OQ-CAT-02) |
| Rich editor paste or import allows script injection | Medium   | High   | Sanitizer corpus gates merge; one maintained crate evaluated (OQ-EDT-03); security tests in phase 16a |
| Browser API support data goes stale              | High       | Medium | Generated support table from Baseline data checked in CI (OQ-API-01, see [26](./26-web-platform-api-catalog.md)) |

## 5. Steps for the next 30 days (proposal)

1. Review this draft set with the team; collect comments per document.
2. Record D1 to D4 as ADRs, as the accepted decisions require (see [11](./11-recommendations-and-decisions.md)).
3. Create the workspace skeleton and CI (phase 0).
4. Start the core reactivity prototype (phase 1) in a branch, with property tests.
5. Write the counter example as the first acceptance test for the view design.
6. Assign owners for the follow-up work of the 22 accepted open-question decisions in [20](./20-decisions-and-open-questions.md) §3 (OQ-API, OQ-UIX, OQ-EDT, OQ-KBD, and OQ-CAT-04). Pin the Quasar version at the start of phase 5 (OQ-UIX-01).
