# 08 — Tooling, CLI and Hot Reload

| Field        | Value      |
|--------------|------------|
| Version      | 0.5.2      |
| Status       | Draft      |
| Last updated | 2026-11-29 |

## 1. CLI (`penoos`)

| Command                                  | Purpose                                                        | Priority |
|------------------------------------------|----------------------------------------------------------------|----------|
| `penoos new <name> --template <t>`       | Create a project from a template                               | P0       |
| `penoos dev`                             | Dev server, file watcher, hot reload                           | P0       |
| `penoos build [--release] [--ssg]`       | Build for the configured targets                               | P0       |
| `penoos serve [dist]`                    | Serve a production build locally (SPA fallback, SSR runtime)   | P0       |
| `penoos add <component...>`              | Copy registry components into the project                      | P0       |
| `penoos update <component>`              | Show diff and apply upgrade                                    | P1       |
| `penoos test`                            | Run unit, DOM, SSR snapshot, and e2e tests with one command    | P0       |
| `penoos fmt [--check] [paths]`           | Format Rust and `view!` bodies in components and views (§3.1) | P0       |
| `penoos lint [--fix] [--json] [paths]`   | Lint view and component templates against the rules in §3.1   | P0       |
| `penoos doctor`                          | Check toolchain, targets, wasm-bindgen version, SDKs           | P0       |
| `penoos native <gtk\|android\|ios\|desktop> <cmd>` | Native build, run, and package helpers                | P1       |
| `penoos pwa generate`                    | Generate manifest and service worker (also run by build)       | P1       |
| `penoos plugin <list\|install\|run>`     | Plugin management (see 09)                                     | P1       |
| `penoos bench`                           | Run the framework benchmark suite                               | P2       |

Rules:

- Every command has `--help` with examples, and a `--json` output mode for CI.
- Exit codes are documented and stable (0 success, 1 user error, 2 toolchain error, 3 internal error).
- Commands never modify files outside the project root without an explicit flag.
- Configuration comes from `penoos.toml`, then environment variables (`PENOOS_*`), then flags, in that order of increasing priority.

### 1.1 Implementation status (Phase 6 steps 1, 2, and 7, first part)

`penoos-ui-cli` (`crates/tooling/penoos-ui-cli`, binary `penoos`) implements these commands. Each is a function over an `Env` (working directory, output streams, and a tool probe), so the tests run them in-process.

| Command | Status |
|---------|--------|
| `new <name> [--template csr] [--dir <path>]` | Done. Refuses bad names and non-empty folders. Only the `csr` template exists. |
| `doctor` | Done. Required: Rust 1.100 or newer, cargo, and the wasm32 target (exit code 2 when missing). Optional: wasm-bindgen, Chrome or Chromium, Node. |
| `tokens [<theme.toml>] [--out <dir>] [--allow-contrast-warnings]` | Done. Runs the contrast check first, then writes `tokens.css`, `tokens.rs`, and `tailwind-preset.js`. A failing theme writes nothing. |
| `i18n check [--dir] [--default] [--used <src>]` | Done: missing and extra keys, placeholder mismatches, and plural categories fail. Missing categories and unused keys warn. |
| `add <component>... [--source] [--dest] [--force]` and `list` | Done. Dependencies are resolved first, the source files are verified against the index checksums before copying, and `penoos.lock` records the checksum of each copied file. A file you edited is kept unless `--force` is given, and a pristine copy is updated silently. |
| `dev`, `update`, `fmt`, `lint`, `native`, `pwa`, `plugin`, `bench` | Open. |
| `build`, `serve`, `test` | Implemented as first-pass CLI commands; live serving and watch integration remain. |

Exit codes follow the rules above: 0 success, 1 user error (bad arguments or a failed command), 2 toolchain error. `--help` per command and the `--json` mode are open. The argument parser is custom (about 100 lines, no dependency): it refuses unknown options, repeated options, and missing values, which settles the first open item in §8 for now.

## 2. Dev server and hot reload

### 2.1 Goals

