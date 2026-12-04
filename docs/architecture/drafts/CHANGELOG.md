# Architecture Drafts — Changelog

All notable changes to the architecture drafts in this directory are recorded here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.88.0] - 2026-12-04

### Changed

- Doc 10 (0.72.0): Phase 6 step 3 is done for `penoos dev` (first pass): a polling watcher, a build command, and server-sent reload events. The WebSocket patch channel and the native watcher are follow-ups (KL-DEV-02 to KL-DEV-04).

## [0.87.0] - 2026-12-04

### Changed

- Doc 31 (0.2.0): `Cargo.lock` is not committed (`*.lock` is ignored). CI and publish commands drop `--locked`. `wasm-bindgen` is pinned exactly (`=0.2.130`) in every manifest, and `WASM_BINDGEN_VERSION` in `gate.yml` replaces the value read from the lockfile. KL-CI-12 reworded.

## [0.86.4] - 2026-12-04

### Changed

- Doc 29 (0.2.2): crate naming rule. Every crate and example is named `penoos-ui-<area>`, and its folder under `crates/` matches. §1 and §6 say so.
- Doc 03 (0.3.6): the crate naming rule (`penoos-ui-<area>`) replaces `penoos-<area>`.
- AGENTS §3.2: the rule for agents.
- Every architecture draft that names a crate now uses the new name. Change-log sections keep the names they were released with.

## [0.86.3] - 2026-12-04

### Changed

- Doc 31 (0.1.3): the release branch is `main`. KL-CI-01 (missing `master`) is closed and removed from the register.
- Doc 31 (0.1.3): the workflows, the tag script, and the ruleset examples use `main`.

## [0.86.2] - 2026-12-04

### Changed

- Doc 31 (0.1.2): KL-CI-12 added for the yanked `pin-project-lite` in `Cargo.lock`, found while packaging the 43 crates.

## [0.86.1] - 2026-12-04

### Changed

- Doc 31 (0.1.1): first `develop` run on GitHub recorded (KL-CI-02, KL-CI-03). Action pins moved to Node 24 versions.

## [0.86.0] - 2026-12-04

### Added

- Doc 31 (0.1.0): CI/CD and release. Branch routing (develop: lint and test; master: prepare, lint, test, browser tests, build, package), tag releases for `v*.*.*`, crates.io publishing in dependency order, GitHub and crates.io setup steps, developer and release procedures, flowcharts and sequence diagrams, SRE runbook, and known limits KL-CI-01 to KL-CI-11.

## [0.85.0] - 2026-12-02

### Added

- Doc 30 (0.1.0): 3D feature plan. Feature catalog with stable IDs (F3D-*), crate plan for 17 domain crates, stages A to E with exit gates, three example crates, effort estimate (about 63,500 LOC and 78 person-weeks), and the 3D risk and test plan.
- ADR-005 (Proposed): 3D GPU device layer, with `wgpu` as the recommended option and the conditions for acceptance.
- Doc 20 (0.17.0): OQ-3D-02 to OQ-3D-10 added to Epic 9. Nothing is accepted yet.

### Changed

- Doc 14 (0.2.0): physics, XR, audio, input, and debugging are in scope. The crate split and stages are aligned with doc 30. Physics is a first-party adapter, not out of scope.
- Doc 16 (0.10.0): section 5 follows doc 30. WebXR is P1 on web. Physics, spatial audio, input, logging, and trace export are rows.
- Doc 10 (0.71.0): the out-of-scope list and the feature train notes refer to doc 30. Native AR or VR stays post-1.0.

## [0.84.0] - 2026-12-02

### Added

- Doc 13 (0.12.0): KL-PDF-46 closed (Web Worker binding). KL-PDF-58 (cancel in the worker) and KL-PDF-59 (worker pool) recorded.

## [0.83.0] - 2026-12-02

### Changed

- Doc 13 (0.11.0): KL-PDF-35 closed; KL-PDF-51 to 53 closed; KL-PDF-50 narrowed to the viewer caches.

## [0.82.0] - 2026-12-02

### Changed

- Doc 13 (0.10.0): KL-PDF-33 closed. Streamed renders load only the ranges they need and fail on missing ranges. KL-PDF-56 recorded.

## [0.81.0] - 2026-12-02

### Changed

- Doc 13 (0.9.0): KL-PDF-45 closed; divider pages are blank in the view and in their render.

## [0.80.0] - 2026-12-02

### Added

- Doc 13 (0.8.0): KL-PDF-46 to 55 from the services crate recorded in §14.

## [0.79.0] - 2026-12-02

### Added

- Doc 13 (0.7.0): `penoos-pdf-services` in the crate split (§2.1).

## [0.78.0] - 2026-12-02

### Added

- Doc 13 (0.6.0): page-turn limits KL-PDF-43 to 45 recorded in §14. Divider pages showing content is P1.

## [0.77.0] - 2026-12-02

### Changed

- Doc 13 (0.5.0): KL-PDF-33 narrowed. The first render of a streamed file reads the whole file, because the core parser has no read tracking. The viewer adds a page cache, a prefetch window, and range stats.

## [0.76.0] - 2026-12-02

### Changed

- Doc 13 (0.4.0): KL-PDF-31 closed. Zoom, fit, pinch, pan, and double-tap work in every page mode. Zoom range is 10% to 800%.

## [0.75.0] - 2026-12-02

### Added

- Doc 13 (0.3.0), section 14: known limits register with priorities and stable IDs (KL-PDF-01 to KL-PDF-42), and a rule for working from the highest-priority item. Per-crate lists live in `crates/domain/penoos-pdf-*/docs/known-limits.md`.
- Doc 20 (0.16.0): OQ-PDF-03 (standard-14 font data) and OQ-PDF-04 (CMS verifier) recorded.

## [0.74.0] - 2026-12-01

### Added

- Doc 04 (0.7.0), section 3.9: `listen_focus` on the Pointer port (document focus-in), and `KeyPress::composing` for IME composition.

## [0.73.0] - 2026-12-01

### Added

- Doc 04 (0.6.0), section 3.9: `listen_drag` on the Pointer port, reporting moves and the release, for drag interactions such as column resizing.

## [0.72.0] - 2026-12-01

### Added

- Doc 04 (0.5.0), section 3.9: `Pointer` port with document presses and containment. Dialogs and command palettes close on a press outside them through the port.

## [0.71.0] - 2026-12-01

### Added

- Doc 04 (0.4.0), section 3.9: `Timers` and `Keyboard` ports in `penoos-platform`, injected into components as props. The web adapters live in `penoos-web-api`.

## [0.70.0] - 2026-11-30

### Added

- Component behavior pass: keyboard and focus behavior on roving widgets, `prevent_default` on widget-owned keys, and a `KeyEvent` and focus contract in `penoos-view`. Each public component has a documentation page under `crates/ui/penoos-ui-components/docs/components/` and a test that proves its behavior. A real-DOM test covers Backspace removal of a chip.
- Engineering principles (one responsibility per file, KISS, DRY, SOLID, YAGNI, comments only where clarification is needed) in AGENTS.md §3.0.

### Changed

- `display.rs` is split into one file per component. Several component APIs moved to props structs; see each component page for the current signature.
- Roadmap (v0.70.0) and component design (doc 07, v0.3.9) updated. Index version follows the registry.

## [0.69.0] - 2026-11-30

### Changed

- Completed the P0/P1/P2 component implementation split: all 54 registry components now resolve to individual source files, and the private `p0_impl.rs` and `catalog_impl.rs` aggregate implementations were removed.
- Rebuilt `registry/index.json` with source paths and checksums for the individual component modules.

## [0.68.0] - 2026-11-30

