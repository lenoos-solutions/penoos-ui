# 16 — Feature Support Matrix

| Field        | Value      |
|--------------|------------|
| Version      | 0.10.0     |
| Status       | Draft      |
| Last updated | 2026-12-02 |

This matrix lists every feature in the draft set with its priority, target roadmap phase (see [10](./10-roadmap.md)), target platforms, and the document that owns the design. It is the single place to check what is planned for 1.0, what is later, and what is out of scope.

## 1. Legend

- **Priority**: P0 required for the first usable release, P1 required for 1.0, P2 later.
- **Phase**: roadmap phase number, or "Post-1.0".
- **Platforms**: W = web CSR, S = SSR and SSG, P = PWA, G = GTK, D = desktop, A = Android, I = iOS.
- **Status**: Planned (design only), Spike (time-boxed prototype), Out of scope.

## 2. Core and framework

| Feature                                   | Priority | Phase | Platforms      | Owner doc | Status  |
|-------------------------------------------|----------|-------|----------------|-----------|---------|
| Fine-grained signals, memo, effect, resource, store | P0 | 1     | all            | 05        | Planned |
| View macro with compile-time checks       | P0       | 3     | W, S, G, D, A, I | 08      | Planned |
| Components, props, slots, context         | P0       | 3     | all            | 02, 07    | Planned |
| Error boundaries                          | P0       | 3     | W, S           | 02        | Planned |
| Router with nested routes and guards      | P0       | 4     | all            | 05        | Planned |
| CSR, SSR, SSG, hydration                  | P0       | 4, 7  | W, S           | 06        | Planned |
| Server functions                          | P0       | 4     | W, S           | 05, 06    | Planned |
| PWA (manifest, service worker, offline)   | P1       | 7     | P              | 06        | Planned |
| Native GTK and desktop                    | P1       | 8     | G, D           | 06        | Planned |
| Android and iOS                           | P1       | 9     | A, I           | 06        | Planned |
| Hot reload (view patch first)             | P0       | 6     | W, S           | 08        | Planned |
| CLI (new, dev, build, add, plugin)        | P0       | 6     | all            | 08        | Planned |
| Devtools (component tree, signal graph, timeline) | P1 | 6, 10 | W           | 08        | Planned |
| Plugin API                                | P1       | 9, 10 | all            | 09        | Planned |
| Fine-grained watchers (`watch`, `flush`)  | P0       | 1     | all            | 05        | Planned |
| Pinia-style stores (state, getters, actions, subscribe) | P0 | 1 | all         | 05        | Planned |
| Props (one-way, validated, read-only)     | P0       | 3     | all            | 05        | Planned |
| One-way and two-way binding, `model`, v-model pattern | P0 | 3 | all         | 05        | Planned |
| Slots: default, named, scoped, fallback   | P0       | 3     | all            | 05        | Planned |
| Built-in directives (if, show, for, bind, on, model, class, style, slot, ref, once, text) | P0 | 3 | all | 05 | Planned |
| Hooks (`use_*`) and lifecycle             | P0       | 3     | all            | 05        | Planned |
| Custom directives with capability checks  | P1       | 5     | all            | 05        | Planned |
| Modular stores and store plugins          | P1       | 4     | all            | 05        | Planned |
| Router concepts (typed meta, global guards, lazy routes, keep-alive) | P1 | 4 | all | 05 | Planned |
| Router named routes, add and remove, pattern and glob | P1 | 4 | all | 05 | Planned |
| Route and action guards with ACL (`acl_guard`) | P1 | 4 | all | 05, 22 | Planned |
| Runtime register and unregister of routes, stores, and directives | P1 | 4, 9 | all | 05, 23 | Planned |
| Persisted state (opt-in, versioned, migrations) | P1  | 7     | W, P, D, G, A, I | 05, penoos-ui-state | Planned |
| Recoverable state (journal, snapshot, replay) | P1 | 7, 10 | W, P, D, G, A, I | 05, penoos-ui-state | Planned |
| Providers for theme, layout, locale, and access (shared contract) | P1 | 4, 5 | all | 22 | Planned |
| Localization: typed catalogs, plural and select, fallback, direction | P1 | 5 | all | 22 | Planned |
| Locale formatting (numbers, dates, currency) with `Intl`; ICU4X opt-in on native | P1 | 5, 8 | W on `Intl`; P, D, G, A, I opt-in | 22 | Planned |
| Layout provider (named shells, slots, adaptive sidebar) | P1 | 4 | all | 22 | Planned |
| `can:` directive (action authorization, remove, disable, or hide) | P1 | 4 | all | 22, 05 | Planned |
| Route and feature authorization (`meta.access`, `Gate`) | P1 | 4 | all | 22 | Planned |
| ACL rules, sync and async, with cache and race handling | P1 | 4 | all | 22 | Planned |
| Server-side authorization parity (same rules, deny by default) | P0 | 4 | all | 22 | Planned |

