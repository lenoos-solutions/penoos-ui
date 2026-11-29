# Architecture Drafts — Changelog

All notable changes to the architecture drafts in this directory are recorded here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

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
