# 20 — Decisions and Open Questions

| Field        | Value      |
|--------------|------------|
| Version      | 0.17.0     |
| Status       | Draft      |
| Last updated | 2026-12-02 |

This is the single register of decisions, recommendations, and open questions for the draft set. Every item is listed once, grouped by epic and feature, with an ID, a default proposal, a source section, and the phase by which it must be decided. Other drafts refer to these IDs instead of keeping their own lists. The source sections are kept as the detailed context.

Rules that keep the register authoritative:

- The three to four decision cap in [11](./11-recommendations-and-decisions.md) still holds. The four decisions are D1 to D4. Everything else is a recommendation (R-items) or an open question (OQ-items). A new proposal is added as an OQ-item with a default, not as a new D-item.
- Closing an item means writing an ADR (R12 in [11](./11-recommendations-and-decisions.md)), updating the source section to the next MAJOR version, and changing the status here to `Closed` with the ADR link.
- IDs are never reused. A closed item keeps its ID.

## 1. Legend

| Status | Meaning |
|--------|---------|
| Open | No default chosen yet |
| Leaning | A default is proposed and documented in the source |
| Proposed | Recommended now, not yet adopted (R-items) |
| Closed | Decided with an ADR |
| Accepted | The owner accepted the recommended answer, which is in the Default column. No ADR is needed. Follow-up work stays in the roadmap |

## 2. Decisions and recommendations

### 2.1 Architecture and core decisions (D-items)

| ID | Feature | Decision | Recommended option | Source | Status | Decide by |
|----|---------|----------|--------------------|--------|--------|-----------|
| D1 | Reactive core | Reactive model: fine-grained signals or virtual DOM | Option A, fine-grained signals | [11](./11-recommendations-and-decisions.md) §2, [ADR-001](./adr/ADR-001-reactive-model.md) | Accepted (owner, 2026-11-29) | Phase 1 |
| D2 | Native and host strategy | Native rendering strategy: webview, native widgets, or own renderer | Phased hybrid: webview first, GTK native widgets, own renderer evaluated after 1.0 | [11](./11-recommendations-and-decisions.md) §2, [06](./06-rendering-modes-and-targets.md) §10, [ADR-002](./adr/ADR-002-native-rendering-strategy.md) | Accepted (owner, 2026-11-29) | Phase 8 |
| D3 | Dependencies | Dependency policy for core and integrations | Option C, mixed: zero dependencies in runtime crates, well-known crates in tooling and opt-in features | [11](./11-recommendations-and-decisions.md) §2, [ADR-003](./adr/ADR-003-dependency-policy.md) | Accepted (owner, 2026-11-29) | Phase 0 |
| D4 | Styling and delivery | Styling strategy and component delivery | Option C, tokens with pure CSS and Tailwind paths, copy-in components | [11](./11-recommendations-and-decisions.md) §2, [19](./19-theming-and-configuration.md) §3, [ADR-004](./adr/ADR-004-styling-and-component-delivery.md) | Accepted (owner, 2026-11-29) | Phase 3 |

Fixed rule (not open): D5 in [02](./02-architecture-overview.md) §5 says application code depends on the facade crate `penoos`, not on internal crates.

### 2.2 Recommendations (R-items)

| ID | Epic | Recommendation | Status |
|----|------|----------------|--------|
| R1 | Core | Keep `penoos-ui-reactive` free of third-party dependencies | Proposed |
| R2 | Core | Put every platform capability behind a trait with a fake for tests | Proposed |
| R3 | Process | Enforce layer dependencies in CI with a script and `cargo deny` | Proposed |
| R4 | Web and SSR | Escape by default in SSR; validate on client and server with one schema | Proposed |
| R5 | Process | Make every example a workspace member with an e2e test | Proposed |
| R6 | Quality | Benchmark suite and bundle-size budget in CI from phase 1 | Proposed |
| R7 | Process | Conventional Commits, per-crate changelogs, `cargo-semver-checks` before release | Proposed |
| R8 | Tooling | Generated code is reproducible and checked by golden tests | Proposed |
| R9 | Quality | Accessibility is a gate: keyboard and role checks on every interactive component | Proposed |
| R10 | Core | `#![forbid(unsafe_code)]` where possible; document remaining `unsafe` | Proposed |
| R11 | Tooling | CLI file writes are a safety boundary: diff before overwrite, checksums | Proposed |
| R12 | Process | Write an ADR for every accepted decision | Proposed |
| R13 | Local AI | `InferenceBackend` trait; candle by default, ONNX Runtime opt-in; confirm in phase 9 spike | Proposed |
| R14 | PDF | Treat PDF input as hostile: worker sandbox, no scripts, no network by default | Proposed |
| R15 | Quality | Budget energy and frame cost per feature; pause hidden rendering; honour reduced motion | Proposed |

