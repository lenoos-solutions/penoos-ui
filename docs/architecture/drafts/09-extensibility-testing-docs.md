# 09 — Extensibility, Testing and Documentation

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. Extensibility

### 1.1 Principles

- Extension points are traits or manifests with a stable, documented contract.
- A plugin cannot break the core by panicking at load time. Load errors are isolated and reported.
- Plugins declare the framework version range they support. The CLI refuses incompatible plugins with a clear message.
- Plugins are opt-in. Nothing is loaded by default unless the project lists it in `penoos.toml`.

### 1.2 Plugin kinds

| Kind          | Contract                                                        | Example                                  |
|---------------|-----------------------------------------------------------------|------------------------------------------|
| CLI command   | Subcommand name, args schema, run function                      | `penoos deploy vercel`                   |
| Build hook    | `before_build`, `after_wasm`, `after_build`, `after_ssg` callbacks | Sitemap, image optimization, license report |
| Macro         | Procedural macro crate registered in the plugin manifest        | `#[api_client]` generating typed calls   |
| Component     | Registry source (copy-in) or crate                              | Company design-system kit                 |
| Renderer      | Implements platform traits (`Renderer`, `Clock`, etc.)          | Canvas renderer, test renderer           |
| Middleware    | Request and response hooks for SSR and server functions         | Auth, compression, tracing               |
| Validation rule | `Rule` trait implementation                                   | Iranian national ID, IBAN                 |
| Storage       | `KeyValueStore` implementation                                  | Encrypted local storage                  |
| Devtools panel | Panel contract for the devtools host                           | Feature flags panel                      |

### 1.3 Plugin manifest

```toml
# penoos-plugin.toml (illustrative)
[plugin]
name = "penoos-sitemap"
version = "0.1.0"
kind = ["build-hook", "cli"]
compatible = ">=0.1, <0.2"

[permissions]
filesystem = ["dist/"]      # read and write only inside these paths
network = false
```

- Permissions are declared and shown to the user on install. The CLI enforces filesystem scope for build hooks where the host can do so (for example through an explicit path API), and documents where it cannot.
- Plugins are discovered from `penoos.toml` (`[plugins]` table) and the `penoos-plugin-*` naming convention on `PATH`.

### 1.4 Plugin API crate

`penoos-plugin-api` provides traits, the manifest schema, and a context object with: project config (read-only), logger, build artifacts, and an output writer. It has no dependencies beyond core. Plugin authors depend only on this crate and the framework's public crates.

### 1.5 Versioning of extension points

- Extension traits are versioned with the framework. A breaking change to a trait is a MAJOR release with a migration guide.
- Deprecated extension points keep working for one MINOR cycle, with a compile-time or CLI warning.

## 2. Testing strategy

### 2.1 Test pyramid

| Layer              | Share (target) | Tools                                                  | Scope                                                      |
|--------------------|----------------|--------------------------------------------------------|------------------------------------------------------------|
| Unit               | 60%            | `cargo test`, property tests (`proptest`-style, dev only) | Reactive algorithm, JSON, validation, URL, router matching  |
| Integration        | 20%            | `cargo test` in `tests/`, fake platform                | Router with loaders, SSR output, hot-reload patch protocol  |
| Browser / DOM      | 10%            | `wasm-bindgen-test`, headless Chrome and Firefox       | DOM bindings, events, storage, fetch, WebSocket            |
| End-to-end         | 5%             | Playwright on built examples                            | Each example app, PWA offline, hydration                   |
| Native             | 5%             | Backend contract tests, host or emulator runs           | GTK, desktop, Android, iOS                                 |

Dev-only test dependencies are allowed. Runtime dependencies stay minimal (see the dependency budget in [01-vision-and-scope.md](./01-vision-and-scope.md)).

### 2.2 Required test types per crate

| Crate kind      | Required tests                                                                       |
|-----------------|--------------------------------------------------------------------------------------|
| Core            | Propagation correctness, no glitches, disposal, cycle detection                     |
| Platform API    | Browser tests for each module; contract tests for storage implementations           |
| Macros          | `trybuild` compile-fail tests with stable messages; expansion snapshots             |
| Router          | Match table, guard and loader flows, race tests                                     |
| SSR and SSG     | Snapshot tests, escaping tests, hydration round-trip tests                          |
| Components      | Render test, keyboard test, a11y check, snapshot in light and dark, RTL             |
| CLI             | Golden project trees, exit-code tests, `--json` schema tests                        |
| Hot reload      | Diff fixtures, protocol tests, end-to-end edit test                                 |

### 2.3 Quality gates in CI