- Edit-to-screen time under 1 second for view and style changes.
- Under 5 seconds for logic changes on incremental builds, on a reference project of 20k lines.
- Preserve application state across hot reloads when the component shape is unchanged.

### 2.2 Change classes

| Change class                         | Example                                  | Reload strategy                                              |
|--------------------------------------|------------------------------------------|--------------------------------------------------------------|
| Static view structure and literals   | Text, class names, attribute values      | **Hot patch**: view template is re-sent as data and applied in place. No wasm rebuild. |
| Stylesheet or tokens                 | CSS, token values                        | **CSS hot swap**: stylesheet replaced without page reload.   |
| Dynamic view structure               | New conditional branch, new list block   | **Component remount**: the component's scope is replaced, state of the component is reset, siblings keep state. |
| Logic in Rust                        | Function bodies, types                   | **Wasm rebuild and module swap**, with a page-state snapshot restored when the component is compatible. Otherwise full reload with a visible notice. |
| Server function code                 | Server handler body                      | Restart of the native server process, client reloads the route. |
| Config (`penoos.toml`)               | Targets, features                        | Full restart of the dev server.                              |

### 2.3 How view hot patching works

1. The `view!` macro records a stable **template id** per view block, based on file path, block position, and a hash of the static structure.
2. On save, the devserver parses the changed file with the same parser as the macro (a shared crate `penoos-ui-hot-reload`), extracts the view trees, and diffs them against the previous snapshot.
3. If only literal or static attributes changed, it sends a **patch** (`template id`, path into the template, new value) over WebSocket.
4. The client runtime applies the patch to the existing template nodes. Bindings remain connected.
5. If the structure changed, the devserver sends a **remount** instruction for the nearest component boundary, or a rebuild request when no boundary exists.

The patch protocol is versioned JSON with a schema. It is not an opaque binary blob, so it can be inspected and tested.

### 2.4 Logic hot reload

- Native rebuild uses incremental compilation with a separate `dev` profile (`opt-level = 1`, debug info, `incremental = true`).
- The wasm build uses `wasm-bindgen` in dev mode. The devserver hashes the output and, when compatible, swaps the module. Module swap relies on component boundaries, and where it cannot be done safely it falls back to a full reload.
- State preservation: the runtime serializes stores marked `#[devtools_persist]` and restores them after reload when the type hash matches.

Feasibility is shown for the core mechanism. The phase 2 spike (`examples/module-swap-spike`) swaps a wasm logic module over a host-owned memory and keeps state in both directions. It does not yet cover the CLI build pipeline, layout migrations, or component boundaries. Those are Phase 4 work. Full reload is always the fallback, so the user experience never breaks.

### 2.5 Dev server architecture

```mermaid
flowchart LR
    FS[File watcher] --> DEB[Debouncer]
    DEB --> CL{Change classifier}
    CL -->|view patch| HP[Hot patch builder<br/>penoos-ui-hot-reload]
    CL -->|css| CSS[CSS builder]
    CL -->|rust| RB[Cargo and wasm-bindgen build]
    HP --> WS[WebSocket channel]
    CSS --> WS
    RB --> WS
    WS --> C[Browser runtime]
    RB --> NS[Native server restart]
```

- The server listens on localhost by default. Binding to other interfaces requires an explicit flag.
- The WebSocket channel is authenticated with a per-session token printed at start-up, so other local origins cannot connect.
- Errors are shown in an overlay in the browser and in the terminal, with file, line, and the first compiler message.

### 2.6 Native hot reload

- GTK and desktop: the webview or widget tree uses the same patch protocol where the backend supports it. Otherwise the app restarts with state restore.
- Android and iOS: patch protocol through the debug build with a dev connection to the host machine. Restart fallback. Device connection setup is documented per platform.

## 3. Macros