## 3. Open questions by epic and feature

Accepted on 2026-11-29. The owner asked to "accept and close all open question if any professional recommendation or solution is in defaults". The answer in the Default column is the decision for every item below, except the two marked Open. Accepted items no longer count as open. Follow-up work (spikes, pinning, RC checks) stays in the roadmap ([10](./10-roadmap.md)). Decisions D1 to D4 are not questions and keep their own status in §2.

### Epic 1 — Core, reactivity, and router

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-CORE-01 | Resource and state | Should `resource` integrate with an external query cache? | Not in 1.0 | [05](./05-reactivity-router-state.md) §12 | Phase 4 |
| OQ-CORE-02 | Router | Should router state persist across native app restarts? | Priority P2, after 1.0 | [05](./05-reactivity-router-state.md) §12 | Phase 8 |
| OQ-CORE-03 | Recoverable state | How are journal replay conflicts and cross-tab write order resolved? | Last-write-wins by version; losing write logged | [05](./05-reactivity-router-state.md) §11.4, §11.5 | Phase 7 |
| OQ-CORE-04 | Persisted state | How are keys for encrypted persisted secrets created, stored, and rotated? | Accepted: platform keystore (Keychain, Android Keystore, Secret Service, Credential Manager); non-extractable WebCrypto keys on web; AES-GCM envelopes with a key ID for rotation. Plain storage never holds secrets | [05](./05-reactivity-router-state.md) §11.1 | Phase 10 |
| OQ-CORE-05 | Directives | Which directive capabilities must each native backend provide (Android, iOS)? | Dev warning and no-op when missing | [05](./05-reactivity-router-state.md) §9.3 | Phase 9 |

### Epic 2 — Platform and web APIs

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-WEB-01 | DOM | Should `penoos-ui-web-api` expose a generic `Element` trait or only concrete types? | Accepted: concrete typed handles (`HtmlInputElement`, and so on) are the public API. One sealed marker trait `Element` is exported for generic bounds only, and downstream crates cannot implement it. Native backends implement the same handles through an internal trait, so the D2 outcome does not change the public API. Not blocked by D2 or D4 | [04](./04-platform-and-web-apis.md) §8 | Phase 3 |
| OQ-WEB-02 | WebRTC | Scope of WebRTC signalling helpers in 1.0 | Minimal helpers; signalling is app-owned | [04](./04-platform-and-web-apis.md) §8 | Phase 5 |
| OQ-WEB-03 | Cookies | Should the cookie module use Cookie Store API only on supporting browsers, or always the fallback? | Accepted: Cookie Store API when present, fallback otherwise. The client cookie module handles non-sensitive cookies only; session cookies are server-set `HttpOnly` | [12](./12-web-apis-extended.md) §14 | Phase 11 |
| OQ-API-01 | Support data | Which support source decides each row's tier and minimum browser versions? | The `web-features` npm package (Baseline data), pinned per build and checked in CI through a generated table | [26](./26-web-platform-api-catalog.md) | Phase 2 |
| OQ-API-02 | Payments | Is the Payment Request API in core, or a separate `penoos-payment` crate with a server-side adapter only? | Separate crate, P2 | [26](./26-web-platform-api-catalog.md) | Phase 16 |
| OQ-API-03 | Color | Which "Color API" does Penoos target: CSS Color 4 only, or the browser's color picker too? | CSS Color 4 and a pure Rust color type | [26](./26-web-platform-api-catalog.md) | Phase 5 |
| OQ-API-04 | Background work | What does the "Background Task API" mean: Background Sync, Background Fetch, idle callbacks, or a task scheduler? | Scheduler with fallback to `setTimeout`; background sync is P2 | [26](./26-web-platform-api-catalog.md) | Phase 7 |
| OQ-API-05 | Codes | Does QR and barcode generation ship in core, or as an opt-in crate? | Opt-in crate; reading uses Shape Detection when present | [26](./26-web-platform-api-catalog.md) | Phase 16 |
| OQ-API-06 | Permissions | Which permission prompts need an in-app explanation screen by default? | Location, notifications, camera, microphone, screen capture | [26](./26-web-platform-api-catalog.md) | Phase 10 |
| OQ-API-07 | Files | Does the File System Access API replace the file input where available, or stay opt-in? | Opt-in; the file input stays the default | [26](./26-web-platform-api-catalog.md) | Phase 16 |
| OQ-API-08 | Watch rows | Are Watch rows (Ink, Presentation, Document PiP, Sensor, Contact Picker) promoted only after two browsers ship them? | Yes | [26](./26-web-platform-api-catalog.md) | Phase 16 |

