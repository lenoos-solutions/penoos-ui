# 11 — Recommendations and Open Decisions

| Field        | Value      |
|--------------|------------|
| Version      | 0.4.0      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

This document has two parts:

1. **Best-practice recommendations** that we propose to adopt now. They are low-controversy and do not change the architecture.
2. **Four decisions (D1 to D4)**. Each has options, trade-offs, and a recommended option. The owner accepted all four on 2026-11-29: D1 Option A, D2 phased hybrid, D3 Option C, and D4 Option C. Other drafts reference these IDs.

## 1. Best-practice recommendations

| ID   | Recommendation                                                                                              | Why                                                              |
|------|-------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------|
| R1   | Keep `penoos-ui-reactive` free of third-party dependencies and `std`-only where possible.                      | Smallest surface, easiest to audit, fastest to compile.           |
| R2   | Put every platform capability behind a trait and ship a fake implementation for tests.                      | Makes tests fast and backends replaceable.                        |
| R3   | Enforce layer dependencies in CI with a script and `cargo deny`, not by convention.                          | Architecture erodes without automated rules.                      |
| R4   | Escape by default in SSR and validate on both client and server with one schema.                            | Prevents XSS and keeps validation rules in one place.             |
| R5   | Make every example a workspace member that builds and has an e2e test.                                       | Examples are the most-read documentation and must not rot.        |
| R6   | Measure before optimizing: keep a js-framework-benchmark style suite and a bundle-size budget in CI from phase 1. | Performance is a stated goal; regressions must be visible early. |
| R7   | Use Conventional Commits and per-crate changelogs; run `cargo-semver-checks` before every release.          | Predictable releases for users who depend on several crates.      |
| R8   | Keep generated code (copy-in component output, service worker, Xcode and Android templates) reproducible and checked by golden tests. | Users can trust generated files and diff them.                    |
| R9   | Make accessibility a gate, not a later task: keyboard and role checks run on every interactive component. | Retrofitting accessibility is expensive.                          |
| R10  | Add `#![forbid(unsafe_code)]` to all crates that do not need `unsafe`, and document each `unsafe` block that remains (for FFI backends). | Limits risk to the few places that need it.                       |
| R11  | Treat the CLI's file writes as a safety boundary: diff before overwrite, checksum tracking, never write outside the project. | Prevents data loss in user projects.                              |
| R12  | Write an ADR for every decision in this draft set once accepted, and link it from the affected documents. | Keeps the reasoning traceable.                                    |
| R13  | Put the local AI runtime behind an `InferenceBackend` trait. Default to candle (pure Rust, smaller dependency graph) and offer ONNX Runtime as an opt-in feature. Confirm in the phase 9 spike. | Matches the lowest-dependency goal; keeps model support open.     |
| R14  | Treat PDF input as hostile: parse in a worker with memory and time limits, run no embedded scripts, make no network requests from documents by default, and verify signatures only with audited crates. | PDF is a common attack vector; defaults must be safe without user action. |
| R15  | Budget energy and frame cost per feature: pause off-screen or hidden animation and 3D rendering, honour `prefers-reduced-motion`, and report energy in benchmarks. | Keeps the green-energy and performance principles measurable.      |

## 2. Open decisions

### D1 — Reactive model: fine-grained signals or virtual DOM

| Option | Description                                                                                 | Pros                                                                                 | Cons                                                                                  |
|--------|---------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------|
| A      | Fine-grained signals with a view template and bindings (Leptos-style)                       | Very fast updates; no diffing on the hot path; small wasm; natural for Rust ownership | Less familiar to React developers; signal rules (ownership, `move`) need good docs    |
| B      | Virtual DOM with component re-render and diffing (React and Vue style)                      | Familiar to most frontend developers; easy mental model; large ecosystem of patterns | Higher update cost; larger wasm; diffing overhead; harder to make native backends fast |
| C      | Hybrid: signals for state, VDOM for rendering                                               | Familiar API with reasonable performance                                             | Two models to maintain; harder to explain; more code in core                          |

**Status: Accepted by the owner on 2026-11-29.** **Recommendation: Option A, fine-grained signals.** The goals (G1, G13) and the native-backend requirement favor fine-grained updates. Option B is more familiar, so we mitigate with a short "coming from React or Vue" guide and an API that looks familiar where it does not cost performance.

### D2 — Native rendering strategy