## 3. Platform APIs (typed, low level)

| Feature                                   | Priority | Phase | Platforms      | Owner doc | Status  |
|-------------------------------------------|----------|-------|----------------|-----------|---------|
| DOM access and events                     | P0       | 2     | W              | 04        | Planned |
| Fetch (typed, streaming, abort, timeout)  | P0       | 2     | W, S           | 04        | Planned |
| WebSocket (reconnect, typed messages)     | P0       | 2     | W, S           | 04        | Planned |
| WebRTC (data channels, media, signalling) | P1       | 2 (spike), 10 | W      | 04        | Planned |
| JSON with optional serde                  | P0       | 2     | all            | 04        | Planned |
| Validation (client and server)            | P0       | 2     | all            | 04        | Planned |
| Form model, nested per-field errors, help text, AutoForm | P1 | 5 | all | 07 | Planned |
| Icons (SVG or icon font, inline, external, or generated) | P1 | 3 | all | 07 | Planned |
| RTL layout with logical styles            | P1       | 5     | all            | 07, 22    | Planned |
| Drag and drop reordering and file drop    | P1       | 8     | all            | 07        | Planned |
| Calendars and Temporal-style dates        | P1       | 5     | all            | 07        | Planned |
| Canvas 2D                                 | P1       | 10    | W              | 12        | Planned |
| Canvas WebGL2 and WebGPU                  | P1       | 10    | W              | 12, 14    | Planned |
| Cookies (secure defaults, consent hook)   | P0       | 2     | W, S           | 12        | Planned |
| SVG (typed builder, sanitizer, geometry)  | P1       | 10    | W, S           | 12        | Planned |
| Location (Geolocation, coarse default)    | P1       | 10    | W, A, I, G     | 12        | Planned |
| Navigation (History and Navigation API)   | P0       | 2, 4  | W, S           | 12, 05    | Planned |
| TTS (text to speech)                      | P1       | 10    | W, A, I, G     | 12        | Planned |
| ASR (speech recognition)                  | P1       | 10    | W, A, I, D     | 12        | Planned |
| Local AI model inference (embedded)       | P2       | 10 (spike), Post-1.0 | W, A, I, D | 12 | Spike   |
| `localStorage` and `sessionStorage`       | P0       | 2     | W; in-memory on native | 04, 12 | Planned |
| IndexedDB (typed stores, migrations)      | P0       | 2     | W; SQLite native | 04, 12  | Planned |
| Cache Storage (offline assets)            | P0       | 7     | P              | 06, 12    | Planned |
| Camera (media access)                     | P1       | 10    | W, A, I        | 14        | Planned |
| File (picker, read, save)                 | P1       | 10    | all            | 14, 12    | Planned |
| Streaming (chunked, WebSocket and WebRTC deltas) | P1 | 10   | W, S           | 14, 04    | Planned |
| Pointer, mouse, touch information, and keyboard input | P0 / P1 | 2, 16b | W, D, A, I | 26 | Planned |
| Command shortcuts and clickaway detection | P0       | 2     | W, D           | 26        | Planned |
| Selection, drag and drop, and clipboard   | P0 / P1  | 2, 16b | W, D, A, I     | 26        | Planned |
| Animation (Web Animations, frame timing)  | P0       | 2     | W              | 26, 27    | Planned |
| Intersection and Resize Observer          | P0       | 2     | W              | 26, 27    | Planned |
| Fullscreen, screen, orientation, wake lock | P1      | 16b   | W, A, I        | 26, 18    | Planned |
| Screen capture, Web Codecs, and printing  | P1       | 16b   | W              | 26, 18    | Planned |
| Web Audio, audio controller, and speech   | P0 / P1  | 11, 14 | W, A, I, D    | 26, 12    | Planned |
| Vibration (Android only)                  | P2       | 16b   | A              | 26        | Planned |
| Geolocation helper and permission prompts | P0       | 11    | W, A, I, G     | 26        | Planned |
| Fetch, XHR (upload progress), and SSE     | P0 / P1 / P2 | 2, 16b | W, S       | 26, 04    | Planned |
| WebRTC                                    | P1       | 16b   | W              | 26, 04    | Planned |
| Web Workers, MessageChannel, and BroadcastChannel | P1 | 16b  | W, D           | 26, 27    | Planned |
| Service Worker, Push, Notifications, and Background Sync | P0 / P1 / P2 | 2, 16b | W, P | 26 | Planned |
| Page Visibility, focus, and network status | P0  | 2     | W, D, A, I     | 26        | Planned |
| URL and Navigation APIs                   | P0 / P1  | 2, 11 | W, S           | 26, 12    | Planned |
| Storage, cookies, Storage Access, and quota | P0 / P1 | 2, 16b | W, S          | 26, 12    | Planned |
| File, Directory, File System Access, and Object URLs | P0 / P1 | 2, 16b | all    | 26        | Planned |
| Compression Streams and Streams API       | P0 / P1  | 2, 16b | all            | 26        | Planned |
| Accessibility (ARIA reflection, `ariaX` properties) | P0 | per 15 | W, D, A, I | 26, 15 | Planned |