### Epic 3 — Rendering, displays, and hosts

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-RND-01 | Host selection | Default host for a new project: `webview` or `native`? | `webview` for web-first, `native` for GTK-first | [18](./18-rendering-and-displays.md) §13 | Phase 8 |
| OQ-RND-02 | CPU rasterizer | Does the CPU rasterizer ship in 1.0 or 1.x? (also in 13 §13 and 14 §15) | Ship in 1.0 for SSR thumbnails, as a test oracle at minimum | [18](./18-rendering-and-displays.md) §13, [13](./13-pdf-subsystem.md) §13, [14](./14-model-3d-renderer.md) §15 | Phase 8 |
| OQ-RND-03 | WebGPU | Require WebGPU for new 3D features, or keep WebGL2 as the 1.0 baseline? | WebGL2 baseline; WebGPU preferred when present | [18](./18-rendering-and-displays.md) §13 | Phase 8 |
| OQ-RND-04 | Threads | Web build defaults to threads (needs COOP and COEP) or single-threaded workers? | Single-threaded workers by default; threads opt-in | [18](./18-rendering-and-displays.md) §6, §13 | Phase 8 |
| OQ-RND-05 | Shaders | WGSL to GLSL translation built in (naga) or external tool? (also 14 §15) | Built in via naga, build time only | [18](./18-rendering-and-displays.md) §13, [14](./14-model-3d-renderer.md) §15 | Phase 8 |
| OQ-RND-06 | Capture | Does screen capture on iOS ship in 1.0 (ReplayKit broadcast needs an extension)? | Defer broadcast to 1.x | [18](./18-rendering-and-displays.md) §13 | Phase 9 |

### Epic 4 — Rendering modes and server

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-SSR-01 | SSG | Is SSG incremental regeneration part of 1.0 (currently P2)? | Not in 1.0 | [06](./06-rendering-modes-and-targets.md) §10 | Phase 7 |