| Gate                         | Rule                                                                       |
|------------------------------|----------------------------------------------------------------------------|
| Format and lint              | `cargo fmt --check`, `cargo clippy -D warnings`                            |
| Tests                        | All unit and integration tests pass on Linux; browser tests on Chrome and Firefox |
| Feature matrix               | Each feature combination in the table in [03](./03-workspace-and-scaffold.md) §3 builds |
| Dependency rules             | Script fails on a layer violation (see [02](./02-architecture-overview.md) §5) |
| Licenses and advisories      | `cargo deny check`                                                         |
| Public API                   | `cargo-semver-checks` on each crate                                        |
| Docs                         | Missing docs on public items fail the build; doc tests run                |
| Bundle size                  | Hello-world wasm budget checked; growth above 5 percent needs a justification |
| Performance                  | Benchmark regression above 10 percent blocks merge (nightly for full suite) |
| Examples                     | Every example builds and its e2e test passes                              |
| Accessibility                | `penoos-a11y-check` rules pass on every component and example; axe-core run in browser tests; zero critical violations. Manual screen-reader script per component (see [17](./17-component-behavior.md) §8) |
| Security (OWASP)             | Security test suite covers all OWASP Top 10 categories; no open high-severity finding; SSR escaping and CSP tests pass (see [15](./15-quality-security-accessibility.md) §3) |
| Benchmarks and profiling     | Benchmark suite runs; regression above 10 percent blocks merge; per-release budgets for first paint, INP, memory, and frame time are recorded (see [15](./15-quality-security-accessibility.md) §4) |
| Energy                       | Idle and hidden-tab tests show no timers or frames running; animation budget under reduced motion is tested (see [15](./15-quality-security-accessibility.md) §5) |
| Safety                       | Consent tests for sensors, AI models, and media; error paths tested for fail-closed behavior (see [15](./15-quality-security-accessibility.md) §6) |
| PDF and 3D conformance       | PDF corpus tests and 3D loader fixtures pass for the supported feature set (see [13](./13-pdf-subsystem.md) §11 and [14](./14-model-3d-renderer.md) §13) |

Coverage is measured, not targeted. Target is to keep core crates above 85 percent line coverage, with reviews for uncovered critical paths.

## 3. Documentation standards

### 3.1 Documentation set

| Type              | Location                 | Content                                                   |
|-------------------|--------------------------|-----------------------------------------------------------|
| Getting started   | `docs/guides/getting-started` | Install, create app, run, build                       |
| Concepts          | `docs/guides/concepts`   | Signals, components, views, routing, server functions     |
| Rendering guides  | `docs/guides/rendering`  | CSR, SSR, SSG, PWA, native — one guide each               |
| Component docs    | Each component `README.md` and the site                  | Usage, props, a11y, examples                              |
| API reference     | rustdoc, published per version                            | Every public item                                         |
| Cookbook          | `docs/guides/cookbook`   | Forms, auth, uploads, realtime, offline, i18n             |
| Migration guides  | `docs/guides/migration`  | Between MAJOR versions and from other frameworks          |
| Architecture      | `docs/architecture`      | Design, decisions (ADRs), this draft set                  |
| Contributing      | `CONTRIBUTING.md`        | Setup, test commands, commit style, review rules          |

### 3.2 Writing rules

- Each guide starts with a goal and prerequisites, then a runnable example, then variations and troubleshooting.
- Every code sample in the guides is compiled in CI (doc tests or example crates). Samples are never copied from unbuilt code.
- Each rendering mode has a "what changes in my code" table comparing it with CSR.
- Terms are defined once in a glossary (signal, memo, owner, hydration, template, backend).

### 3.3 Examples as documentation

Examples are the first place users look. The repository ships at least:

| Example                  | Shows                                                      |
|--------------------------|------------------------------------------------------------|
| `counter-csr`            | Signals, events, view macro                                |
| `todo-ssr-hydrate`       | SSR, hydration, server functions, forms                    |
| `blog-ssg`               | Static generation with dynamic routes                      |
| `pwa-offline`            | Manifest, service worker, offline data                     |
| `realtime-websocket`     | WebSocket with reconnect and typed messages                |
| `webrtc-call`            | Data channel and signalling                                |
| `responsive-dashboard`   | Breakpoints, form factor, tokens, themes                   |
| `native-gtk-hello`       | GTK backend                                                |
| `native-android-hello`   | Android backend                                            |
| `native-ios-hello`       | iOS backend                                                |

### 3.4 Docs quality checks

- Link checker runs on all Markdown files.
- Spelling check on prose (dictionary includes project terms).
- Example build check as in §2.3.
- Each public crate README has the same sections: purpose, features, example, status.

## 4. Support and governance

- Semantic versioning per crate, with a workspace release that pins compatible versions.
- Deprecation policy: one MINOR release with warnings, then removal in the next MAJOR.
- Security: a private disclosure channel and a documented response target in `SECURITY.md`.
- Licenses: dual license is decided by the project owner, not in this draft. Dependencies must have licenses compatible with the chosen license (enforced by `cargo deny`).

## 5. Open items

Register IDs: OQ-EXT-01 and OQ-EXT-02 in [20](./20-decisions-and-open-questions.md).

- Plugin sandboxing beyond declared permissions (P2, probably out of 1.0).
- Whether plugins can be written in languages other than Rust (out of scope for 1.0).
