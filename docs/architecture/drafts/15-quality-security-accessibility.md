# 15 — Quality Principles: Accessibility, Security, Performance, Energy, and Safety

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

Accessibility, security, performance, energy efficiency, and safety are critical principles of Penoos UI. They are not optional features, and each one has measurable gates that block a release. This document sets the targets, the test strategy, and the checks. The rules apply to every module in documents 04, 12, 13, and 14.

## 1. Principles and gates

| Principle       | Non-negotiable rule                                                                                 | Gate                                                       |
|-----------------|-----------------------------------------------------------------------------------------------------|------------------------------------------------------------|
| Accessibility   | Conform to WCAG 2.2 Level AA for all framework components, viewers, and reference examples. AAA criteria where feasible and documented. | Automated and manual a11y tests pass; zero open critical or serious issues. |
| Security        | No known OWASP Top 10 (2025) category left untested. Secure defaults for every API.                 | Security test suite passes; no open high or critical findings. |
| Performance     | Budgets are enforced, not advisory. Regressions block merge.                                        | Benchmark and size budgets pass in CI.                     |
| Energy          | Idle work is zero. Work scales with user intent. Battery and thermal state are respected.           | Energy checks pass (see §7); workload tests pass.           |
| Safety          | Untrusted content and AI output cannot cause harm to the user, data, or system.                    | Safety tests pass; the risk register has no open high items. |

## 2. Accessibility (WCAG 2.2)

### 2.1 Target

- **Level**: WCAG 2.2 AA for everything shipped by the project (components, viewers, examples, docs site). AAA criteria are a goal where they are low cost, for example 2.4.13 Focus Appearance and 1.4.6 Contrast (Enhanced).
- **Standard**: normative text is the W3C WCAG 2.2 Recommendation. Each component behavior doc (see [17](./17-component-behavior.md)) lists the success criteria it addresses.

### 2.2 WCAG 2.2 criteria with framework impact

| Criterion                                        | Level | Framework requirement                                                                                  |
|--------------------------------------------------|-------|--------------------------------------------------------------------------------------------------------|
| 1.1.1 Non-text content                           | A     | Components require a text alternative; canvas, 3D views, and charts need an explicit alt or description. |
| 1.3.1 Info and relationships                     | A     | Semantic HTML by default; ARIA only when no native element exists.                                     |
| 1.4.3 Contrast (minimum)                         | AA    | Design tokens (see [07](./07-ui-components-and-styling.md)) ship with verified contrast pairs.          |
| 1.4.4 Resize text                                | AA    | Components use relative units; layout works at 200% zoom.                                              |
| 1.4.10 Reflow                                    | AA    | Layouts reflow at 320 CSS px wide without horizontal scroll (except data tables and maps).             |
| 1.4.11 Non-text contrast                         | AA    | Focus rings, form borders, and graphic states meet 3:1.                                                |
| 1.4.12 Text spacing                              | AA    | Components do not clip text when spacing is increased.                                                 |
| 1.4.13 Content on hover or focus                 | AA    | Popovers and tooltips are dismissible, hoverable, and persistent (used by PDF pop-ups, see [13](./13-pdf-subsystem.md)). |
| 2.1.1 Keyboard                                   | A     | Every function is available by keyboard, including PDF tools, 3D controls, and canvas tools.           |
| 2.1.2 No keyboard trap                           | A     | Focus trap in dialogs releases on Escape; the test suite checks each trap.                             |
| 2.1.4 Character key shortcuts                    | A     | Single-key shortcuts can be turned off or remapped (PDF viewer, presentation mode).                    |
| 2.2.1 Timing adjustable                          | A     | Session timeouts warn and allow extension.                                                             |
| 2.2.2 Pause, stop, hide                          | A     | Auto-advance (slide mode), carousel, auto-rotation (3D), and GIF or media autoplay have pause controls. |
| 2.3.1 Three flashes or below threshold           | A     | No content flashes more than three times per second; the flip engine and transitions are checked.      |
| 2.4.1 Bypass blocks                              | A     | Skip links in the default layout and the viewer.                                                       |
| 2.4.3 Focus order                                | A     | Tab order follows the visual and logical order; the PDF form tab order follows the document.           |
| 2.4.7 Focus visible                              | AA    | Visible focus indicator on all controls.                                                              |
| 2.4.11 Focus not obscured (minimum)              | AA    | Sticky headers and toolbars do not hide focused elements (scroll-into-view with margin).               |
| 2.4.13 Focus appearance                          | AAA   | Focus indicator at least 2 CSS px and 3:1 contrast change.                                              |
| 2.5.1 Pointer gestures                           | A     | Pinch, multi-finger, and path gestures (for example pinch zoom, flip drag) have single-pointer alternatives (buttons). |
| 2.5.2 Pointer cancellation                       | A     | Actions fire on up-event; a drag can be cancelled by moving away or pressing Escape.                  |
| 2.5.3 Label in name                              | A     | Visible labels match accessible names.                                                                  |
| 2.5.7 Dragging movements                         | AA    | Drag-to-reorder (card mode) and flip drag have a click or keyboard alternative.                        |
| 2.5.8 Target size (minimum)                      | AA    | Interactive targets are at least 24 by 24 CSS px, with spacing exception.                              |
| 3.1.1 Language of page                           | A     | The app sets `lang`; SSR emits it. Speech and TTS use the declared language (see [12](./12-web-apis-extended.md)). |
| 3.2.1 On focus / 3.2.2 On input                  | A     | No context change on focus; changes on input are announced or require a control.                       |
| 3.2.6 Consistent help                            | A     | Help links appear in the same place across pages of an app (layout slot).                             |
| 3.3.1 Error identification                       | A     | Form errors are described in text and linked to fields (validation output in 04 §11).                 |
| 3.3.2 Labels or instructions                     | A     | Every field has a label; the form component requires one.                                              |
| 3.3.7 Redundant entry                            | A     | Multi-step forms keep entered data; the router keeps state across steps.                               |
| 3.3.8 Accessible authentication (minimum)        | AA    | Login components allow password managers and paste; no cognitive puzzles by default.                  |
| 4.1.2 Name, role, value                          | A     | Custom components expose role, name, state through the component anatomy (see [07](./07-ui-components-and-styling.md)). |
| 4.1.3 Status messages                            | AA    | Live regions for toasts, search counts, and PDF page changes.                                          |