### Epic 5 — UI kit, theming, and components

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-UI-01 | Styling | Should the Tailwind path be the default for the component kit? (decide with D4) | Pure CSS default; Tailwind one flag away | [07](./07-ui-components-and-styling.md) §11 | Phase 3 |
| OQ-UI-02 | Native components | Which components are required on native at 1.0? (data table web-only at first) | Core set: button, text field, dialog, popover, tabs, list | [07](./07-ui-components-and-styling.md) §11 | Phase 8 |
| OQ-THM-01 | Themes | Can custom theme packages ship their own font files in 1.0? | Only app-owned and system fonts in 1.0 | [19](./19-theming-and-configuration.md) §10 | Phase 10 |
| OQ-THM-02 | Themes | Is the contrast check a hard build failure or a warning in 1.0? | Accepted: hard failure at 4.5:1 for text and 3:1 for non-text (WCAG 1.4.3, 1.4.11); an override needs a reason and is logged | [19](./19-theming-and-configuration.md) §4, §10 | Phase 5 |
| OQ-THM-03 | Themes | Is the native theme table generated per window or shared? | Shared, with per-window overrides | [19](./19-theming-and-configuration.md) §10 | Phase 9 |
| OQ-CMP-01 | Presentation | Should Presentation mode use the Fullscreen API or stay in the viewer? (needs gesture and Escape path) | Fullscreen on user gesture with Escape exit | [17](./17-component-behavior.md) §9 | Phase 10 |
| OQ-CMP-02 | Canvas | Is the application role ever acceptable for canvas, or must every interactive canvas use the action list? | Action list required; application role opt-in | [17](./17-component-behavior.md) §9 | Phase 10 |
| OQ-CMP-03 | Carousel | Should the carousel auto-advance in 1.0? | Off by default | [17](./17-component-behavior.md) §9 | Phase 10 |
| OQ-CAT-01 | Catalog | Does the catalog ship a live WASM playground in 1.0 or only static docs? | Static docs in 1.0 | [21](./21-component-catalog.md) §6 | Phase 10 |
| OQ-CAT-02 | Catalog | Are preview images generated from examples or maintained by hand? | Generated from examples | [21](./21-component-catalog.md) §6 | Phase 10 |
| OQ-CAT-03 | Catalog | Does `Location` get a built-in map picker in 1.x? | Not in 1.0 | [21](./21-component-catalog.md) §6 | Post-1.0 |
| OQ-I18N-01 | Localization | Which formatter provides numbers, dates, and plural rules on native and SSR, where `Intl` may be missing? | ICU4X behind the opt-in feature `i18n-icu`; `Intl` on the web | [22](./22-providers-i18n-and-access.md) §8 | Phase 8–9 |
| OQ-I18N-02 | Localization | Is the Persian (Jalali) calendar part of core or an app-supplied formatter? | Accepted: a bundled Jalali calendar plug-in in 1.0, with Gregorian built in. Matches the Persian date picker in [25](./25-ui-components-catalog.md) | [22](./22-providers-i18n-and-access.md) §8 | Phase 5 |
| OQ-LAYOUT-01 | Layout | Should the sidebar open state persist across sessions? | Session-scoped by default; the app opts into persistence | [22](./22-providers-i18n-and-access.md) §8 | Phase 4 |
| OQ-FORM-01 | Forms | Does a server error `code` (for example `br-112`) map directly to an i18n key, or does the client keep a separate message catalog? | `code` is the stable translation key; `message` is the fallback text | [07](./07-ui-components-and-styling.md) §9.2 | Phase 5 |
| OQ-ICON-01 | Icons | Which icon source mode is the default: inline SVG, external directory, or generated in place? | Inline SVG at build time; external directory and generated modes opt-in | [07](./07-ui-components-and-styling.md) §10.2 | Phase 3 |
| OQ-DND-01 | Reordering | Is the order stored as an integer position or as a fractional index that avoids renumbering? | Accepted: fractional index (string key between neighbours), so a move writes one row and never renumbers. Chosen for offline and multi-device sync | [07](./07-ui-components-and-styling.md) §11.1 | Phase 5 |
| OQ-RTL-01 | RTL | Does the copy-in CLI class transform (physical to logical Tailwind classes) ship in 1.0, or do components use logical utilities only? | Logical utilities only in 1.0; the CLI transform is a 1.x option | [07](./07-ui-components-and-styling.md) §12.1 | Phase 3 |
| OQ-TIME-01 | Temporal | Which Rust date library backs the Temporal-style API, and is a browser polyfill needed for the web build? | Accepted: `jiff` (by BurntSushi, modelled on Temporal) as an opt-in feature `time-jiff` of `penoos-ui-i18n`, which D3 allows. Penoos-owned `PlainDate`, `PlainDateTime`, and `ZonedDateTime` wrap it, so the public types do not leak the crate. Without the feature, only ISO 8601 parsing and formatting are available. No JS Temporal polyfill is bundled: the web build formats with `Intl` and does arithmetic in Rust. Phase 5 verifies wasm size, tzdb handling, and license compatibility | [07](./07-ui-components-and-styling.md) §12.4 | Phase 5 |
| OQ-CAT-04 | Catalog priorities | Do the 16 proposed components keep the priorities in [25](./25-ui-components-catalog.md), or move to a later phase? | Keep the proposed priorities; P1 and P2 items land in Phase 16 | [25](./25-ui-components-catalog.md) | Phase 16 |
| OQ-UIX-01 | Directives and composables | Which Quasar release is the reference for names and options? | Quasar 2.36.0 for the name check; pin the release at the start of Phase 5 | [27](./27-ui-directives-and-composables.md) | Phase 5 |
| OQ-UIX-02 | Gestures | Do gesture thresholds and defaults come from the design tokens, or from each directive? | Each directive, with defaults from tokens | [27](./27-ui-directives-and-composables.md) | Phase 5 |
| OQ-UIX-03 | Morph | Is `use:morph` in core, or a separate animation crate? | Separate animation-only crate with no runtime dependency on core | [27](./27-ui-directives-and-composables.md) | Phase 5 |
| OQ-UIX-04 | Realtime | Does `useWebSocket` reconnect by default, or only when the app opts in? | Opt-in with a default backoff | [27](./27-ui-directives-and-composables.md) | Phase 4 |
| OQ-UIX-05 | Infinite scroll | Is the scroll-fire directive safe to use for infinite scroll, or is Intersection Observer the only supported path? | Intersection Observer is the path; scroll-fire is for thresholds | [27](./27-ui-directives-and-composables.md) | Phase 5 |
| OQ-EDT-01 | Rich Editor | Which `QEditor` features are in 1.0 (for example, fonts, tables, images, source view)? | Blocks, marks, lists, links, images, and code block in 1.0; tables and source view post-1.0 | [28](./28-rich-editor-and-onscreen-keyboard.md) | Phase 5 |
| OQ-EDT-02 | Rich Editor | Does the document model use a Rust crate, or a Penoos-owned tree? | Penoos-owned tree; no runtime dependency (D3) | [28](./28-rich-editor-and-onscreen-keyboard.md) | Phase 5 |
| OQ-EDT-03 | Rich Editor | Does the sanitizer use a maintained crate or only Penoos code? | Evaluate one crate against the corpus; ship only if it passes all cases | [28](./28-rich-editor-and-onscreen-keyboard.md) | Phase 10 |
| OQ-EDT-04 | Rich Editor | Which export formats are first-class? | JSON and HTML in 1.0; Markdown import and export in 1.x | [28](./28-rich-editor-and-onscreen-keyboard.md) | Phase 5 |
| OQ-EDT-05 | Rich Editor | Is real-time collaboration in the roadmap for 1.x? | Not in 1.x; the schema keeps block IDs for later | [28](./28-rich-editor-and-onscreen-keyboard.md) | Post-1.0 |
| OQ-KBD-01 | Onscreen keyboard | Drawn keyboard, system keyboard, or both by default? | System keyboard by default; drawn keyboard for kiosk and TV | [28](./28-rich-editor-and-onscreen-keyboard.md) | Phase 16 |
| OQ-KBD-02 | Onscreen keyboard | Which language packs ship in the first release? | English, Persian, Arabic, and one CJK pack as the reference set | [28](./28-rich-editor-and-onscreen-keyboard.md) | Phase 16 |
| OQ-KBD-03 | Onscreen keyboard | Is IME a plugin contract in 1.0 or after 1.0? | After 1.0; 1.0 supports the system IME only | [28](./28-rich-editor-and-onscreen-keyboard.md) | Phase 16 |