### Added

- CLI completion pass: `penoos build`, `penoos serve`, and `penoos test` are first-class commands over the workspace and dist folder.

### Changed

- Roadmap (v0.68.0): Phase 6 build/serve/test status. Index version 0.68.0.

## [0.67.0] - 2026-11-30

### Added

- Phase 6 tooling foundations: `penoos-hot-reload` (versioned snapshots and value/remount/reload patches) and `penoos-devserver` (change classification and debounced patch state), with tests.

### Changed

- Roadmap (v0.67.0): Phase 6 hot reload status. Index version 0.67.0.

## [0.66.0] - 2026-11-30

### Added

- Component source split verified: public P0/P1/P2 components now have individual modules and files. Legacy aggregate names `extended.rs` and `catalog2.rs` are removed. The 54 registry entries remain consistent.

### Changed

- Roadmap (v0.66.0): component source layout updated. Doc 07 (v0.3.8): one component module per file. Index version 0.66.0.

## [0.65.0] - 2026-11-30

### Added

- Component source split: public P0/P1/P2 components now have individual modules and files (for example `textarea.rs`, `radio-group.rs`, `data-table.rs`, `accordion.rs`, `chat-bubble.rs`). Aggregate `extended.rs` and `catalog2.rs` names are removed. Agent rules require one component per file and `button.rs` as the implementation sample. A 54-component registry remains consistent after the split.

### Changed

- Roadmap (v0.65.0): component implementation structure updated. Doc 07 (v0.3.8): one-file-per-component rule. Index version 0.65.0.

## [0.64.0] - 2026-11-30

### Added

- Extra follow-up pass: platform-neutral gestures (`tap`, `hold`, `swipe`, `repeat`), a PDF signing-plan and byte-range foundation, 3D keyframe clips and sampling, progressive stream chunks, a sanitizer/document model for rich editing, and English/Persian onscreen keyboard layouts.

### Changed

- Roadmap (v0.64.0): first implementation status for gestures, signing plans, timelines and rich-editor/keyboard foundations. Index version 0.64.0.

## [0.63.0] - 2026-11-30

### Added

- P1/P2 component breadth pass: 31 catalogue entries join the registry, bringing the registry to 54 components. The implementation module adds accordion, menus, breadcrumb, pagination, command palette, combobox, multi-select, date picker, slider, stepper, carousel, scroll area, bottom navigation, toolbar, toggle group, kbd, chips, empty state, data table, dropzone, chat bubble, rich prompt, marquee, shimmer, image, phone input and OTP input. P1/P2 smoke tests run in the recording renderer.

### Changed

- Roadmap (v0.63.0): component and registry breadth updated. Doc 07 (v0.3.7): P1/P2 pass. Index version 0.63.0.

## [0.62.0] - 2026-11-29

### Added

- P0 component completion pass: Textarea, Radio, Select, Avatar, Dialog, Sheet, Tabs, Tooltip, Popover, Toast and Table join the UI component crate and registry. The P1/P2 pass adds 31 catalogue entries. The registry now contains 54 entries including base. Label, Form and Field behavior are covered through TextField and the field tests.

### Changed

- Roadmap (v0.62.0): P0 component code is complete; the Tailwind utility layer and visual-parity reference suite remain open. Index version 0.62.0.

## [0.61.0] - 2026-11-29

### Added

- Final implementation-status pass: the roadmap now distinguishes completed foundations from external SDK, device, cryptographic-signing, sanitizer and reference-device work. Shipped implementation includes the framework core, router/SSR/PWA/SSG, native contracts, plugin/security foundations, PDF/3D/WebGL foundations, local AI/speech contracts, P0 components, benchmarks and the component registry.

### Changed

- Roadmap (v0.48.0): final Phase 13–16 status. Index version 0.61.0.

## [0.60.0] - 2026-11-29

### Added

- Implementation, Phase 14 quality foundations: `penoos-local-ai` (model registry, hashes, licences, consent and inference budgets), `penoos-speech-api` (TTS/ASR contracts), `penoos-a11y-check` (WCAG 2.2 names, focus, target size and contrast), and `penoos-bench` (frame, dropped-frame and energy budgets).

### Changed

- Roadmap (v0.47.0): Phase 14 status. Index version 0.60.0.

## [0.59.0] - 2026-11-29

### Added

- Implementation, Phase 11 PDF core and first Phase 12 3D/WebGL pass: `penoos-pdf-core` with bounded parsing, page/text/search, links, annotations, attachments, signatures and resource-limit tests; `penoos-pdf-viewer` with page modes, zoom, search, bookmarks, forms and flip effects; `penoos-3d-core` scene graph/camera/cube/frame budgets; `penoos-webgl-api` shader validation, CPU fallback and frame-loop metrics.

### Changed

- Roadmap (v0.46.0): PDF and 3D implementation status. Index version 0.59.0.

## [0.58.0] - 2026-11-29

### Added

- Implementation, Phase 10 hardening first part: `penoos-plugin-api` with permissions, lifecycle, mount failure and unregister cleanup, and `penoos-security-tests` with OWASP Top 10 helpers for HTML injection, paths, response headers, same-origin server calls, secrets and script JSON safety.

### Changed

- Roadmap (v0.45.0): Phase 10 status. Public API freeze, final security review and the sample plugin remain. Index version 0.58.0.

## [0.57.0] - 2026-11-29

### Added

- Implementation, Phase 9 first part: `penoos-backend-android` and `penoos-backend-ios` native renderer contracts, Android back-navigation callback, iOS safe-area type, and `penoos-native-mobile-hello` host tests. Real SDK launch features are behind `android` and `ios`.

### Changed

- Roadmap (v0.44.0): Phase 9 status. Index version 0.57.0.

## [0.56.0] - 2026-11-29

### Added

- Implementation, Phase 8 native GTK and desktop first part: new `penoos-backend-gtk` (native widget tree, real GTK 4 feature entry point, listeners and capability checks), `penoos-backend-desktop` (explicit native/webview mode), `penoos-native-gtk-hello`, and `penoos-desktop-hello`. Native contract tests pass.

### Changed

- Roadmap (v0.43.0): Phase 8 status; real window gates need GTK 4 development libraries and a display. Index version 0.56.0.

## [0.55.0] - 2026-11-29

### Added

- Implementation, Phase 7 step 6: `penoos-state` gained `Persisted<T>` and `Recoverable<T>` with versioned JSON snapshots, ordered migrations, raw backups, status/recovery reports, quota degradation, journal-before-action writes, snapshots with journal trimming, checksum replay, and namespaced clear/reset APIs.

### Changed

- Roadmap (v0.42.0): Phase 7 complete. Doc 05 (v0.6.16): new §11.8. Index version 0.55.0.

## [0.54.0] - 2026-11-29

### Added

- Implementation, Phase 7 steps 3 to 5: new crate `penoos-pwa` (validated manifest, generated service worker with precache, strategies, offline fallback and update flow, and the registration script with update and install hooks) and `examples/pwa-offline`. 12 service worker scenarios run in Node, and a 7-step Chrome test covers offline navigation and the update flow.

### Changed

- Roadmap (v0.41.0): Phase 7 steps 3 to 5 done. Doc 06 (v0.1.5): new §5.1. Index version 0.54.0.

## [0.53.0] - 2026-11-29

### Added

- Implementation, Phase 7 steps 1 and 2: new crate `penoos-ssg` (pre-render to files, sitemap, 404, per-page hydration choice, safe output paths, hashed names) and `examples/blog-ssg`, whose test checks that the site has no script and no wasm. `RouteTable::routes` and `Pattern::is_static` in `penoos-router`.

### Changed