## 4. PDF subsystem

| Feature                                        | Priority | Phase | Platforms | Owner doc | Status  |
|------------------------------------------------|----------|-------|-----------|-----------|---------|
| Parser, xref, object streams, repair           | P0       | 11    | all       | 13        | Planned |
| Fonts (standard 14, TrueType, CFF, Type 1)     | P0       | 11    | all       | 13        | Planned |
| Image codecs (JPEG, JBIG2, CCITT, JPX optional) | P0      | 11    | all       | 13        | Planned |
| Encryption (RC4, AES, passwords)               | P0       | 11    | all       | 13        | Planned |
| Text layer and search                          | P0       | 11    | all       | 13        | Planned |
| Layers (optional content)                      | P1       | 12    | all       | 13        | Planned |
| Attachments (list, open with confirmation)     | P1       | 12    | all       | 13        | Planned |
| Digital signature verification                 | P1       | 12    | all       | 13        | Planned |
| Digital signing (pluggable signer)             | P1       | 13    | W, D, G, A, I | 13    | Planned |
| Annotations (read and create)                  | P1       | 12    | all       | 13        | Planned |
| Highlight, shapes, ink, notes                  | P1       | 12    | all       | 13        | Planned |
| Watermark (view and export)                    | P1       | 12    | all       | 13        | Planned |
| Forms (read, fill, validation)                 | P1       | 11, 12 | all      | 13        | Planned |
| Table of contents, thumbnails, links           | P0       | 11    | all       | 13        | Planned |
| Pop-ups and popovers                           | P1       | 12    | all       | 13, 07    | Planned |
| Vertical and horizontal continuous modes       | P0       | 11    | all       | 13        | Planned |
| Single, dual, book, and presentation modes     | P0       | 11    | all       | 13        | Planned |
| Flip book single and dual (realistic, with shadow and events) | P1 | 12 | W, A, I, D | 13  | Planned |
| Slide mode and card mode                       | P1       | 12    | all       | 13        | Planned |
| Reading mode (vertical, horizontal)            | P1       | 11    | all       | 13        | Planned |
| Notebook mode                                  | P1       | 12    | all       | 13        | Planned |
| Carousel                                       | P1       | 12    | all       | 13        | Planned |
| Transitions and animations                     | P1       | 12    | all       | 13        | Planned |
| GIF, video, audio, slides in documents         | P1       | 12    | W, D      | 13        | Planned |
| Print and export                               | P1       | 13    | W, D      | 13        | Planned |
| JavaScript in PDF                              | n/a      | n/a   | n/a       | 13        | Out of scope |