### Epic 6 — Tooling, CLI, and devtools

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-TOOL-01 | Hot reload | Is module-swap logic hot reload feasible? (spike in phase 2) | Closed. Feasible for logic modules with state at host-owned addresses (`examples/module-swap-spike`). Full reload fallback stays for layout changes and component boundaries | [08](./08-tooling-cli-devtools.md) §8 | Phase 2 (done) |
| OQ-TOOL-02 | CLI | Use `clap` or a custom parser? (scope of D3) | Decide with D3; clap in tooling allowed | [08](./08-tooling-cli-devtools.md) §8 | Phase 0 |
| OQ-LINT-01 | Format | Does `penoos fmt` format `view!` bodies with its own formatter, or with a macro-aware rustfmt plugin? | Own template formatter; rustfmt skips macro bodies | [08](./08-tooling-cli-devtools.md) §8 | Phase 6 |
| OQ-LINT-02 | Lint | Do lint and format ship as a language server in 1.0, or only as CLI commands? | CLI in 1.0; language server in 1.x | [08](./08-tooling-cli-devtools.md) §8 | Phase 6 |
| OQ-DEP-01 | Deploy | Does the server binary ship as a 1.0 target, or only the static bundle and a container image? | Static bundle and container image in 1.0; server binary in 1.x | [24](./24-build-package-deploy-and-cicd.md) §9 | Phase 10 |
| OQ-DEP-02 | Deploy | Helm chart as the supported packaging format, or plain manifests generated by the CLI? | Plain manifests from `penoos deploy --dry-run`; Helm optional | [24](./24-build-package-deploy-and-cicd.md) §9 | Phase 10 |

