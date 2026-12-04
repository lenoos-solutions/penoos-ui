# Penoos UI

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust: stable](https://img.shields.io/badge/rust-stable-orange.svg)](rust-toolchain.toml)
[![Status: draft](https://img.shields.io/badge/status-draft-lightgrey.svg)](docs/architecture/drafts/10-roadmap.md)
[![Targets: web, native](https://img.shields.io/badge/targets-web%20%7C%20native-informational.svg)](docs/architecture/drafts/02-architecture-overview.md)
[![Conventional Commits](https://img.shields.io/badge/commits-conventional-fe5196.svg)](https://www.conventionalcommits.org)

Penoos UI is a Rust-first UI framework for client-side rendering (CSR), server-side rendering (SSR), static generation (SSG), progressive web apps (PWA), and native targets (GTK, desktop, Android, iOS). It is built to be simple, fast, accessible, secure, and extensible. Components are copied into your project, and every feature is optional.

> **Status: pre-1.0.** The reactive core, view macro, router, SSR and hydration, server functions, the component library, and the PDF and 3D core subsets are implemented and tested. Native backends, the full PDF engine, and the full 3D renderer are planned. No public API is stable until 1.0. See the [feature matrix](#feature-matrix).

## Feature matrix

Status key: **Done** means implemented and tested. **Partial** means implemented with listed gaps. **Planned** means designed, not yet built.

| Area | Crate | Status | Notes |
|------|-------|--------|-------|
| Reactivity (signals, memos, effects, stores) | `penoos-ui-reactive`, `penoos-ui-runtime` | Done | No third-party dependencies. |
| Platform ports and web APIs | `penoos-ui-platform`, `penoos-ui-web-api`, `penoos-ui-backend-web` | Done | Browser tests in headless Chrome. |
| View macro and CSR renderer | `penoos-ui-macros`, `penoos-ui-view`, `penoos-ui-backend-web` | Done | Keyed lists, slots, directives, `model:` binding. |
| Router | `penoos-ui-router` | Partial | Nested and typed routes, guards, history modes. Hash and static modes planned. |
| SSR and hydration | `penoos-ui-ssr`, `penoos-ui-server-fn` | Partial | Escaping, streaming shell, hydration mismatch report. Async loaders planned. |
| Providers and access control | `penoos-ui-providers`, `penoos-ui-acl`, `penoos-ui-i18n` | Partial | Theme, layout, ACL, and i18n catalogs. ACL timeouts and locale-aware layout planned. |
| JSON, validation, TOML | `penoos-ui-json`, `penoos-ui-validate`, `penoos-ui-toml` | Done | Bounded parsers, path-aware errors. |
| Accessible UI components | `penoos-ui-components` | Partial | More than 50 components, each with a page. Many pages list "Not yet" items. |
| Design tokens | `penoos-ui-tokens` | Done | Semantic tokens and a generated stylesheet. |
| PDF parsing (bounded subset) | `penoos-ui-pdf-core` | Partial | Plain objects, page tree, text and search structures. Stream filters, fonts, and rendering planned. |
| PDF viewer state | `penoos-ui-pdf-viewer` | Partial | Modes, zoom, search, links, and outline state. Painting is left to a backend. |
| 3D scene core | `penoos-ui-3d-core` | Partial | Scene graph, transforms, cameras, and frame budgets. Materials, animation, and GPU painting planned. |
| WebGL bindings | `penoos-ui-webgl-api` | Partial | Context and buffer helpers. |
| SSG, PWA, offline | `penoos-ui-ssg`, `penoos-ui-pwa` | Partial | Static output and service-worker helpers. |
| Native GTK and desktop | `penoos-ui-backend-gtk`, `penoos-ui-backend-desktop` | Early | Scaffolding only. Phases 8 and 9 of the roadmap. |
| Android and iOS | `penoos-ui-backend-android`, `penoos-ui-backend-ios` | Planned | Phase 9 of the roadmap. |
| Local AI and speech | `penoos-ui-local-ai`, `penoos-ui-speech-api` | Early | Interfaces and bounded helpers. Phase 14 of the roadmap. |

The per-phase plan and exit gates are in [10-roadmap](docs/architecture/drafts/10-roadmap.md). The feature list each phase delivers is in [16-feature-support-matrix](docs/architecture/drafts/16-feature-support-matrix.md).

## Quick start

A minimal component, rendered on the server with `penoos-ui-ssr`:

```rust
use penoos_ui_ssr::render_to_string;
use penoos_ui_components::{alert, AlertVariant};

let page = render_to_string(|r| alert(r, AlertVariant::Success, "Saved", "Changes stored"));
assert!(page.html.contains("penoos-alert--success"));
```

The component catalog, with props, behavior, and accessibility notes for each component, is in [crates/ui/penoos-ui-components/docs/components](crates/ui/penoos-ui-components/docs/components/README.md). Runnable examples are in [examples/](examples/).

## Documentation

| Topic                         | Link                                                                                          |
|-------------------------------|-----------------------------------------------------------------------------------------------|
| Architecture drafts (index)   | [docs/architecture/drafts/README.md](docs/architecture/drafts/README.md)                      |
| Architecture overview         | [02-architecture-overview](docs/architecture/drafts/02-architecture-overview.md)              |
| Project structure plan        | [29-project-structure-plan](docs/architecture/drafts/29-project-structure-plan.md)            |
| Roadmap                       | [10-roadmap](docs/architecture/drafts/10-roadmap.md)                                          |
| Decisions and open questions  | [20-decisions-and-open-questions](docs/architecture/drafts/20-decisions-and-open-questions.md) |
| Architecture decision records | [docs/architecture/drafts/adr/](docs/architecture/drafts/adr/)                                |
| Change history                | [docs/architecture/drafts/CHANGELOG.md](docs/architecture/drafts/CHANGELOG.md)                |
| Development guide             | [docs/guides/development.md](docs/guides/development.md)                                      |
| Debugging guide               | [docs/guides/debugging.md](docs/guides/debugging.md)                                          |
| CI/CD and release             | [docs/architecture/drafts/31-cicd-and-release.md](docs/architecture/drafts/31-cicd-and-release.md) |

## Repository layout

```text
crates/     Rust crates, grouped by layer (core, platform-api, framework, backends, ui, domain, quality, tooling)
examples/   Runnable examples, built by `cargo build --workspace`
tests/      Cross-crate, end-to-end, and browser tests
scripts/    Helper scripts, including install-dev-tools.sh and install-hooks.sh
.githooks/  Git hooks: pre-commit, commit-msg, pre-push
.vscode/    Shared VS Code settings, launch configurations, and tasks
.agents/    AI agent roles and skills
docs/       Architecture drafts, decision records, and guides (docs/guides/)
```

The full tree and layer rules are in [29-project-structure-plan](docs/architecture/drafts/29-project-structure-plan.md).

## Getting started

Choose your operating system below. Each path ends with the same check, `penoos doctor`. The full development guide is in [docs/guides/development.md](docs/guides/development.md), and the debugging guide is in [docs/guides/debugging.md](docs/guides/debugging.md).

| Tool | Needed for | Version |
|------|------------|---------|
| Rust (rustup, stable) | Everything | Stable, 1.100 or newer. `rust-toolchain.toml` installs the components and the wasm32 target. |
| git | Cloning and the git hooks | Any recent version |
| C linker | Building Rust | Xcode command line tools on macOS, `build-essential` on Debian or Ubuntu, Visual Studio Build Tools on Windows |
| wasm-bindgen-cli | Browser bundles | 0.2.130, the version in `Cargo.lock` |
| Chrome and chromedriver | Browser tests | Matching major versions |
| Node.js | The e2e tests and the module swap spike | Tested with 24 |

### macOS

1. Install the Xcode command line tools: `xcode-select --install`.
2. Install Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`. Accept the defaults, then run `source "$HOME/.cargo/env"`.
3. Clone the repository and enter it:

   ```sh
   git clone git@github.com:lenoos-solutions/penoos-ui.git
   cd penoos-ui
   ```

4. Install the browser tools with [Homebrew](https://brew.sh), or download them yourself. Keep the chromedriver major version the same as Chrome:

   ```sh
   brew install --cask google-chrome chromedriver
   brew install node                   # optional, for the e2e tests
   ```

5. Install the wasm-bindgen version the project uses, then the project tools and git hooks:

   ```sh
   cargo install --locked wasm-bindgen-cli --version 0.2.130
   scripts/install-dev-tools.sh
   ```

6. Check the setup: `cargo run -q -p penoos-ui-cli --bin penoos -- doctor`.

### Linux (Debian or Ubuntu)

1. Install the build tools and git:

   ```sh
   sudo apt update
   sudo apt install -y build-essential git curl ca-certificates pkg-config
   ```

2. Install Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`. Accept the defaults, then run `source "$HOME/.cargo/env"`.
3. Clone the repository and enter it: `git clone git@github.com:lenoos-solutions/penoos-ui.git && cd penoos-ui`.
4. Install Chromium and chromedriver from your distribution. On Debian the packages are `chromium` and `chromium-driver`. On Ubuntu, Chromium may be a snap package. If so, set `CHROME_PATH` to its binary. Keep the two versions matching.
5. Install the wasm-bindgen version the project uses, then the project tools and git hooks:

   ```sh
   cargo install --locked wasm-bindgen-cli --version 0.2.130
   scripts/install-dev-tools.sh
   ```

6. Check the setup: `cargo run -q -p penoos-ui-cli --bin penoos -- doctor`.

GTK 4 system libraries are not needed for the examples today. The GTK example does not forward the `gtk4` feature yet (KL-EX-GTK-01).

### Windows

The recommended path is WSL2 with Ubuntu. Install WSL2 (`wsl --install` in an administrator PowerShell), open the Ubuntu shell, and follow the Linux steps above inside it. The install script and `build.sh` need bash and a `cc` compiler, and the MSVC toolchain does not provide `cc`.

Native Windows is supported only through the manual steps below. They were not run on Windows while this README was written. Run them from Git Bash, which comes with Git for Windows.

1. Install **Visual Studio Build Tools 2022** with the "Desktop development with C++" workload. The MSVC linker is required by rustup's default host.
2. Install **Git for Windows**. It includes Git Bash.
3. Download `rustup-init.exe` from [win.rustup.rs](https://win.rustup.rs/x86_64), accept the defaults, and open a new terminal.
4. Install Chrome, and download a chromedriver with the same major version. Add chromedriver to your `PATH`.
5. Clone the repository in Git Bash, then install the tools and hooks:

   ```sh
   git clone git@github.com:lenoos-solutions/penoos-ui.git
   cd penoos-ui
   rustup target add wasm32-unknown-unknown
   cargo install --locked wasm-bindgen-cli --version 0.2.130
   cargo install --locked cargo-deny
   git config core.hooksPath .githooks
   ```

6. Check the setup: `cargo run -q -p penoos-ui-cli --bin penoos -- doctor`.

### Run an example

The todo app renders on the server and hydrates in the browser. From the repository root:

```sh
./examples/todo-ssr-hydrate/build.sh
cargo run -p penoos-ui-todo-ssr-hydrate --bin server -- --addr 127.0.0.1:8080 --static examples/todo-ssr-hydrate/dist
```

Open `http://127.0.0.1:8080/`. All examples, the build and watch steps, hydration, and the current hot-reload status are in the [development guide](docs/guides/development.md). Debugging in VS Code, with launch configurations for each example and for attaching to a process or to Chrome, is in the [debugging guide](docs/guides/debugging.md).

The build and the workspace checks are:

```sh
cargo build --workspace                  # or: penoos build
cargo test --workspace --lib --bins --tests --examples
```

`penoos dev` serves a dist folder, watches sources, runs a build command, and reloads the browser. It reloads whole pages (see [development guide §7](docs/guides/development.md)).

Benchmarks are not run by the hooks. Run them with `cargo bench -p <crate>`.

## Quality checks

The hooks run these checks. You can run them yourself at any time.

| When       | Checks                                                                                              |
|------------|-----------------------------------------------------------------------------------------------------|
| pre-commit | Drafts changelog rule; `cargo fmt --check`; `clippy -D warnings`; unit tests (only when Rust changes are staged) |
| commit-msg | Conventional Commit subject, 255-character limit, blank line before body                             |
| pre-push   | `fmt`, `clippy`, tests, doctests, `doc -D warnings`, `cargo deny check`. Benches are excluded from hooks (run `cargo bench -p <crate>`). |

## Contributing

Read [AGENTS.md](AGENTS.md) before you open a pull request. It holds the full rules for humans and AI agents.

1. **Pick the right layer.** Follow the layer rules in [29-project-structure-plan](docs/architecture/drafts/29-project-structure-plan.md) §3. A crate must not import a layer it may not depend on.
2. **Write the code and the test together.** Each behavior ships with a test in the same change. A bug fix ships with a test that fails before the fix. Unit tests live beside the code, and integration tests live in `crates/<layer>/<crate>/tests/`.
3. **Document the change.** A component has one page in `docs/components/` with its props, behavior, and "Not yet" list. Each crate has a `README.md`. Public items have rustdoc.
4. **Run the checks** before you push:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --lib --bins --tests --examples -- -D warnings
   cargo test --workspace --lib --bins --tests --examples
   cargo build --workspace
   RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
   cargo deny check
   ```

   Browser tests run with `PATH="$HOME/.local/bin:$PATH" cargo test -p <crate> --target wasm32-unknown-unknown`.
5. **Record the change.** Add an entry under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md) for each user-visible change. Architecture edits are logged in [docs/architecture/drafts/CHANGELOG.md](docs/architecture/drafts/CHANGELOG.md) and bump the document's version.
6. **Commit with Conventional Commits.** Use `feat` (MINOR), `fix` or `hotfix` and `perf` (PATCH), and `!` or a `BREAKING CHANGE:` footer (MAJOR). Other types, such as `docs`, `test`, `refactor`, `chore`, `ci`, and `build`, have no release effect. Example: `feat(penoos-ui-components): add labelled separator`.

Rules that every change must follow:

- Keep one responsibility per file. A component lives in its own file named after it in kebab-case.
- Add no dependency without a reason in the commit body. Runtime crates have no third-party dependencies (see [ADR-003](docs/architecture/drafts/adr/ADR-003-dependency-policy.md)).
- Comment only code that needs clarification.
- Accessibility targets WCAG 2.2 AA. Every interactive component needs keyboard behavior, a name, and a visible focus style.
- Never commit secrets or personal data.

## AI agents

[AGENTS.md](AGENTS.md) is the shared entry point. [CLAUDE.md](CLAUDE.md) (Claude Code) and [.github/copilot-instructions.md](.github/copilot-instructions.md) (GitHub Copilot) point to it. Role instructions for the architect, designer, planner, developer, tester, reviewer, and deployer are in [.agents/roles/](.agents/roles/). Reusable playbooks are in [.agents/skills/](.agents/skills/).

## Principles

Accessibility (WCAG 2.2 AA), security (OWASP Top 10:2025), performance, energy efficiency, and safety are critical principles. Each is checked by tests in the relevant layer.

## License

See [LICENSE](LICENSE).