## 5. 3D and model rendering

| Feature                                   | Priority | Phase | Platforms      | Owner doc | Status  |
|-------------------------------------------|----------|-------|----------------|-----------|---------|
| Scene graph, primitives, PBR materials    | P0       | 12    | W              | 14        | Planned |
| Perspective and orthographic cameras      | P0       | 12    | W              | 14        | Planned |
| Orbit, fly, first-person, and follow controls | P0   | 12    | W, D           | 14        | Planned |
| glTF 2.0 (`.glb` and `.gltf`) loader      | P0       | 12    | W, D           | 14        | Planned |
| Picking (ray, BVH)                        | P0       | 12    | W              | 14        | Planned |
| Shadows (directional, spot)               | P1       | 12    | W              | 14        | Planned |
| WebGPU and WebGL2 backends                | P0       | 12    | W              | 14        | Planned |
| Animation (clips, skinning, morph)        | P1       | 13    | W              | 14        | Planned |
| OBJ and STL import                        | P1       | 13    | W, D           | 14        | Planned |
| Progressive loading and streaming updates | P1       | 13    | W              | 14        | Planned |
| KTX2 textures and post-processing         | P1       | 13    | W, D           | 14        | Planned |
| Native GPU backend (Vulkan, Metal, GL)    | P2       | 14    | D, A, I        | 14        | Planned |
| WebXR (web, stage D) and native AR and VR (stage E) | P1 web, P2 native | Phase 13 to 14; native post-1.0 | W, A, I     | 14, 30    | Planned |
| Physics (Rapier adapter)                  | P1       | 13    | W, D           | 30        | Planned |
| Spatial audio (positional, distance models) | P0     | 13    | W, D           | 30        | Planned |
| Device-neutral input (mouse, touch, pen, keyboard, gamepad) | P0 | 12 | W, D, A, I | 30 | Planned |
| Logging, stats overlay, and inspector     | P0       | 12    | W, D           | 30        | Planned |
| Trace export and input replay             | P1       | 13    | W, D           | 30        | Planned |

## 6. Quality, security, and sustainability

| Feature                                       | Priority | Phase | Owner doc | Status  |
|-----------------------------------------------|----------|-------|-----------|---------|
| WCAG 2.2 AA conformance for components and viewers | P0  | 3 to 13 | 15, 17 | Planned |
| Accessibility test suite (automated and keyboard) | P0 | 3 onward | 15   | Planned |
| Screen reader test scripts (manual)           | P0       | 10    | 15        | Planned |
| OWASP Top 10:2025 security test suite         | P0       | 4 onward, 10 review | 15 | Planned |
| Fuzzing for parsers (PDF, glTF, JSON, SVG)   | P0       | 11    | 15, 13, 14 | Planned |
| Profiling and tracing                          | P1       | 10    | 15, 08    | Planned |
| Benchmarks and budgets in CI                   | P0       | 1 onward | 15     | Planned |
| Energy checks (hidden page, wakeups)           | P1       | 10    | 15        | Planned |
| Safety checks (flash, reduced motion, autoplay, permissions) | P0 | 5 onward | 15  | Planned |
| AI output validation and labeling              | P1       | 10    | 15, 12    | Planned |
| Security audit program (SAST, dependency, container, secrets, DAST) | P0 | 4 onward, 10 review | 15 | Planned |
| Benchmark program (merge, nightly, release candidate) with 5 and 10 percent gates | P0 | 1 onward | 15 | Planned |
| Unit tests with mocks and simulated environment | P0 | 2 onward | 09 | Planned |
| End-to-end scenario tests (Given/When/Then, visual checks) | P0 | 3 onward | 09 | Planned |
| Modules and micro-frontends (manifest, lazy load, register and unregister) | P1 | 4 onward, 10 hardening | 23 | Planned |
| Build, bundle, and package (static bundle, module archive, OCI image, standalone binary, offline HTML) | P0 | 6, 10 | 24 | Planned |
| Docker image and Kubernetes manifests      | P1       | 10    | 24        | Planned |
| CI/CD on GitHub Actions and GitLab CI      | P0       | 0 onward | 24     | Planned |
| Template and component formatter (`penoos fmt`) | P0 | 6 | 08 | Planned |
| Template and component lint with levels and suppression (`penoos lint`) | P0 | 6 | 08, 05, 07 | Planned |
| Lint and format language server for editors (OQ-LINT-02) | P2 | 6 to 1.x | 08 | Planned |