### Epic 7 — Extensibility, testing, and docs

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-EXT-01 | Plugins | Plugin sandboxing beyond declared permissions | Out of 1.0 (P2) | [09](./09-extensibility-testing-docs.md) §5 | Phase 9 |
| OQ-EXT-02 | Plugins | Can plugins be written in languages other than Rust? | Out of scope for 1.0 | [09](./09-extensibility-testing-docs.md) §5 | Post-1.0 |
| OQ-MOD-01 | Modules | Do modules share one wasm instance and reactive arena with the shell, or run as separate instances with a message ABI? | Separate instances; shared runtime through the ABI | [23](./23-modules-and-micro-frontends.md) §12 | Phase 4 |
| OQ-MOD-02 | Modules | Are module manifests signed in 1.0 for first-party modules, or only for third-party modules? | Accepted: sign all modules in 1.0, first-party included (A08 integrity) | [23](./23-modules-and-micro-frontends.md) §12 | Phase 10 |
| OQ-MOD-03 | Modules | Do slot regions accept modules from a registry at run time, or only from the shell config? | Shell config only in 1.0 | [23](./23-modules-and-micro-frontends.md) §12 | Phase 4 |
| OQ-TEST-01 | Testing | Which JS test runner and E2E tool do the generated glue and examples use? | Playwright for E2E, Vitest for JS unit tests (Cypress as alternative) | [09](./09-extensibility-testing-docs.md) §5 | Phase 3 |