### 2.3 Accessibility tree and tests

- Each component publishes an accessibility contract: role, name source, states, keyboard map, and live regions. The contract is part of the component behavior doc (see [17](./17-component-behavior.md)).
- **Automated checks**: an axe-core style rule engine runs against rendered DOM in headless browsers for every component story and example. The rule set is pinned, and failures block merge. The project may use `axe-core` through a test-only npm tool, which is not part of the shipped wasm.
- **Structure checks**: a Rust test helper validates landmark, heading, label, and ARIA attribute combinations from the DOM snapshot.
- **Keyboard tests**: scripted keyboard flows for every interactive component (tab, arrow keys, Escape, Enter, Space).
- **Screen reader checks**: manual test scripts with NVDA, JAWS, VoiceOver, TalkBack, and Orca at each release candidate. Results are recorded in the release notes.
- **Contrast and motion**: token contrast pairs are checked by a script in CI; reduced motion and high contrast modes are tested in each component story.
- **Zoom and reflow**: tests at 200% and 400% zoom and at 320 px width.
- **Native**: the accessibility tree for GTK (AT-SPI), Android (TalkBack and semantics), and iOS (VoiceOver and accessibility traits) is mapped from the same contract. Each backend has an accessibility test job on its matching host.

### 2.4 Accessibility checklist for each feature

- [ ] Keyboard path exists for every action.
- [ ] Focus is visible and not obscured.
- [ ] Names, roles, and states are exposed.
- [ ] Color is not the only signal.
- [ ] Motion can be reduced or paused.
- [ ] Text alternative for non-text content.
- [ ] Errors and status changes are announced.
- [ ] Touch targets are at least 24 by 24 CSS px.
- [ ] Works at 200% zoom and 320 px width.

## 3. Security (OWASP Top 10:2025)

Security tests cover every OWASP Top 10 category, mapped to the framework's surfaces. The matrix is the test plan, and each row has at least one automated test and a documented review item.