- Roadmap (v0.40.0): Phase 7 steps 1 and 2. Doc 06 (v0.1.4): new §4.1. Index version 0.53.0.

## [0.52.0] - 2026-11-29

### Added

- Implementation, Phase 6 steps 1, 2, and 7 (first part): new crate `penoos-cli` with the `penoos` binary and the commands `new`, `doctor`, `tokens`, `i18n check`, `add`, and `list`. 20 in-process tests, including checksum verification, edit detection, and exit codes. `Catalog::extend` in `penoos-i18n`.

### Changed

- Roadmap (v0.39.0): Phase 6 status. Doc 08 (v0.5.1): new §1.1. Index version 0.52.0.

## [0.51.0] - 2026-11-29

### Added

- Implementation, Phase 5 step 5: `examples/responsive-dashboard`, with 8 server-render tests for form factors, locales (English, Persian right-to-left), plurals, theme, landmarks, and token coverage.

### Changed

- Roadmap (v0.38.0): Phase 5 step 5 done, and the exit gate recorded as not met, with the reasons. Index version 0.51.0.

## [0.50.0] - 2026-11-29

### Added

- Implementation, Phase 5 steps 6 to 9: `penoos-i18n` (ICU-subset messages, CLDR plurals including Arabic, TOML catalogs, locale resolution and fallback, `LocaleProvider`, `t!`, typed key constants, and the `i18n check` engine), media queries as signals and the responsive primitive in `penoos-providers` (`use_media_query`, `Responsive`, `layout_switch`, `follow_system`, `follow_media`), `WebMedia` in `penoos-backend-web`, breakpoint tokens, and directive capability checks (`Capability`, `Directive::requires`, `Renderer::supports`).
- New crate `penoos-toml`, the TOML reader moved out of `penoos-ui-tokens` so the i18n and registry crates can use it without depending on the UI layer. It now reads one-line arrays.

### Changed

- Roadmap (v0.37.0): Phase 5 steps 6 to 9. Doc 22 (v0.2.3): §3.1 and §4.8. Doc 05 (v0.6.15): §9.3 notes. Index version 0.50.0.

## [0.49.0] - 2026-11-29

### Added

- Implementation, Phase 5 steps 1, 3, and 4 (first part): new crates `penoos-ui-tokens` (TOML theme reader, built-in theme, WCAG contrast check, CSS, Rust and Tailwind output), `penoos-ui-components` (Button, Text field, Checkbox, Switch, Card, Badge, Alert, Separator, Spinner, Progress, Skeleton, and a token-based stylesheet), and `penoos-registry` (component manifests, SHA-256 checksummed `registry/index.json`, dependency resolution, drift check). The `registry/` folder holds 12 manifests.
- Chrome tests that read computed styles for dark mode, contrast of every button variant, focus ring, target size, and right-to-left.

### Changed

- Roadmap (v0.36.0): Phase 5 status. Doc 07 (v0.3.5): new §8.1. Doc 19 (v0.2.2): new §4.1. Index version 0.49.0.

## [0.48.0] - 2026-11-29

### Added

- Implementation, Phase 4 steps 7 to 12: new crates `penoos-state` (store registry, route-scoped modules), `penoos-providers` (provider contract, `ThemeProvider`, `LayoutProvider`), and `penoos-acl` (thread-safe `Policy` with deny-by-default, reactive `Acl` with async rules, cache and stale-answer dropping, the `can:verb` directive with `.hide` and `.disable`, `access_guard`). `penoos-server-fn` turns a denied check into a 403 (`From<Denied>`), and refuses actions with no rule.
- `Renderer::remove_attribute`.

### Changed

- Roadmap (v0.35.0): Phase 4 steps 7 to 12. Doc 22 (v0.2.2): new §7.1, with one deviation from §6.3 (`can` hides or disables, it does not detach the element). Doc 05 (v0.6.14): §3.2 notes. Index version 0.48.0.

## [0.47.0] - 2026-11-29

### Added

- Implementation, Phase 4 steps 5 and 6: new crate `penoos-server-fn` (server functions, strict HTTP/1.1 parser and writer, std-only `Server`, client `call`), and `examples/todo-ssr-hydrate` with server tests and a Chrome test. Security checks covered by tests: content-type and same-origin checks against CSRF, smuggling and oversize requests, slow clients, connection limit, internal error masking, path traversal in static files, stored XSS through a todo title, and a strict CSP.

### Changed

- Roadmap (v0.34.0): Phase 4 steps 5 and 6 done. Index version 0.47.0.

## [0.46.0] - 2026-11-29

### Added

- Implementation, Phase 4 step 4: `penoos_backend_web::hydrate` with the `View` trait, `Mode::{Dev, Production}`, mismatch reports with a DOM path, and `read_data` for embedded loader data. Five Chrome tests.

### Changed

- Roadmap (v0.33.0): Phase 4 step 4 done. Doc 06 (v0.1.3): new §3.3.1. Index version 0.46.0.

## [0.45.0] - 2026-11-29

### Added

- Implementation, Phase 4 step 3 (rendering part): new crate `penoos-ssr` with `SsrRenderer`, `render_to_string`, `Document` (shell, loader data, scripts, CSP nonce), and the `escape` rules. `penoos-view` gained `Mounted::discard_mount_hooks`. 28 tests, including hostile input for OWASP A03.

### Changed

- Roadmap (v0.32.0): Phase 4 step 3 status. Doc 06 (v0.1.2): new §3.2.1. Index version 0.45.0.

## [0.44.0] - 2026-11-29

### Added

- Implementation, Phase 4 steps 1 and 2: new crate `penoos-router`. Typed patterns with globs and rest, route priority and conflict detection, nested and named routes, `url_for`, guards, `after_each`, `on_before_leave`, redirect loop limit, runtime route changes, `MemoryHistory`, `Outlet`, and `link`. `penoos-backend-web` gained `BrowserHistory` and `follow_popstate`. Tests: 44 host tests for the router, and a Chrome test for the browser history.
- Event modifiers for `view!`: `on:click.prevent.stop.once.passive`. `Renderer::add_listener_with` and `ListenerOptions` carry them, and the web backend applies them. `.passive` with `.prevent` is a compile error.

### Changed

- Roadmap (v0.31.0): Phase 4 steps 1 and 2 status. Doc 05 (v0.6.13): new §4.9 implementation status and a change log entry. Index version 0.44.0.
- The deferred event modifiers of Phase 3 step 7 are now done.

## [0.43.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 7 (finish): listener cleanup on scope disposal (`ListenerId`, `Renderer::add_listener` and `remove_listener`), `Slot` and `ScopedSlot` with `penoos_reactive::Owner`, the built-in directives `style:`, `show`, `ref` and `use:` (with the `Directive` trait and `NodeRef`), `Renderer::set_style`, the 1000-row list benchmark (`cargo bench -p penoos-view`), and browser tests for listener cleanup, `model:` on a real input, style, and the 1000-row build and clear on the real DOM.

### Changed

- Roadmap (v0.30.0): Phase 3 exit gate met. Deferred items are listed in step 7.
- Doc 05 (v0.6.12): §2.5 and §9.2 note what is implemented.
- Index version 0.43.0.

## [0.42.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 7 (`model` binding): `model:value={model}` on a `view!` element binds a form control's value to a `Model<String>`. The model is written to the control when it changes, and each `input` event writes the control's value back. A write that matches the current value is skipped, so typing does not move the caret. `penoos-view` gained `bind_model`. `Renderer` gained `read_value` and `write_value`, which `penoos-backend-web` implements for `input`, `textarea` and `select`, and `RecordingRenderer` stores in the `value` attribute. `penoos-web-api` is unchanged. Tests cover the initial value, a model write reaching the control, and an `input` event writing back. Other `model:` names are a compile error.