| Macro                 | Purpose                                                            | Output                                              |
|-----------------------|--------------------------------------------------------------------|-----------------------------------------------------|
| `view!`               | Declarative view tree                                              | Template, bindings, and hot-reload metadata          |
| `#[component]`        | Component function to props struct and registration                | Props type, builder, and component id               |
| `#[derive(Props)]`    | Props builder with defaults                                        | Typed builder                                       |
| `#[derive(Store)]`    | Store with field-level signals                                     | Field handles and subscriptions                      |
| `routes!`             | Route table                                                        | Typed route enum and matcher                         |
| `#[server]`           | Server function                                                    | Client stub and server handler                       |
| `#[derive(Validate)]` | Validation schema from struct attributes                          | `Schema` implementation                              |
| `class!` / `style!`  | Typed class and style lists                                        | Strings with compile-time name checks where possible  |

Macro rules:

- Every macro has a documented expansion example in its rustdoc and a snapshot test of the expansion. Status: `view!` behavior is covered by runtime tests against `penoos-ui-view`'s recording renderer, and compile errors by `trybuild`. Expansion snapshots are not yet implemented (Phase 3 step 6).
- Macros produce compile errors with spans pointing at the user's code. Error message tests use `trybuild`, as a dev-only dependency.
- Macros never call the network or read files outside the crate.
- `view!` checks element and attribute names against the HTML and SVG catalogues at compile time. Custom elements are allowed with a `custom:` prefix.

### 3.1 View and component lint and format

Scope: every `view!` body, every `#[component]` file in a project or a registry component folder, and the demos and tests that contain views. Lint and format work on the same syntax tree as the macro, so they see the same names and spans as the compiler.

**Format (`penoos fmt`)**

- `rustfmt` formats the Rust parts of a component file. It skips macro bodies that it cannot parse, so `penoos fmt` formats `view!` bodies with the template formatter.
- Template formatter rules:
  - Four-space indentation, one attribute per line when a tag has more than two attributes.
  - Attribute order: keys and `for`/`if` directives first, then props and bindings (`bind:`, `model:`), then events (`on:`), then other attributes, then `slot:`.
  - Double-quoted string literals, and braces only where Rust needs them.
  - Comments are kept in place and never moved across elements.
- `fmt` is idempotent (`fmt(fmt(x)) == fmt(x)`) and keeps the syntax tree the same (whitespace and attribute order aside).
- `--check` prints a diff and exits 1 when a file would change. It never writes.

**Lint (`penoos lint`)**

Lint codes use the `PENOOS-L` prefix, separate from runtime warnings (`PENOOS-W`, §6).

| Code | Rule | Level | Source |
|------|------|-------|--------|
| PENOOS-L001 | `for` directive has no `key` | deny | 05 §9.2 |
| PENOOS-L002 | `if` and `for` on the same element | deny | 05 §9.2 |
| PENOOS-L003 | Unknown directive, prefix, or modifier (with suggestion) | deny | 05 §9.1 |
| PENOOS-L004 | Binding to a prop the component does not declare | deny | 05 §2.1 |
| PENOOS-L005 | `model:` on a read-only prop or a one-way binding | deny | 05 §2.4 |
| PENOOS-L006 | Slot name not declared by the component | deny | 05 §2.5 |
| PENOOS-L007 | `html` directive without a sanitizer call | deny | 15 OWASP A03 |
| PENOOS-L008 | `img` without `alt`, or a control without an accessible name | deny | 07 §13 |
| PENOOS-L009 | Inline handler longer than the limit (extract to a method) | warn | 05 §10 |
| PENOOS-L010 | Visible text not passed through `t!` (i18n) | warn | 22 §4 |
| PENOOS-L011 | Color or size literal instead of a design token | warn | 07 §6.1 |
| PENOOS-L012 | Physical left and right CSS in a styled class (use logical properties) | warn | 07 §12.1 |
| PENOOS-L013 | Prop or slot declared but never used in the view | warn | 07 §2 |
| PENOOS-L014 | Server call in a view with no loading or error state | warn | 05 §5 |

- Levels: `deny` fails `lint`. `warn` is printed, and fails only with `--deny-warnings`.
- Configuration in `penoos.toml` under `[lint]` sets each rule to `allow`, `warn`, or `deny`. A component can suppress one rule on the next line with `// penoos-lint-allow PENOOS-L010: <reason>`. A suppression without a reason is itself an error.
- `--fix` applies only fixes that cannot change behavior (formatting and the physical-to-logical CSS rename). A missing `key` (L001) is reported with a suggestion and is not auto-fixed.
- `--json` prints one record per finding with code, level, file, span, and message, for CI annotations.
- The compiler reports rules L003, L004, and L006 as well. Lint adds the policy rules and the reporting format.