| OWASP category                                   | Framework surfaces at risk                                    | Controls and secure defaults                                                                  | Tests |
|--------------------------------------------------|---------------------------------------------------------------|-----------------------------------------------------------------------------------------------|-------|
| A01 Broken Access Control                        | Server functions, router guards, SSR data, file and storage access | Deny by default; guards run on server for server functions; per-route authorization; no client-only checks | Authorization matrix tests; route guard bypass tests |
| A02 Security Misconfiguration                    | Dev server, CSP, headers, CORS, debug features in release     | Dev server bound to localhost; hot reload disabled in release (compile error); strict CSP template; secure headers default | Config lint; header snapshot tests; release build feature check |
| A03 Software Supply Chain Failures               | Dependencies, build scripts, templates, copy-in components, plugins | Lockfiles; `cargo deny`, `cargo audit`; SBOM generation; signed registry entries; plugin permissions | Dependency audit in CI; SBOM diff; registry signature tests |
| A04 Cryptographic Failures                       | Cookies, storage, PDF encryption, signatures, TLS for fetch and WebSocket | Secure cookie defaults (see [12](./12-web-apis-extended.md)); no secrets in local storage; audited crypto crates only; HTTPS required for auth cookies | Cookie attribute tests; crypto vector tests; storage secret lint |
| A05 Injection                                    | HTML output, SQL in IndexedDB queries, shell in CLI, template and SVG input, PDF content | Typed view macro escapes text by default; SVG sanitizer (see [12](./12-web-apis-extended.md)); no raw HTML without `Trusted<T>` wrapper; CLI args never passed to a shell | XSS payload corpus; SVG sanitizer tests; CLI argument injection tests |
| A06 Insecure Design                              | Architecture decisions, plugin model, AI and media features   | Threat model per module (STRIDE), security design review, least privilege per plugin, secure-by-default APIs | Threat model reviews; design review checklist |
| A07 Authentication Failures                      | Session cookies, login components, server-function auth        | Session cookie defaults; rate limiting hooks; no credentials in URLs; accessible auth patterns | Login flow tests; cookie tests; brute-force hook test |
| A08 Software or Data Integrity Failures          | Model loading, PDF signatures, update of hot reload, service worker updates | Model SHA-256 verification; signed PDF verification; SRI for scripts; service worker update checks; signed release artifacts | Hash mismatch tests; signature tests; SRI snapshot test |
| A09 Security Logging and Alerting Failures       | Server logs, devtools, errors                                  | Structured logs without secrets or PII; security event hooks; log injection protection       | Log redaction tests; log injection tests |
| A10 Mishandling of Exceptional Conditions        | Parsers (PDF, glTF), fetch, server functions, panics          | Typed errors; no panic on untrusted input (fuzzed); error boundaries; resource limits (see [13](./13-pdf-subsystem.md), [14](./14-model-3d-renderer.md)) | Fuzz targets; malformed corpus; panic-free property tests |

### 3.1 Additional security requirements

- **SSRF**: server-side fetches from user input (for example, PDF or model URL loading on the server) use an allowlist and block private IP ranges.
- **Open redirects**: the navigation module rejects redirects outside the allowlist (see [12](./12-web-apis-extended.md)).
- **CSRF**: server functions use same-site cookies and CSRF tokens for state-changing calls.
- **Content Security Policy**: the generated policy uses nonces, no `unsafe-eval`, and no inline styles by default.
- **Memory safety**: `unsafe` code is isolated, reviewed, and covered by Miri where possible.
- **Penetration review** before 1.0 RC (see [10](./10-roadmap.md) phase 10).

### 3.2 Security audit program

The audit runs in CI on every merge, nightly, and before each release candidate. Tool names are the planned choices; each one is confirmed in a phase 10 spike before it is fixed in the pipeline.

| Check | What it finds | When | Blocks |
|-------|---------------|------|--------|
| Dependency audit (`cargo audit`, `cargo deny`) | Known advisories, banned or unlicensed crates | Every merge | Merge (high and critical) |
| Static analysis (clippy security lints, SAST rules for DOM sinks such as `innerHTML`, `eval`, and raw HTML) | Injection sinks, unsafe patterns | Every merge | Merge |
| Unsafe inventory (`cargo geiger`-style count) | New or changed `unsafe` blocks | Every merge | Merge, unless reviewed |
| Secret scan (gitleaks-style) | Committed keys and tokens | Every merge | Merge |
| SBOM (CycloneDX) and diff | Dependency changes per release | Every release | Release |
| Container scan (Trivy-style) | OS and library CVEs in the image | Every build | Release (high and critical) |
| DAST (OWASP ZAP-style baseline scan) on the staging app | Headers, CSP, cookies, reflected input | Nightly on staging | Release |
| Fuzzing (`cargo-fuzz`) on parsers and SSR escaping | Panics and crashes on untrusted input (A10) | Nightly, long run before RC | RC |
| Authorization matrix tests | Missing or wrong checks for each route, server function, and action ([22](./22-providers-i18n-and-access.md) §6.9) | Every merge | Merge |
| Penetration review | Logic flaws that tools miss | Before RC | RC (no open high findings) |

Finding policy:

- Critical: fix before the change merges, or the release is blocked.
- High: fix before the next release candidate. A waiver needs a dated owner and a re-check date, recorded in the release notes.
- Medium and low: tracked in the issue tracker, fixed on a normal schedule.
- Each finding gets a regression test that fails without the fix ([09](./09-extensibility-testing-docs.md) §2.2).