### Changed

- Roadmap (v0.29.0): the `model:` binding is done in step 7. Slots, directives, listener cleanup on scope disposal, and the benchmark are still open.
- Index version 0.42.0.

## [0.41.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 7 (lifecycle hooks): `on_cleanup` in `penoos-reactive` registers a callback that runs when the owning scope is disposed. Callbacks run last registered first, after child scopes and before the scope's nodes are released, and they may write signals. `on_mount` in `penoos-view` (`mount.rs`) queues a callback until the outermost build has inserted its nodes. A `show`, `switch`, `for_each`, or `boundary` build drains the queue when it finishes. `mount` does not drain, so the caller calls `Mounted::run_mount_hooks` after attaching the root. Tests cover cleanup order, child before parent, a cleanup that writes a signal, a root hook that waits for attach, and a branch hook that sees its node.

### Changed

- Roadmap (v0.28.0): lifecycle hooks are done in step 7. The `model:` macro syntax, slots, directives, and the benchmark are still open.
- Doc 05 (v0.6.11): §10.2 lifecycle table lists the implemented `on_mount` and `on_cleanup`.
- Drafts index version 0.41.0.

## [0.40.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 7 (reactive props): `Prop<T>` is a read-only handle to a parent's signal (`get`, `with`). `Model<T>` is the two-way handle that adds `set`, and it writes the parent's value. Both are `Copy` and live in `penoos-view` (`prop.rs`). They work as `#[derive(Props)]` fields. Tests cover a child effect that follows parent updates, a model write that reaches the parent once, and a props struct with both fields.

### Changed

- Roadmap (v0.27.0): `Prop<T>` and `Model<T>` are done in step 7. The `model:` macro syntax, slots, directives, lifecycle hooks, and the benchmark are still open.
- Doc 05 (v0.6.10): step 2 status lists the new handles.
- Drafts index version 0.40.0.

## [0.39.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 7 (validated props): `#[prop(validate = fn)]` on a `#[derive(Props)]` field calls `fn(&T) -> Result<(), String>` after the values are set. A rejected value makes `build()` return `PropsError::invalid`, which has `reason()` and a message that names the prop. Tests cover a rejected value, a default that is validated, and an accepted value.

### Changed

- `PropsError` now has a reason. `missing` is unchanged, and `reason()` returns `None` for a missing prop.
- Roadmap (v0.26.0): validated props are done in step 7. Step 2 notes the change.
- Doc 05 (v0.6.9): step 2 status points to the validator.
- Drafts index version 0.39.0.

## [0.38.0] - 2026-11-29

### Fixed

- Implementation, Phase 3 step 7 (listener cleanup): `WebRenderer::remove_child` now calls `removeEventListener` for each listener in the removed subtree and drops its closure. Before, closures accumulated for the life of the renderer. A browser test checks the release.

### Changed

- Roadmap (v0.25.0): step 7 is partly done. Validated props, `Prop<T>`, `model`, slots, directives, lifecycle hooks, and the list benchmark remain open.
- Doc 05 (v0.6.8): implementation status for step 5 updated for the listener cleanup.
- Drafts index version 0.38.0.

## [0.37.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 6 (macro control flow): `view!` accepts `<Show when={expr}>` and `<For each={items} key={|item| key} item="name">`. Both expand to the `show` and `for_each` blocks in `penoos-view`. Behavior tests cover toggling and list updates. Compile-fail `trybuild` cases cover a missing `when` and a missing `item`.

### Changed

- Roadmap (v0.24.0): Phase 3 step 6 is done. Expansion snapshots are replaced by behavior and compile-fail tests, so no extra crate is needed.
- Doc 05 (v0.6.7): implementation status for step 6 added under §2.1.
- Drafts index version 0.37.0.

## [0.36.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 5 (DOM backend): `penoos-backend-web` implements `Renderer` over `web-sys`. Five browser tests cover elements, text, attributes, classes, listeners, node ordering, `show`, and keyed reordering. `examples/counter-csr` is the Phase 3 exit gate. A browser test checks that a click updates the text.

### Changed

- Roadmap (v0.23.0): Phase 3 step 5 is done.
- Doc 02 (v0.4.1): the `on:` handler decision is recorded. Handlers stay `FnMut()`, and payloads go through a web-only API.
- Doc 05 (v0.6.6): implementation status for step 5 added under §2.1.
- Doc 03 (v0.3.5) and doc 29 (v0.2.1): the `penoos-backend-web` location is recorded as `crates/platform-api/`.
- Drafts index version 0.36.0.

## [0.35.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 4 (error boundary): `boundary` in `penoos-view`. A panic in the synchronous build of a subtree disposes its scope and renders a fallback with the message. Behavior tests cover success, panic payloads, effect disposal, and placement.

### Changed

- Roadmap (v0.22.0): Phase 3 step 4 is done.
- Doc 05 (v0.6.5): implementation status for step 4 added under §2.1.
- Drafts index version 0.35.0.

## [0.34.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 3 (keyed and conditional blocks): `show`, `switch`, and `for_each` in `penoos-view`, with `insert_before` and `remove_child` added to the `Renderer` trait. Behavior tests cover toggling, arm switching, node identity after reorder, effect disposal on removal, re-rendering of changed values, and duplicate-key panics.

### Changed

- Roadmap (v0.21.0): Phase 3 step 3 is done.
- Doc 05 (v0.6.4): implementation status for step 3 added under §2.1.
- Drafts index version 0.34.0.

## [0.33.0] - 2026-11-29

### Changed

- Roadmap (v0.20.0): Phase 3 step 2 is done. `#[component]` and `#[derive(Props)]` are implemented with a builder, `PropsError`, and tests.
- Doc 05 (v0.6.3): implementation status added under §2.1.
- Drafts index version 0.33.0.

## [0.32.0] - 2026-11-29

### Changed

- Doc 03 (v0.3.4): the minimum Rust is `rust-version = "1.100"`, declared in `[workspace.package]` and inherited by every member. This is approved.
- Drafts index version 0.32.0.

## [0.31.0] - 2026-11-29

### Added

- Implementation, Phase 3 step 1 (`view!` macro): `penoos-macros` (proc macro, parser, expansion, and HTML element catalogue) and `penoos-view` (renderer trait, `mount`, and a recording renderer for host tests). Behavior tests cover text, attribute, class, listener, and custom element bindings. `trybuild` tests cover unknown elements, mismatched closing tags, multiple roots, and non-self-closed void elements.

### Changed

- Doc 10 (v0.19.0): Phase 3 step 1 is done.
- Doc 02 (v0.4.0): the view example matches the implemented grammar. Braced values, `get()` reads, argument-less handlers, and self-closed void elements are recorded as implementation notes.
- Doc 08 (v0.5.0): expansion snapshot status is recorded. Snapshots are deferred to Phase 3 step 6.
- Drafts index version 0.31.0.

## [0.30.0] - 2026-11-29

### Added

- Implementation, Phase 2 step 6 (module-swap spike): `examples/module-swap-spike` (`penoos-module-swap-spike`). A wasm logic module is swapped for a new instance over one host-owned memory, and state survives in both directions. `swap-test.mjs` builds v1 and v2 and runs five checks. Its README lists the rules and limits for Phase 4.

### Changed

- Doc 10 (v0.18.0): Phase 2 is complete. Step 6 is done, and the module-swap risk row is updated.
- Doc 08 (v0.4.0): the feasibility statement cites the spike. Doc 20 (v0.15.0): OQ-TOOL-01 is closed.
- Drafts index version 0.30.0.

## [0.29.0] - 2026-11-29