**Where it runs**

- `penoos dev`: findings appear in the error overlay and the dev console.
- `penoos build`: `deny` findings stop the build.
- CI: `penoos fmt --check` and `penoos lint --json` (see [24](./24-build-package-deploy-and-cicd.md) §7).
- Editors: diagnostics and format-on-save through a language server, if OQ-LINT-02 accepts it for 1.0.

**Tests**

- Golden tests: one input and expected output per rule, and one for each formatter rule.
- Idempotence and semantic-preservation property tests on generated views.
- `trybuild` tests for compile-time rules, with spans on the user's code.
- Fuzzing of the template parser (shared with [15](./15-quality-security-accessibility.md) §3.2).

## 4. Devtools

| Tool                    | Scope  | Priority |
|-------------------------|--------|----------|
| Component tree inspector| Dev    | P1       |
| Signal graph view       | Dev    | P1       |
| Render and update profiler | Dev | P1       |
| Hydration mismatch report | Dev  | P0       |
| Route and loader timeline | Dev  | P1       |
| Time-travel for stores  | Dev    | P2       |
| Network and WebSocket inspector | Dev | P2  |

Devtools are a separate crate and a browser extension (optional). The runtime exposes a `DevHook` trait. In release builds the hooks compile to no-ops and the devtools crate is not linked.

## 5. Build pipeline

```mermaid
flowchart LR
    SRC[Rust sources] --> CARGO[cargo build<br/>wasm32 or native]
    CARGO --> BG[wasm-bindgen]
    BG --> OPT[wasm-opt, optional]
    OPT --> ASSETS[Assets, CSS, tokens]
    ASSETS --> HASH[Hashing and manifest]
    HASH --> SSR[SSR server build, optional]
    HASH --> SSG[SSG pre-render, optional]
    HASH --> PWA[Service worker, optional]
    HASH --> OUT[dist/]
```

- `wasm-opt` is optional and enabled in release builds only.
- Build steps are plugin hooks (see 09).
- Packaging, Docker, Kubernetes, and CI/CD outputs are defined in [24](./24-build-package-deploy-and-cicd.md). The `penoos build` and `penoos package` commands consume this manifest.
- Build output includes a `build-manifest.json` with file hashes, sizes, and the route list, used by `serve`, the PWA generator, and the bundle size budget check.

## 6. Diagnostics and error UX

- Compile errors from the macro layer use the user's spans.
- Runtime warnings (for example, hydration mismatch, unknown context) appear in the dev console and the devtools overlay, with a stable code (`PENOOS-W001`).
- `penoos doctor` checks: Rust version, wasm target, `wasm-bindgen` CLI version, Android SDK and NDK for Android, Xcode for iOS, GTK 4 libraries for GTK, and Node only if Tailwind is configured.

## 7. Testing the tooling

- CLI: golden tests for generated project trees per template.
- Hot reload: unit tests on the diff algorithm with fixtures (before and after source pairs) and an end-to-end test that edits a file in a copy of the example and checks that the DOM updates without reload.
- Dev server: test with a simulated file watcher and client, checking the protocol messages.
- Macros: `trybuild` compile tests and expansion snapshots.

## 8. Open items

Register IDs: OQ-TOOL-01, OQ-TOOL-02, OQ-LINT-01, and OQ-LINT-02 in [20](./20-decisions-and-open-questions.md).

- Feasibility of module-swap logic hot reload: closed by the phase 2 spike (OQ-TOOL-01). Fallback is full reload.
- Whether the CLI should use `clap` or a custom parser (D3 scope). A custom parser is in use (§1.1). Revisit if the command set grows a lot.
- Whether `fmt` formats `view!` bodies with its own formatter or a macro-aware rustfmt plugin. OQ-LINT-01.
- Whether lint and format ship as a language server in 1.0 or only as CLI commands. OQ-LINT-02.