| Option | Description                                                                          | Pros                                                                          | Cons                                                                                      |
|--------|--------------------------------------------------------------------------------------|-------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------|
| A      | Native widgets per platform (GTK, Android Views, UIKit) through a backend per target | Native look, accessibility, performance                                       | Four widget mappings to maintain; large surface; slowest to reach parity                  |
| B      | System webview on desktop and mobile, reusing the web backend                       | Fastest coverage; one renderer; shares web code and styling                   | Not truly native look; app-store review scrutiny on iOS for webview-only apps; web-quality limits |
| C      | Own GPU renderer (drawn UI) with a text and layout engine                           | Identical behavior everywhere; full control                                   | Very large effort; accessibility must be built from scratch; big dependencies            |

**Status: Accepted by the owner on 2026-11-29.**

**Recommendation: phased hybrid.** Start with **B** (webview) for desktop and mobile to reach users quickly, keep GTK as **A** (native widgets, since GTK is Linux-first and well supported), and evaluate **C** only after 1.0 with a spike. The `Renderer` trait (see [02](./02-architecture-overview.md) §6) makes this reversible.

### D3 — Dependency policy for core and integrations

| Option | Description                                                                                  | Pros                                                                              | Cons                                                                                      |
|--------|----------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------|
| A      | Strict: core has zero dependencies; only `wasm-bindgen` and `web-sys` on web; everything else is hand-written | Smallest footprint; full control; fastest compile                                  | More code to write and maintain; hand-written JSON and CLI parsing must be correct and fast |
| B      | Pragmatic: well-known crates (`serde`, `syn`, `clap`, `tokio`) allowed as optional features, with a dependency budget per crate | Less code to maintain; ecosystem compatibility                                    | Larger dependency graph; risk of transitive bloat                                          |
| C      | Mixed: zero dependency for runtime crates (reactive, runtime, web-api, JSON core, validation); well-known crates allowed in build-time and tooling crates and as opt-in runtime features | Runtime stays lean; tooling stays productive; clear rule that is easy to check | Two rules to explain; needs CI enforcement                                                |

**Status: Accepted by the owner on 2026-11-29.** **Recommendation: Option C.** It matches "lowest dependency" for what ships to users (runtime and the default feature set), and allows mature tools (`syn`, `quote`, `clap` if chosen) where they pay off in build-time code. The dependency budget is enforced by `cargo deny` and a per-crate allowlist. Serde is an opt-in feature for JSON and server functions.

### D4 — Styling strategy and component delivery

| Option | Description                                                                                             | Pros                                                                  | Cons                                                                                |
|--------|---------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------|-------------------------------------------------------------------------------------|
| A      | Tailwind only (components use utility classes; Tailwind CLI required)                                    | Fast styling; matches rust-ui's model; large community knowledge      | Build dependency; weaker for native; harder for teams that avoid utility CSS         |
| B      | Pure CSS only (tokens and component CSS files; no build tool beyond the CLI)                              | Lowest dependency; works everywhere including native-to-web hybrid     | Requires writing more CSS; less community reuse                                       |
| C      | Tokens as the contract, with both a pure CSS path and a Tailwind path, and copy-in components for both   | Flexibility; works for all teams; native uses tokens too              | Two paths to test; visual parity must be maintained                                   |

**Status: Accepted by the owner on 2026-11-29.** **Recommendation: Option C**, with copy-in delivery as the default (as in rust-ui), and pure CSS as the default path for new projects so that Node is never required. Tailwind is one flag away. This keeps the "lowest dependency" goal while meeting teams that already use Tailwind.

## 3. Decision process

1. Review the draft set and comment on each D-item in a single review session.
2. Record the outcome per decision as an ADR (`docs/architecture/drafts/adr/ADR-00N-*.md`), with status `Accepted` or `Rejected`, and the reason.
3. Update the affected drafts to the next MAJOR version and add a changelog entry.
4. Only then start the matching roadmap phase work (see [10-roadmap.md](./10-roadmap.md)).

## 4. Summary of the proposal

- **Architecture**: layered core (reactive, runtime, platform traits), platform APIs (typed web and JSON and validation), framework (view, router, SSR, SSG, PWA, server functions), UI kit (copy-in registry), and tooling (CLI, dev server, hot reload).
- **Feature set**: CSR, SSR, SSG, hydration, PWA, GTK, desktop, Android, and iOS, with responsive form-factor support and Tailwind or pure CSS styling.
- **Roadmap**: ten phases for 1.0, with a web product first and native targets after the platform traits are stable. Phases 11 to 14 form the 1.x feature train (PDF, 3D, extended web APIs, speech, and local AI).
- **Decisions**: D1 reactive model (accepted: fine-grained), D2 native strategy (accepted: phased webview first, GTK native), D3 dependency policy (accepted: mixed rule), D4 styling (accepted: tokens with both paths and copy-in components). The local AI runtime is a recommendation (R13), not a fifth decision, to stay within the 3 to 4 decision limit.