## 7. Rendering, displays, theming, and catalog

| Feature                                   | Priority | Phase | Platforms      | Owner doc | Status  |
|-------------------------------------------|----------|-------|----------------|-----------|---------|
| DOM and Canvas 2D render backends         | P0       | 3 to 4 | W             | 18        | Planned |
| Frame pacing and HiDPI scaling            | P0       | 3 to 4 | W, D          | 18        | Planned |
| WebGL2 backend with context-loss recovery | P0       | 8     | W              | 18, 14    | Planned |
| WebGPU backend                            | P1       | 8 to 9 | W             | 18, 14    | Planned |
| wgpu native backend                       | P1       | 8 to 9 | D, A, I       | 18, 14    | Planned |
| Multi-monitor and per-monitor DPI         | P1       | 8 to 9 | D             | 18        | Planned |
| Screen capture and sharing                | P1       | 9 to 10 | W, D, A, I   | 18        | Planned |
| Shader validation pipeline                | P1       | 9 to 10 | W, D         | 18        | Planned |
| CPU rasterizer (1.0 or 1.x, OQ-RND-02)    | P1       | 11 (1.x) | W, D, S     | 18, 13    | Spike   |
| Parallel tile and mesh work (workers, threads) | P0 | 3 to 4 | W, D, A, I  | 18        | Planned |
| Dark, light, and system themes            | P0       | 3 to 4 | W, D, A, I    | 19        | Planned |
| Design tokens with CSS custom properties  | P0       | 3 to 4 | W             | 19        | Planned |
| Tailwind preset                           | P1       | 5 to 7 | W             | 19, 07    | Planned |
| High-contrast and reduced-motion themes   | P0       | 5 to 7 | W, D, A, I    | 19, 15    | Planned |
| Contrast check at build time              | P0       | 5 to 7 | W, D, A, I    | 19, 15    | Planned |
| Native paint theme table                  | P1       | 8 to 9 | D, A, I       | 19        | Planned |
| Custom theme packages and theme devtools  | P1       | 10    | W, D, A, I     | 19, 08    | Planned |
| Component catalog with previews and hook mapping | P0 | 3 onward, published in 10 | Docs | 21 | Planned |
| Live WASM playground for the catalog      | P2       | Post-1.0 | Docs        | 21        | Spike   |
| Rendering test suite (frame, theme, and contrast checks) | P0 | 15 | W, D, A, I | 18, 19 | Planned |
| Gesture directives (ripple, touch pan, swipe, hold, repeat, scroll fire) | P1 | 16b | W, A, I | 27 | Planned |
| Behavior composables (timers, events, media query, transport) | P1 | 16b | all | 27 | Planned |
| Rich editor (WYSIWYG, pluggable, sanitized) | P1       | 16a (decisions accepted) | W     | 28        | Planned |
| Onscreen keyboard (multi-language, system IME) | P2 | 16a   | W, A, I        | 28        | Spike   |
| Date picker (Gregorian and Jalali)        | P1       | per 25 | all          | 25, 07    | Planned |
| Virtual scroll, infinite scroll, and pagination | P1 / P2 | per 25 | all      | 25        | Planned |
| Data grid with virtual rows and infinite load | P1 | per 25 | all            | 25        | Planned |
| Responsive layout primitive and breakpoints | P0     | 5     | all            | 25, 27    | Planned |
| Remaining catalog additions (FAB, knob, rating, timeline, slide item, parallax, popup edit, popup proxy, list, scroll area, pull to refresh, time picker) | P1 / P2 | per 25 | all | 25 | Planned |

## 8. Out of scope for 1.0