Audit output (reports, SBOM, scan results) is attached to each release ([24](./24-build-package-deploy-and-cicd.md) §7.3).

## 4. Performance, profiling, tracing, and benchmarks

### 4.1 Budgets

| Metric                                  | Budget (1.0)                                                                  |
|-----------------------------------------|-------------------------------------------------------------------------------|
| Hello-world CSR wasm (gzip)             | Under 60 KB (see [01](./01-vision-and-scope.md))                              |
| Counter update (one signal to DOM)      | Under 0.1 ms on a mid-range laptop                                            |
| Route transition (client, cached data)  | Under 50 ms to first paint                                                    |
| SSR TTFB for simple page                | Under 50 ms locally                                                           |
| PDF first page (10-page document)       | Under 1 s on a mid-range laptop; under 2 s on a mid-range phone              |
| PDF page flip frame time                | At most 16.7 ms per frame (60 fps) on mid-range phone                          |
| 3D scene (1M triangles, shadows)        | 60 fps on mid-range laptop (see [14](./14-model-3d-renderer.md))              |
| Memory: idle app                        | Under 30 MB JS and wasm heap                                                  |

### 4.2 Profiling and tracing

- **Trace model**: spans and events with names, categories, timestamps, and thread or worker ids. Spans are emitted through the `tracing`-style facade in the core (optional, behind the `tracing` feature).
- **Browser**: traces are written to `performance.mark` and `performance.measure` and to the User Timing API, so they appear in browser DevTools.
- **Native**: traces go to the system tracer where available (Perfetto on Android, Instruments signposts on iOS, and tracing on Linux). A JSON trace format (Chrome trace event format) is the common export.
- **Devtools integration**: component update counts, signal graph, and frame timeline (see [08](./08-tooling-cli-devtools.md)).
- **Sampling**: profiling is opt-in and has near-zero cost when disabled (compile-time feature and a runtime switch).
- **Privacy**: traces contain no user content by default; the redaction rules of §3 apply.

### 4.3 Benchmarks

- **Micro benchmarks**: reactive graph updates, view diffs, router matching, JSON encode and decode, layout functions for PDF views.
- **Macro benchmarks**: a fixed set of apps (counter, list of 10,000 rows, PDF of 500 pages, 3D scene of 1M triangles, SSR of a 100 KB page).
- **Tooling**: `criterion`-style harness for Rust, and browser benchmarks run in headless Chromium. Results are stored as JSON per commit.
- **Regression gate**: two thresholds, one per stage.
  - Merge: a change that regresses a benchmark by more than 5 percent with statistical significance fails CI, unless the change is labeled and approved.
  - Release: a budget breach above 10 percent in §4.1 blocks the release candidate.
- **Size budgets**: wasm size and JS glue size are measured per example, and the gate uses the budgets in §4.1.
- **Environment**: benchmarks run on pinned CI hardware. A reference machine is documented.

### 4.4 Benchmark program

| Run | Scope | Output | Action |
|-----|-------|--------|--------|
| Every merge | Micro benchmarks for the reactive core, router matching, and JSON | Comparison against the main-branch baseline | Gate in §4.3 |
| Nightly | Micro and macro benchmarks on pinned hardware | JSON per commit, trend chart | Alert on a sustained drift over 5 nights |
| Release candidate | Full macro suite, including the 500-page PDF and the 1M triangle scene, and the memory benchmark | Budget report in the release notes | Release gate in §4.3 |

- Each result records the commit, toolchain, machine id, and the number of runs with the median and variance. A single run is never used for a gate.
- Benchmarks are re-run before any threshold change, so a budget is never relaxed to pass a build.

## 5. Green energy and sustainability

These rules reduce CPU, GPU, network, and battery usage, and so reduce energy consumption and carbon footprint.

| Rule                       | Requirement                                                                                  |
|----------------------------|----------------------------------------------------------------------------------------------|
| No idle work               | No timers, polling, or animation loops when the page is hidden or the content is static.     |
| Demand-driven rendering    | Frames render only on change (3D, canvas, PDF flip).                                          |
| Lazy loading               | Routes, components, models, PDF pages, and AI models load on demand.                         |
| Compact payloads           | Binary formats (glTF `.glb`, CBOR or compact JSON options), compression (Brotli, gzip), and no duplicate assets. |
| Battery and thermal awareness | Respect the battery saver signal and the device thermal state where exposed; reduce frame rates and resolution. |
| Network efficiency         | Cache-first for static assets; avoid repeated fetches; coalesce requests in the resource layer. |
| Model efficiency           | Quantized models by default for `ai-local`; inference only on user intent.                     |
| Measurement                | Energy proxy metrics per example: CPU time, wakeups per second, GPU time, bytes transferred. Reported in CI and in devtools. |
| Documentation              | Each example and component doc states its energy profile and how to reduce it.                 |