### Added

- Implementation, Phase 2 complete except step 6: `penoos-web-api` gains `WebSocket` binary frames, `ReconnectingSocket` (socket plus policy, timer-driven retries), `IndexedDb`, DOM helpers, `Listener`, `Timeout`/`Interval`, `History`, and `MediaQuery`. Browser tests: 15, passing in Chrome and Firefox.
- Implementation, Phase 2 exit gate: `examples/platform-sample` (`penoos-platform-sample`). Its logic (fetch with cache fallback, socket event log) is generic over the ports. Host tests use fakes; browser tests use the real adapters.

### Changed

- Doc 10 Phase 2: steps 2, 3, and 5 marked done. Step 6 (module-swap spike) deferred to the start of Phase 4 with the reason stated. Roadmap version 0.17.0.
- Firefox: the browser tests now pass in Firefox. The runner still exits non-zero after teardown because the local geckodriver is a snap; this is documented as an environment gap.

## [0.28.0] - 2026-11-29

### Added

- Implementation, Phase 2 step 3 (partial): `WebSocket` client in `penoos-web-api` (`src/socket.rs`). It delivers open, text, error, and close events through a callback. Dropping the socket detaches its handlers and closes the connection. Browser tests cover an invalid URL, a refused connection (error then close), and handler detachment on drop.

### Changed

- Doc 10 Phase 2: step 3 updated to partial with the pending items listed (binary frames, reconnect driver). Roadmap version 0.16.0.
- Phase 1 exit gate reviewed: `penoos-reactive` and `penoos-runtime` have no dependencies, and the baseline benchmark is published in `crates/core/penoos-reactive/README.md`.

## [0.27.0] - 2026-11-29

### Added

- Implementation, Phase 2 steps 2, 3, and 5 (partial): `penoos-web-api` crate in `crates/platform-api/`. It has `WebClock`, `WebStorage` (local and session, with quota mapping), `FetchNetwork`, and the pure `ReconnectPolicy` backoff. Browser tests run in headless Chrome through `.cargo/config.toml`.

### Changed

- Doc 10 Phase 2: steps 2, 3, and 5 marked partial, with the pending items listed. Firefox is a documented gap (broken snap install). Roadmap version 0.15.0.
- Dependency note: the `lenoos` registry mirror provides `web-sys` 0.3.107 and `wasm-bindgen-test` 0.3.80. `web-sys` 0.3.130 is not available there, so the browser stack resolves to `wasm-bindgen` 0.2.130 with these versions.

### Added

- Implementation, Phase 2 step 1: `penoos-platform` crate in `crates/core/`. It has the `Clock`, `KeyValueStore`, and `Network` port traits, plus in-memory fakes (`FakeClock`, `MemoryStore`, `FakeNetwork`) for tests. It depends on `std` only.

### Changed

- Doc 10 Phase 2 step 1: `penoos-platform` marked done. Roadmap version 0.14.0.
- Index version 0.26.0.

## [0.25.0] - 2026-11-29

### Added

- Implementation, Phase 2 step 4 (complete): `penoos-validate` crate. It has rules (`string`, `integer`, `boolean`, `array`, `custom`), `Schema` with `required` and `optional`, and a nested `ValidationErrors` tree shaped like doc 07 §9.2. Every error is collected, not only the first.

### Changed

- Doc 10 Phase 2 step 4: `penoos-validate` marked done. Roadmap version 0.13.0.
- Index version 0.25.0.

## [0.24.0] - 2026-11-29

### Added

- Implementation, Phase 2 step 4 (part): `penoos-json` crate. It has a value model, a strict parser with depth and size limits, a writer, `Encode` and `Decode` traits, and path-aware `DecodeError`. No dependencies and no `unsafe`.

### Changed

- Doc 10 Phase 2 step 4: `penoos-json` marked done, `penoos-validate` pending. Roadmap version 0.12.0.
- Index version 0.24.0.

## [0.23.0] - 2026-11-29

### Added

- Implementation, Phase 1 (doc 10): `penoos-runtime` crate with a single-threaded `Executor` for `!Send` futures (`spawn`, `run_until_idle`, `pending_tasks`), `block_on`, and an error boundary `guard` that returns `BoundaryError::Failed` or `BoundaryError::Panicked`. No dependencies and no `unsafe`.

### Changed

- Doc 10 Phase 1: steps 3 to 5 marked done. Roadmap version 0.11.0.
- Index version 0.23.0.

## [0.22.0] - 2026-11-29

### Added

- Implementation, Phase 1 step 4 (part): `penoos-reactive` `watch` takes `WatchOptions::flush`. `Post` (default) runs once after the outermost batch ends. `Sync` runs on every write, including writes inside a batch.

### Changed

- Doc 05 §10: `flush` wording matches the implemented `Post` and `Sync` semantics. Version 0.6.2.
- Index version 0.22.0.

## [0.21.0] - 2026-11-29

### Added

- Tooling: `scripts/install-dev-tools.sh` checks and installs prerequisites (rustup components, `wasm32-unknown-unknown`, Android and iOS targets, `cargo-deny`, `wasm-bindgen-cli`), then installs the git hooks. `--check` reports without changing anything. Reference toolchain: rustc 1.100 (doc 03 §5).

### Changed

- Doc 03 §5: toolchain row lists the pinned components and the installer. Version 0.3.3.
- Git hooks and `AGENTS.md` §4 run `--lib --bins --tests --examples`, so benchmarks are excluded from hooks. Run them with `cargo bench -p <crate>`.
- Index version 0.21.0.

## [0.20.0] - 2026-11-29

### Added

- Implementation, Phase 1 step 2 (doc 10): `penoos-reactive` typed context on the owner tree (`provide`, `use_context`; nearest provider wins) and a `ReactiveError` value type for owner and context misuse.

### Changed

- Doc 10 Phase 1 step 2 marked as done. Roadmap version 0.10.0. Index version 0.20.0.

## [0.19.0] - 2026-11-29

### Added

- Implementation, Phase 1 gate (doc 10): `penoos-reactive` Pinia-style stores (`define_store`, getters, named actions, `patch`, `reset`, `subscribe`; doc 05 §3.1), `watch` with `WatchOptions { immediate }`, and a std-only baseline benchmark (`cargo bench -p penoos-reactive`).

### Changed

- `watch` callback receives `Option<&T>` for the old value (`None` only on the immediate call). The `flush` option of doc 05 §4 is not implemented yet.
- README index version 0.19.0.

## [0.18.0] - 2026-11-29

### Changed

- [29 — Project structure plan](./29-project-structure-plan.md) v0.2.0: records that crates are created per phase, not as stubs. PS-01 moved to the first example or template phase.
- README index version 0.18.0.

### Added

- Implementation: Cargo workspace (`Cargo.toml`, `rust-toolchain.toml`, `deny.toml`) and `penoos-reactive` (Phase 1 step 1, doc 05 §1). Lint, test, doc, and deny checks pass.

## [0.17.0] - 2026-11-29

### Added

- [29 — Project structure plan](./29-project-structure-plan.md) v0.1.0: agent-readable repository tree, layer rules, locations table, and migration from placeholder folders.

### Changed

- Roadmap 10 v0.9.0: Phase 0 links the structure plan and adds the git hook step.
- [03 — Workspace and scaffold](./03-workspace-and-scaffold.md) v0.3.2: points to doc 29.
- README index: added doc 29 and corrected the ADR path to `adr/`.

## [0.16.0] - 2026-11-29

### Added

- Architecture decision records ADR-001 (reactive model, D1), ADR-002 (native rendering strategy, D2), ADR-003 (mixed dependency policy, D3), and ADR-004 (styling and copy-in delivery, D4) under `adr/`. Each is Accepted and links its source section.