- JavaScript execution inside PDF and 3D content.
- XFA form rendering (read-only fallback considered for 1.x).
- Physics engine in core (1.x adds physics as a first-party adapter, see [30](./30-3d-feature-plan.md)).
- Native AR or VR (research spike after 1.0; WebXR is in 1.x, see [30](./30-3d-feature-plan.md) §4.15).
- Speech recognition engines not provided by the platform (no bundled cloud engine).
- Bundled AI model weights.

## 9. Dependency on decisions

Open questions for these areas are in the single register, [20](./20-decisions-and-open-questions.md).

| Feature area            | Decision needed                                              | Where |
|-------------------------|--------------------------------------------------------------|-------|
| Local AI inference      | Runtime choice: ONNX Runtime, candle, or both behind a trait (R13); OQ-AI-01 | [11](./11-recommendations-and-decisions.md) |
| Digital signing and crypto | Audited crate set and PKCS#11 scope (D3 dependency policy); OQ-PDF-02 | [11](./11-recommendations-and-decisions.md) |
| 3D shader translation   | WGSL to GLSL tool choice (D3); OQ-RND-05                      | [14](./14-model-3d-renderer.md) |
| PDF CPU rasterizer      | In 1.0 or 1.x; OQ-RND-02                                      | [13](./13-pdf-subsystem.md) |
| Default host and WebGPU | Webview or native default; WebGL2 baseline (OQ-RND-01, OQ-RND-03) | [18](./18-rendering-and-displays.md) |
| Theme contrast and fonts | Hard failure or warning; font packages in 1.0 (OQ-THM-02, OQ-THM-01) | [19](./19-theming-and-configuration.md) |
| Catalog playground and previews | Static docs in 1.0; generated previews (OQ-CAT-01, OQ-CAT-02) | [21](./21-component-catalog.md) |

## 10. Change log for this document

- 0.10.0 (2026-12-02): section 5 follows the 3D feature plan ([30](./30-3d-feature-plan.md)). Physics, spatial audio, device-neutral input, logging, and trace export are in scope. WebXR is P1 on web (stage D). Native XR stays post-1.0.
- 0.9.0 (2026-11-29): Phase 16 split in the roadmap. Editor and keyboard rows are Phase 16a. Gesture, composable, and browser API rows are Phase 16b (see [10](./10-roadmap.md)). Register 20 is v0.8.0.
- 0.8.0 (2026-11-29): rows added to section 3 for the browser APIs in [26](./26-web-platform-api-catalog.md) (input, selection, animation, observers, display, media, audio, networking, workers, PWA, storage, files, streams, and accessibility ARIA). Rows added to section 7 for the gesture directives, behavior composables, rich editor, onscreen keyboard, and new catalog components (owner docs 25, 27, 28). Phase values follow the roadmap (10, Phase 16) and the decision deadlines in 27 OQ-UIX and 28 OQ-EDT and OQ-KBD; component phases point to the catalog.
- 0.7.0 (2026-11-28): rows added to section 6 for the template formatter, the template and component lint, and the lint language server (owner doc 08).
- 0.6.0 (2026-11-28): rows added to section 2 for named routes, pattern and glob routes, route guards with ACL, and runtime register and unregister (owner docs 05, 22, 23). Rows added to section 6 for the security audit program, benchmark program, unit and E2E tests, modules and micro-frontends, build and packaging, Docker and Kubernetes, and CI/CD (owner docs 09, 15, 23, 24).
- 0.5.0 (2026-11-28): rows added to section 3 for the form model and AutoForm, icons, RTL, drag and drop, and calendars and Temporal-style dates (owner doc 07).
- 0.4.0 (2026-11-28): rows added to section 2 for providers, localization, locale formatting, layout provider, the `can:` directive, route and feature authorization, sync and async ACL rules, and server-side authorization parity (owner doc 22).
- 0.3.0 (2026-11-28): rows added to section 2 for props, bindings, `model`, slots, directives, hooks, watchers, Pinia-style and modular stores, router concepts, and persisted and recoverable state (owner doc 05 and the new `penoos-state`).
- 0.2.0 (2026-11-28): new section 7 for rendering, displays, theming, and catalog. Sections 7 and 8 renumbered to 8 and 9. Decisions now point to the register (20). Document dates corrected.
- 0.1.0 (2026-11-29): first matrix for the 1.0 and 1.x scope.