Energy proxy metrics are used because direct power measurement is not portable. Where a platform reports power data, the project uses it as an additional signal.

## 6. Safety

Safety covers harm to the user, to their data, and to the device. It applies especially to AI, media, and untrusted documents.

| Risk                                           | Control                                                                                                    |
|------------------------------------------------|------------------------------------------------------------------------------------------------------------|
| Harmful or wrong AI output                     | Outputs are labeled as machine-generated in the UI; apps must validate before use; no automatic actions from AI output; model licenses and intended use recorded in the manifest. |
| Unsafe or disturbing media                     | Autoplay off; flash limits (WCAG 2.3.1); volume normalization option; warning for unknown media types.   |
| Malicious documents (PDF, models, SVG)          | Sandboxed rendering; no scripts; resource limits; sanitizers (see §3 and [13](./13-pdf-subsystem.md)).   |
| Privacy leaks via speech or location            | Permission gates; processing location disclosed; coarse location default; no background tracking.          |
| Physical harm from motion effects               | Reduced motion support; no vestibular triggers (parallax and large motion are off under reduced motion). |
| Data loss                                       | Autosave of drafts in IndexedDB; confirm before destructive actions; undo for annotations.                |
| Unsafe defaults in the CLI                      | Destructive commands require confirmation; dangerous flags are explicit.                                  |

### 6.1 Safety of AI features

- **Inputs**: prompts and images are not stored by default; retention is an app decision with a visible setting.
- **Outputs**: validated against the declared schema; unsafe content filters are a plugin point, and the default is documented as minimal.
- **Human oversight**: AI features never take irreversible actions without a user confirmation step.

## 7. Verification of energy and safety

- Energy checks: a CI job runs the example apps in headless Chromium and records CPU time, wakeups, and bytes transferred. A "hidden page" test asserts that timers and loops stop.
- Safety checks: scripted tests for reduced motion, flash threshold, autoplay off, permission denial, and the AI output validation path.

## 8. Test matrix summary

| Principle      | Test types                                                                                   | Where it runs         |
|----------------|----------------------------------------------------------------------------------------------|-----------------------|
| Accessibility  | axe-style rules, keyboard scripts, structure checks, contrast, reflow, manual screen readers | Every PR (automated); each RC (manual) |
| Security       | OWASP matrix tests, fuzzing, dependency audit, SBOM, SAST, CSP tests, penetration review      | PR (fast), nightly (fuzz), RC (review) |
| Performance    | Micro and macro benchmarks, size budgets, trace checks                                        | PR (size), nightly (benchmarks) |
| Energy         | Hidden-page tests, wakeup counts, workload checks                                              | PR and nightly       |
| Safety         | Reduced motion, flash, autoplay, permission, AI validation tests                              | PR                   |

The test strategy extends [09](./09-extensibility-testing-docs.md).

## 9. Risks and open items

- Accessibility conformance cannot be fully automated. Manual screen reader testing is a required release step, and its cost is in the roadmap.
- Some WCAG criteria depend on the app (for example, content writing). The docs describe what the framework provides and what the app must do.
- WGSL, glTF, and PDF conformance depend on external corpora. License checks are part of the corpus process.
- The OWASP Top 10:2025 wording was verified on 2026-11-29 against the official OWASP list. A01 to A10 match §3. Re-check against the list at each RC (OQ-QA-01).
- Which WCAG criteria depend on app content, and how they are documented (OQ-A11Y-01).

Other open questions are in the single register, [20](./20-decisions-and-open-questions.md).

## 10. Change log for this document

- 0.2.1 (2026-11-29): OWASP Top 10:2025 names verified against the official list (OQ-QA-01). Wording and categories unchanged.
- 0.2.0 (2026-11-28): security audit program with tools, gates, and finding policy (§3.2). Benchmark program per run type (§4.4). Regression thresholds unified: 5 percent with significance blocks merge, and 10 percent budget breach blocks release (§4.3). Links to [09](./09-extensibility-testing-docs.md) §2.5 and [24](./24-build-package-deploy-and-cicd.md) §7.
- 0.1.1 (2026-11-28): open items linked to the register (20). Document dates corrected.