### Changed

- Doc 11 points to `drafts/adr/` for ADRs. The register (20 v0.14.0) links each D-row to its ADR.

## [0.15.0] - 2026-11-29

### Changed

- The owner accepted D1 (fine-grained signals), D3 (mixed dependency policy), and D4 (tokens with pure CSS and Tailwind paths, copy-in components). All four decisions are now Accepted, so no decision is open. Register 20 is v0.13.0 and doc 11 is v0.4.0.

## [0.14.0] - 2026-11-29

### Changed

- The owner accepted D2 (phased hybrid native strategy: webview first, GTK native widgets, own renderer evaluated after 1.0). Register 20 is v0.12.0 and doc 11 is v0.3.0. D1, D3, and D4 remain open for ratification.

## [0.13.0] - 2026-11-29

### Changed

- Tech lead decisions for the last two open questions. Register 20 is v0.11.0: all 77 questions are accepted, 0 open.
  - OQ-WEB-01: `penoos-web-api` uses concrete typed handles. One sealed marker trait, `Element`, is exported for generic bounds only. Not blocked by D2 or D4 (04 v0.3.1).
  - OQ-TIME-01: `jiff` behind the opt-in feature `time-jiff` of `penoos-i18n`, with Penoos-owned wrapper types. No bundled JS Temporal polyfill (07 v0.3.4, 26 v0.2.2).
- D1 to D4 remain "Open (recommended)". They need the owner's ratification.

## [0.12.0] - 2026-11-29

### Changed

- Owner asked to accept and close every open question that has a recommended default. Register 20 is v0.10.0: 75 of 77 questions are accepted. Two stay open because they lack a default: OQ-WEB-01 (waits for D2 and D4) and OQ-TIME-01 (Rust date library not selected; phase 5 spike).
- Decisions D1–D4 remain "Open (recommended)". They are decisions, not questions, and need a separate owner decision.
- Source docs updated from Leaning to Accepted or Decision wording: 05 (v0.6.1), 07 (v0.3.3), 12 (v0.2.1), 18 (v0.1.1), 19 (v0.2.1), 22 (v0.2.1), 23 (v0.2.1), 25 (v0.2.3).
- Change-log entries that say "Leaning, not Accepted" are historical and are kept as written.

## [0.11.0] - 2026-11-29

### Changed

- Architecture recommendations recorded for six open questions, marked Leaning and not Accepted, because the owner did not confirm them. Superseded by 0.12.0, which accepts them under the owner's instruction: OQ-CORE-04 (platform keystore), OQ-WEB-03 (server-set HttpOnly session cookies), OQ-THM-02 (hard contrast failure at 4.5:1 and 3:1), OQ-I18N-02 (bundled Jalali plug-in), OQ-DND-01 (fractional index), and OQ-MOD-02 (sign all modules in 1.0). Register 20 is v0.9.0.
- Harmonized source docs to these leanings: 05 (v0.6.0), 07 (v0.3.2, duplicate register line removed, change-log section added), 12 (v0.2.0), 15 (v0.2.1), 19 (v0.2.0), 22 (v0.2.0), 23 (v0.2.0), 25 (v0.2.2).
- Jalali calendar inconsistency resolved: 07 §12.3 and 22 said "app-supplied", while 16 and 25 implied built-in support. The leaning is a bundled plug-in in 1.0.

### Fixed

- OWASP Top 10:2025 names verified against the official list at owasp.org (15 §3, v0.2.1, OQ-QA-01).

## [0.10.1] - 2026-11-29

### Fixed

- Quasar names verified against the published `quasar` npm package, version 2.36.0. All 16 proposed components, the directives, and the composables were checked. `use:morph` is the Quasar `v-morph` directive (27, v0.2.1). `useMediaQuery` is a Penoos composable, because Quasar has no such composable (27 v0.2.1, 10 v0.8.1, 25 v0.2.1). `useMorph` is not a Quasar name. Removed all *(verify)* markers (27, v0.2.1).
- Browser support notes checked against the `web-features` npm package, version 3.48.0. Corrected 16 rows in the API catalog (26, v0.2.1). OQ-API-01 names the source (20, v0.8.1).
- `QEditor` props checked against Quasar 2.36.0 (28, v0.2.1).
- Register 20 is v0.8.1. Open question count is unchanged (55 open, 22 accepted).

## [0.10.0] - 2026-11-29

### Changed

- Open questions accepted (owner: "accept all"): OQ-API-01 to OQ-API-08 (26), OQ-CAT-04 (25), OQ-UIX-01 to OQ-UIX-05 (27), and OQ-EDT-01 to OQ-EDT-05 and OQ-KBD-01 to OQ-KBD-03 (28). Register (20, v0.8.0) shows status Accepted, and open questions drop from 77 to 55.
- Clarified wording: the "Background Task API" name is dropped in favor of a scheduler with a `setTimeout` fallback (26, v0.2.0, OQ-API-04). `use:morph` is a separate animation-only crate (27, v0.2.0, OQ-UIX-03).
- Recorded that the Quasar version pin happens when Phase 5 starts, because the Quasar pages could not be fetched (27, v0.2.0, OQ-UIX-01).
- Roadmap (10, v0.8.0): Phase 16 split into 16a (rich editor and onscreen keyboard, 3 weeks) and 16b (components, gestures, and APIs, 3 weeks). Milestone M13, the Gantt chart, the risk row, and the 30-day owner step are updated.
- Feature matrix (16, v0.9.0): editor and keyboard rows are 16a. Gesture, composable, and browser API rows are 16b.
- Rich editor and onscreen keyboard (28, v0.2.0) and web platform API catalog (26, v0.2.0): OQ sections show the accepted answers.

## [0.9.0] - 2026-11-29

### Added

- Web platform and Penoos API catalog (26, v0.1.0): about 60 browser APIs with support tiers, fallbacks, and phase mapping, plus Penoos utilities (clickaway detector, permission request, shortcuts, undo and redo and command history, render to canvas and thumbnail, clipboard, audio controller, storage). Open questions OQ-API-01 to OQ-API-08.
- UI directives and composables (27, v0.1.0): gesture directives (ripple, touch pan, swipe, hold, repeat, scroll fire) and composables (useDebounce, useMediaQuery, useInterval, useTick, useThrottle, useTimeout, useAnimationFrame, useIdle, useEventListener, useElementSize, useScroll, useKeyboardShortcut, useMutation, useDropZone, useMeta, useObjectUrl, useFilePicker, useBroadcastChannel, useEventSource, useWebSocket, useWebWorker, useMorph, useRenderCache). Open questions OQ-UIX-01 to OQ-UIX-05.
- Rich editor and onscreen keyboard (28, v0.1.0): pluggable WYSIWYG editor with a sanitized document model, and a multi-language onscreen keyboard with an IME plan. Open questions OQ-EDT-01 to OQ-EDT-05 and OQ-KBD-01 to OQ-KBD-03.
- Sixteen catalog entries in 25 with mockups in `mockups/catalog/`: infinite scroll, pull to refresh, responsive, virtual scroll, popup edit, popup proxy, FAB, knob, onscreen keyboard, rating, rich editor, time picker, list, slide item, timeline, and parallax.
- Register (20, v0.7.0): OQ-API-01 to OQ-API-08 (Epic 2), OQ-UIX-01 to OQ-UIX-05, OQ-EDT-01 to OQ-EDT-05, OQ-KBD-01 to OQ-KBD-03, and OQ-CAT-04 (Epic 5). Total 77 open questions.
- Roadmap (10, v0.7.0): Phase 16 (rich editor follow-ups, onscreen keyboard, and the P1 and P2 browser APIs), Phase 5 step for the responsive primitive and useMediaQuery, milestone M13, two risks (editor script injection, stale browser support data), and a next-30-days step to assign owners to the new questions.
- Feature matrix rows (16, v0.8.0) for the browser APIs, gesture directives, composables, rich editor, onscreen keyboard, and new components.
- Functional requirements FR-40 to FR-44 (01, v0.4.0) for the browser API layer, responsive primitive, gestures and composables, rich editor, and onscreen keyboard.