### Epic 8 — PDF subsystem

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-PDF-01 | Forms | Do XFA forms get a read-only fallback in 1.x? | Read-only fallback in 1.x | [13](./13-pdf-subsystem.md) §13 | Phase 12 |
| OQ-PDF-02 | Signing | Where are signing keys stored on desktop Linux without a keyring? (PKCS#11 only in 1.0) | PKCS#11 only in 1.0 | [13](./13-pdf-subsystem.md) §13 | Phase 11 |
| OQ-PDF-03 | Fonts | Which licence-clear font data provides standard-14 glyph outlines (Helvetica, Times, Courier, Symbol, ZapfDingbats)? | Optional separate crate, after a licence review; not bundled in core | [13](./13-pdf-subsystem.md) §14 (KL-PDF-22) | Phase 11 |
| OQ-PDF-04 | Signing | Which CMS and X.509 verifier is used for signature verification? | Pure-Rust verifier behind a feature flag, after a dependency review with cargo deny | [13](./13-pdf-subsystem.md) §14 (KL-PDF-16) | Phase 11 |

### Epic 9 — 3D renderer

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-3D-01 | glTF | Scope of glTF extensions in 1.0 beyond the list in §5 | Keep the §5 list; add on demand | [14](./14-model-3d-renderer.md) §15 | Phase 8 |
| OQ-3D-02 | GPU device layer | `wgpu` or own WebGL2 and WebGPU bindings | `wgpu`, after a bundle-size spike; record as ADR-005 | [30](./30-3d-feature-plan.md) §5.1, §8.3, §12 | Phase 12 (stage A) |
| OQ-3D-03 | Physics | Physics engine | `rapier3d` behind `penoos-ui-3d-physics` with a license check | [30](./30-3d-feature-plan.md) §4.10, §12 | Phase 13 (stage C) |
| OQ-3D-04 | glTF | Parser: `gltf` crate or our own parser | `gltf` crate for parsing, with our own validation and limits | [30](./30-3d-feature-plan.md) §12 | Phase 12 (stage B) |
| OQ-3D-05 | Audio | Audio backend on web and native | Web Audio through `penoos-ui-web-api`; `cpal` for native output (stage E) | [30](./30-3d-feature-plan.md) §4.11, §12 | Phase 13 (stage C) |
| OQ-3D-06 | XR | Native XR scope | Defer to stage E: OpenXR first, then ARKit and ARCore | [30](./30-3d-feature-plan.md) §4.15, §12 | Phase 14 |
| OQ-3D-07 | Text geometry | Font parser for text geometry | Extract a shared `penoos-font` crate from `penoos-ui-pdf-core` | [30](./30-3d-feature-plan.md) §4.3, §12 | Phase 14 |
| OQ-3D-08 | Roadmap | Fit of the 3D stages into phases 12 to 14 | Add a 3D track and revise the phase lengths | [30](./30-3d-feature-plan.md) §7, §8, §12; [10](./10-roadmap.md) | Before stage B |
| OQ-3D-09 | Logging | Event API and sinks for 3D | `tracing` in pure crates; sinks in `penoos-ui-3d-debug` | [30](./30-3d-feature-plan.md) §4.16, §12 | Phase 12 (stage A) |
| OQ-3D-10 | Scope | Meaning of "speculation" in the feature request | Read as specular and reflection features; confirm with the owner | [30](./30-3d-feature-plan.md) §12 | Before stage C |

### Epic 10 — Local AI, speech, and extended web APIs

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-AI-01 | Local AI | Single runtime or pluggable runtime trait? (see R13) | Trait plus candle default | [12](./12-web-apis-extended.md) §14, R13 | Phase 9 |
| OQ-AI-02 | Speech | Which speech features ship in 1.0 on desktop, where no native engine is standard? | TTS and ASR on web and Android and iOS; desktop later | [12](./12-web-apis-extended.md) §14 | Phase 9 |

### Epic 11 — Quality, security, accessibility, and energy

| ID | Feature | Question | Default or leaning | Source | Decide by |
|----|---------|----------|--------------------|--------|-----------|
| OQ-QA-01 | Security | OWASP Top 10:2025 wording was written from memory and must be re-checked at each RC | Verified 2026-11-29 against the official OWASP Top 10:2025 list (A01 to A10 match doc 15); re-check at each RC | [15](./15-quality-security-accessibility.md) §9 | Each RC |
| OQ-A11Y-01 | Accessibility | Which WCAG criteria depend on the app (content writing) and how are they documented? | Framework documents what it provides and what the app must do | [15](./15-quality-security-accessibility.md) §9 | Phase 10 |
| OQ-ACL-01 | Authorization | What is the UI for a pending async access check? | Disabled with `aria-busy="true"`; the app can choose to hide it | [22](./22-providers-i18n-and-access.md) §8 | Phase 4 |
| OQ-ACL-02 | Authorization | Do the client and server use the same compiled sync rules, or are server checks generated? | Same code in a shared crate; async rules on the server only | [22](./22-providers-i18n-and-access.md) §8 | Phase 4 |

## 4. Summary

| Epic | Decisions and R-items | Open questions |
|------|-----------------------|----------------|
| 1 Core, reactivity, router | R1, R2, R10 | 0 |
| 2 Platform and web APIs | D3 | 0 |
| 3 Rendering, displays, hosts | D2 | 0 |
| 4 Rendering modes and server | R4 | 0 |
| 5 UI kit, theming, components | D4 | 0 |
| 6 Tooling and devtools | R8, R11 | 0 |
| 7 Extensibility, testing, docs | R5, R12 | 0 |
| 8 PDF subsystem | R14 | 0 |
| 9 3D renderer | — | 9 |
| 10 Local AI, speech, web APIs | R13 | 0 |
| 11 Quality, security, a11y, energy | R6, R9, R15 | 0 |
| Process | D1, R3, R7 | — |

Total: 4 decisions, 15 recommendations, 86 open questions registered, 77 accepted, 9 still open (OQ-3D-02 to OQ-3D-10, see [30](./30-3d-feature-plan.md) §12). The owner accepted all four decisions D1 to D4 on 2026-11-29.

## 5. Change log for this document

- 0.17.0 (2026-12-02): OQ-3D-02 to OQ-3D-10 added to Epic 9 for the 3D feature plan ([30](./30-3d-feature-plan.md)): GPU device layer, physics engine, glTF parser, audio backend, native XR, text font parser, roadmap fit, logging, and the reading of "speculation". Each has a recommended default. Nothing is accepted yet.
- 0.15.0 (2026-11-29): OQ-TOOL-01 (module-swap hot reload) closed by the phase 2 spike in `examples/module-swap-spike`. Feasible for logic modules whose state lives at host-owned addresses; full reload stays the fallback. Doc 08 is v0.4.0 and doc 10 is v0.18.0.
- 0.14.0 (2026-11-29): ADR-001 to ADR-004 added under [adr/](./adr/) for D1 to D4. Each D-row now links its ADR. Status is Accepted.
- 0.13.0 (2026-11-29): The owner accepted D1 (fine-grained signals, Option A), D3 (mixed dependency policy, Option C), and D4 (tokens with pure CSS and Tailwind paths, copy-in components, Option C). All four decisions are now Accepted. Doc 11 is v0.4.0.
- 0.12.0 (2026-11-29): The owner accepted D2 (phased hybrid native strategy). D2 status is now Accepted. 77 of 77 questions accepted.
- 0.11.0 (2026-11-29): Tech lead decisions for the last two open questions. OQ-WEB-01: concrete typed handles plus one sealed `Element` marker trait; not blocked by D2 or D4. OQ-TIME-01: `jiff` as opt-in feature `time-jiff`, with Penoos-owned wrapper types and no bundled JS Temporal polyfill. 77 of 77 accepted, 0 open. D1 to D4 unchanged.
- 0.10.0 (2026-11-29): The owner asked to accept and close every open question that has a professional recommendation in its default. 75 of 77 are Accepted. The six former Leaning items (OQ-CORE-04, OQ-WEB-03, OQ-THM-02, OQ-I18N-02, OQ-DND-01, OQ-MOD-02) are Accepted. Two stay Open because the default is not a recommendation yet: OQ-WEB-01 (depends on D2 and D4) and OQ-TIME-01 (no Rust date library chosen; a spike picks it). D1 to D4 keep their status (Open, recommended).
- 0.9.0 (2026-11-29): Recommendations for the open questions, reviewed by the architect. The owner did not answer the confirmation form, so six defaults are recorded as Leaning, not Accepted: OQ-CORE-04 (platform keystore), OQ-WEB-03 (client cookies only, server-set session cookies), OQ-THM-02 (contrast hard failure at 4.5:1 and 3:1), OQ-I18N-02 (bundled Jalali calendar in 1.0, which resolves a mismatch with docs 16 and 25), OQ-DND-01 (fractional index), and OQ-MOD-02 (sign all modules in 1.0). OQ-QA-01 is verified against the official OWASP list. Status counts are unchanged: 55 open, 22 accepted. The six Leaning items need the owner's confirmation. Source docs 05, 07, 12, 15, 19, 22, 23, and 25 are aligned to the leanings.
- 0.8.1 (2026-11-29): Verification pass. OQ-API-01 names the `web-features` npm package (Baseline data, version 3.48.0 used for the check). OQ-UIX-01 names Quasar 2.36.0 as the name-check reference, and its *(verify)* wording is removed. Docs 26 (v0.2.1) and 27 (v0.2.1) carry the corrections. Open question count is unchanged (55).
- 0.8.0 (2026-11-29): The owner accepted the recommended answers for 22 open questions: OQ-API-01 to OQ-API-08 (doc 26), OQ-CAT-04 (doc 25), OQ-UIX-01 to OQ-UIX-05 (doc 27), and OQ-EDT-01 to OQ-EDT-05 and OQ-KBD-01 to OQ-KBD-03 (doc 28). Status is Accepted. OQ-UIX-03 wording is clarified (separate animation-only crate). Open questions: 55 (Epic 2 has 3, Epic 5 has 19). Decisions D1 to D4 and recommendations R1 to R15 are unchanged.
- 0.7.0 (2026-11-29): OQ-API-01 to OQ-API-08 added to Epic 2 for the browser API catalog (doc 26). OQ-UIX-01 to OQ-UIX-05 added to Epic 5 for directives and composables (doc 27). OQ-EDT-01 to OQ-EDT-05 and OQ-KBD-01 to OQ-KBD-03 added to Epic 5 for the Rich Editor and onscreen keyboard (doc 28). OQ-CAT-04 added to Epic 5 for the priorities of the 16 proposed catalog components (doc 25 0.2.0). Total open questions 77. Decisions D1 to D4 and recommendations R1 to R15 are unchanged.
- 0.6.0 (2026-11-28): OQ-LINT-01 and OQ-LINT-02 added for the view formatter and the lint language server (Epic 6). Total open questions 55.
- 0.5.0 (2026-11-28): OQ-MOD-01 to OQ-MOD-03 added for module instances, signing, and registry slots (Epic 7). OQ-TEST-01 added for the JS test runner and E2E tool (Epic 7). OQ-DEP-01 and OQ-DEP-02 added for the server target and packaging format (Epic 6). Total open questions 53.
- 0.4.0 (2026-11-28): OQ-FORM-01, OQ-ICON-01, OQ-DND-01, OQ-RTL-01, and OQ-TIME-01 added for forms, icons, reordering, RTL, and Temporal. Total open questions 47.
- 0.3.0 (2026-11-28): OQ-I18N-01 and OQ-I18N-02 added for formatting and the Jalali calendar. OQ-LAYOUT-01 added for sidebar persistence. OQ-ACL-01 and OQ-ACL-02 added for pending access checks and shared rules. Total open questions 42.
- 0.2.0 (2026-11-28): OQ-CORE-03 to OQ-CORE-05 added for recoverable state, encrypted persisted secrets, and native directive capabilities. Epic 1 references moved from 05 §9 to §12. Total open questions 37.
- 0.1.0 (2026-11-28): first register, merging D1–D4, R1–R15, and all open items from the draft set. Items from [18](./18-rendering-and-displays.md), [19](./19-theming-and-configuration.md), and [21](./21-component-catalog.md) are added.