### Changed

- Component catalog renamed from `ui-components-catalog.md` to `25-ui-components-catalog.md` (git mv). References updated in 07, 21, and README. The name in the 0.x entries below is the old name.
- Component catalog (25): version 0.2.0. Date picker (Gregorian and Jalali), pagination, scroll area, and data grid (virtual rows, infinite load) updated.
- Vision and scope (01): version 0.4.0.
- UI components and styling (07): version 0.3.1. Link to 25 corrected.
- Component catalog (21): version 0.2.2. Link to 25 corrected.
- Roadmap (10): version 0.7.0.
- README: version 0.9.0. Index rows 26 to 28 added.

### Notes

- Quasar component, directive, and composable names are marked *(verify)*. The Quasar docs site returned 404 to automated fetch, so names come from web search and must be checked (OQ-UIX-01, OQ-EDT-01).
- Browser support tiers are a first assessment, not checked data (OQ-API-01).

## [0.8.0] - 2026-11-29

### Added

- Template and component formatter, `penoos fmt` (08 §3.1): formatting rules for `view!` bodies, attribute order, idempotence, and `--check`.
- Template and component lint, `penoos lint` (08 §3.1): 14 rules `PENOOS-L001` to `PENOOS-L014` with deny and warn levels, suppression with a reason, `--fix`, and `--json`.
- Template lint and format rules in reactivity and templates (05 §9.4), and a component quality-bar item (07 §8, item 8).
- Open questions OQ-LINT-01 (view formatter approach) and OQ-LINT-02 (language server in 1.0) (20, Epic 6). Total 55.
- Roadmap phase 6 step for `penoos fmt` and `penoos lint` (10).
- Feature matrix rows for the formatter, lint, and lint language server (16 §6).

### Changed

- Tooling, CLI and devtools (08): version 0.3.0. CLI table rows for `fmt` and `lint`.
- Reactivity, router and state (05): version 0.5.0.
- UI components and styling (07): version 0.3.0.
- Workspace and scaffold (03): version 0.3.1. Linting row points to 08 §3.1.
- Test strategy (09): version 0.3.1. Format and lint gate covers view templates.
- Roadmap (10): version 0.6.0.
- Build, package, deploy and CI/CD (24): version 0.1.1. Lint stage runs the new commands.
- Feature support matrix (16): version 0.7.0.
- Decisions and open questions (20): version 0.6.0.
- README: version 0.8.0.

## [0.7.0] - 2026-11-28

### Added

- Named routes with add and remove, pattern and glob routes, and typed `url_for` (05 §4.6).
- Route guard with ACL (`acl_guard`) and a route-level example (05 §4.7), linked from 22 §6.9.
- Runtime register and unregister of routes, stores, directives, catalogs, and rules (05 §4.8).
- Modules and micro-frontends (23, new): manifest `penoos-module.json`, composition modes, lifecycle, shared singletons, failure and recovery, security, versioning, and developer workflow.
- Build, package, deploy, and CI/CD (24, new): build outputs, packages (static bundle, module archive, OCI image, standalone binary, offline HTML, installers), Docker, Kubernetes, release and rollback, CI/CD stages, GitHub Actions and GitLab CI notes, and a verification matrix.
- Unit tests with mocks and a simulation environment (09 §2.4), E2E scenario table (09 §2.5), and links to 15 and 24 (09 §2.6).
- Security audit program with tools and finding policy (15 §3.2) and benchmark program per run type (15 §4.4).
- Open questions OQ-MOD-01 to OQ-MOD-03 (Epic 7), OQ-TEST-01 (Epic 7), and OQ-DEP-01 and OQ-DEP-02 (Epic 6) (20).
- Feature matrix rows for router concepts, modules, testing, benchmarks, security audit, build and packaging, Docker, Kubernetes, and CI/CD (16 §2 and §6).
- Build pipeline pointer to 24 (08 §5).

### Changed

- Benchmark regression thresholds unified: 5 percent with significance blocks merge, and a 10 percent budget breach blocks release (05 §7, 09 §2.3, 15 §4.3).
- Reactivity, router and state (05): version 0.4.0.
- Test strategy (09): version 0.3.0.
- Quality, security and accessibility (15): version 0.2.0. Regression gate corrected.
- Decisions and open questions (20): version 0.5.0. Epic 6 now has 4 items and Epic 7 has 6. Total 53.
- Feature support matrix (16): version 0.6.0.
- Providers, localization and access (22): version 0.1.2.
- Tooling, CLI and devtools (08): version 0.2.0.
- README: version 0.7.0. Index rows added for 23 and 24. The UI components catalog row is unnumbered (`—`) to avoid a clash with doc 23.

## [0.6.0] - 2026-11-28

### Added

- UI components catalog (ui-components-catalog, new): every rust-ui component (80 entries) plus three Penoos components, grouped into seven categories with a table of contents. Each entry has name, title, priority, description, behavior, variations, and a mockup link.
- Catalog mockups under `mockups/catalog/`: 75 new SVGs, 83 files in total, one per catalog entry.
- Forms (07 §9): field model with help text, nested per-field error shape (`result.products[3].name.errors`), error lifecycle, sync and async validation, and the AutoForm mapping table.
- Icons (07 §10): SVG and icon-font kinds, three source modes (inline, external directory, generated in place), and accessibility and mirroring rules.
- Reordering and file drop (07 §11).
- RTL, Intl provider, calendars, and Temporal-style dates (07 §12).
- Accessibility, pixel accuracy, responsive, and motion rules (07 §13), applied to every component.
- Open questions OQ-FORM-01, OQ-ICON-01, OQ-DND-01, OQ-RTL-01, and OQ-TIME-01 (Epic 5) (20).
- Feature matrix rows for the form model, icons, RTL, drag and drop, and calendars (16 §3).
- README index row for the catalog.

### Changed

- UI components and styling (07): version 0.2.0. Catalog link in §1, forms, icons, and new sections 11 to 13, open items moved to §14.
- Nested error shape note and link to 07 §9.2 in platform validation (04 §3.8): version 0.3.0.
- Providers, localization and access (22): version 0.1.1. Link to 07 §12 for calendars and Temporal.
- Component catalog (21): version 0.2.1. Input entry links to the form model and the components catalog.
- Feature support matrix (16): version 0.5.0.
- Decisions and open questions (20): version 0.4.0. Epic 5 now has 19 items, and the total is 47.
- README: set version 0.6.0.

## [0.5.0] - 2026-11-28

### Added

- Providers, localization, and access control (22, new): provider model for theme, locale, layout, and ACL; theme handle `use_theme`; i18n with TOML catalogs, typed keys, fallback chains, `Intl` and ICU4X formatting, direction, and `penoos i18n check`; layout provider with named shells; `can:` directive (Vue `v-can`) with `.disable` and `.hide` modifiers; route, feature, and action authorization; sync and async ACL rules with caching and server enforcement.
- Feature matrix rows for providers, i18n, formatting, layout, `can:`, route and feature authorization, ACL sync and async, and server parity (16 §2).
- Cross-links to doc 22 from reactivity, router, and state (05 §4.5, §9.2) and theming (19 §5).
- Open questions OQ-I18N-01, OQ-I18N-02, and OQ-LAYOUT-01 (Epic 5), and OQ-ACL-01 and OQ-ACL-02 (Epic 11) (20).
- Roadmap steps for providers, the `can` directive, ACL, i18n, `penoos i18n check`, and ICU4X formatting in phases 4 to 6 and 8 (10).
- README index row for doc 22.

### Changed

- Reactivity, router, and state (05): version 0.3.0. Route-access bullet in §4.5 and `can:action` row in §9.2.
- Feature matrix (16): version 0.4.0.
- Theming and configuration (19): version 0.1.1. Link to the `use_theme` handle.
- Decisions and open questions (20): version 0.3.0. Epic 5 now has 14 items, Epic 11 has 4, and the total is 42.
- Roadmap (10): version 0.5.0.
- README: set version 0.5.0.

## [0.4.0] - 2026-11-28

### Added

- Reactivity, props, and binding (05 §1.1, §2): `watch` and `flush` primitives, Vue-to-Penoos mapping table, one-way props with validation, events, two-way binding with `model`, and context and error boundaries.
- Slots (05 §2.5): default, named, and scoped slots, plus slot directives.
- Stores (05 §3.1 to §3.3): Pinia-style `define_store` with state, getters, actions, and reset; modular stores; store plugins.
- Router concepts (05 §4.5): typed route meta, global and in-component guards, lazy routes, reactive params, keep-alive, and route-scoped store modules.
- Template and directives (05 §9): built-in directive table and the custom `Directive` trait.
- Hooks and lifecycle (05 §10): `on_mount`, `on_cleanup`, and watchers.
- Durable state (05 §11): storage tiers, persist, hydration, migration, journal recovery, failure handling, scope and reset, and privacy.
- `penoos-state` framework crate (02 F6, 03 crate tree and crate map) for persistence and recovery. It keeps `penoos-reactive` free of dependencies (D1).
- Feature matrix rows for watchers, stores, props, binding, slots, directives, hooks, custom directives, modular stores, router concepts, and persisted and recoverable state (16 §2).
- Open questions OQ-CORE-03 to OQ-CORE-05 for recoverable state, encrypted persisted secrets, and native directive capabilities (20).
- Roadmap steps for the new concepts in phases 1, 3, 4, 5, and 7 (10).

### Changed

- Reactivity, router, and state (05): version 0.2.0. Sections 9 to 11 added, open items moved to §12, and changelog moved to §13.
- Architecture overview (02): version 0.3.0.
- Workspace and scaffold (03): version 0.3.0.
- Feature matrix (16): version 0.3.0.
- Decisions and open questions (20): version 0.2.0. Epic 1 now has 5 items and the total is 37. OQ-CORE-01 and OQ-CORE-02 cite 05 §12.
- Component catalog (21): version 0.2.0. Hook mapping cites 05 §10 and gains `watch`.
- Web APIs extended (12): version 0.1.2. Cleanup reference now points to 05 §1.4.
- Roadmap (10): version 0.4.0.
- README: set version 0.4.0, and the doc 05 index description.

: DOM, Canvas 2D, WebGL2, WebGPU, wgpu, and CPU backends; host selection; frame pacing; parallel tile and mesh work; HiDPI; multi-monitor; screen capture and sharing; shader validation.
- Theming and configuration (19): dark, light, and system modes; design token layers; theme definition; runtime switching; configuration scopes; customization safety; accessibility preferences.
- Component catalog (21): 11 components, each with title, description, SVG preview, reactive hooks (useState, useMemo, useEffect, lifecycle), and an event matrix for keyboard, mouse, touch, network, upload, download, stream, file, storage, permission, and location.
- Decisions and open questions register (20): D1 to D4, R1 to R15, and 34 open questions (OQ-*) grouped by 11 epics and features, with sources and decide-by phases. Other drafts point to these IDs.
- Eight catalog preview mockups under `mockups/catalog/`.
- Display and HiDPI subsection in the PDF subsystem (13 §2.3.1).
- Feature matrix section for rendering, displays, theming, and catalog (16 §7).
- Requirements FR-35 to FR-39 (01 §5.9).
- Roadmap phase 15 (rendering and theming test suite), milestone M12, and new risks (10).
- README index rows for documents 18 to 21.

### Changed

- Roadmap (10): version 0.3.0, phases 11 to 15 in the 1.x train.
- Feature matrix (16): sections 7 to 9 (sections 7 and 8 renumbered to 8 and 9); version 0.2.0.
- Open-question sections of documents 04 to 09, 12, 13, 14, 15, and 17 now point to the register (20). Each document has a version bump (PATCH, or MINOR for doc 13 and 16).
- Document dates corrected from 2026-11-29 to 2026-11-28 in the headers of documents 01 to 17 and the README, and in the 0.2.0 entry below. The 2026-11-29 dates in the change-log history of documents 13 and 16 are kept as records.

## [0.2.0] - 2026-11-28

### Added

- Extended platform APIs: canvas, cookie, SVG, location, navigation, speech (TTS and ASR), local AI inference, and local, session, and IndexedDB storage (12).
- PDF subsystem: parsing, all viewer modes, flip book, layers, attachments, forms, annotations, signatures, and security model (13).
- 3D and model renderer: scene graph, cameras, glTF and OBJ or STL loaders, animation, streaming, and backends (14).
- Quality, security, and accessibility: WCAG 2.2 criteria, OWASP Top 10:2025 mapping, performance budgets, profiling, benchmarks, energy, and safety (15).
- Feature support matrix with priorities and phases (16).
- Component behavior contracts with keyboard maps and accessibility notes (17).
- SVG mockups for the PDF viewer modes, the flip book, and the model viewer under `mockups/`.
- Roadmap phases 11 to 14 (1.x feature train), milestones M8 to M11, and new risks.
- Recommendations R13 (local AI runtime behind a trait), R14 (PDF input security), and R15 (energy and frame budgets).
- Goals G14 to G20 and functional requirements FR-22 to FR-34 (01).

### Changed

- Vision and scope (01): new goals, requirements, and NFRs for accessibility, security, performance, energy, and safety.
- Architecture overview (02): layer diagram and table extended with the new crates, extension points, and cross-cutting concerns.
- Workspace and scaffold (03): crate map and feature flags extended for the new modules.
- Platform and web APIs (04): module table and storage consent note.
- Extensibility, testing, and docs (09): quality gates for accessibility, security, benchmarks, energy, safety, PDF, and 3D.
- Roadmap (10): version 0.2.0, phases 11 to 14, milestones, and risks. The local AI runtime reference now points to R13.
- Recommendations (11): version 0.2.0 and R13 to R15. The four decisions D1 to D4 are unchanged.
- README: version 0.2.0, index rows for documents 12 to 17.

## [0.1.0] - 2026-11-28

### Added

- Initial draft set, documents `01` to `11`, plus this index and changelog.
- Vision, scope, requirements, and quality attributes (01).
- Layered architecture, core model, and dependency rules (02).
- Workspace layout, crate map, feature flags, and scaffold proposal (03).
- Low-level platform API design for DOM, fetch, WebSocket, WebRTC, storage, JSON, and validation (04).
- Reactivity, router, state management, and data-loading model (05).
- Rendering modes (CSR, SSR, SSG, hydration, PWA) and native targets (Android, iOS, GTK, desktop) (06).
- Component system with copy-in registry, Tailwind and pure CSS styling, responsive design (07).
- CLI, dev server, hot reload, macros, and devtools (08).
- Plugin model, testing strategy, and documentation standards (09).
- Phased roadmap with exit criteria (10).
- Recommendations and four open decisions (11).
