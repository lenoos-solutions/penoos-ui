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
| Reactivity (signals, memos, effects, stores) | `penoos-reactive`, `penoos-runtime` | Done | No third-party dependencies. |
| Platform ports and web APIs | `penoos-platform`, `penoos-web-api`, `penoos-backend-web` | Done | Browser tests in headless Chrome. |
| View macro and CSR renderer | `penoos-macros`, `penoos-view`, `penoos-backend-web` | Done | Keyed lists, slots, directives, `model:` binding. |
| Router | `penoos-router` | Partial | Nested and typed routes, guards, history modes. Hash and static modes planned. |
| SSR and hydration | `penoos-ssr`, `penoos-server-fn` | Partial | Escaping, streaming shell, hydration mismatch report. Async loaders planned. |
| Providers and access control | `penoos-providers`, `penoos-acl`, `penoos-i18n` | Partial | Theme, layout, ACL, and i18n catalogs. ACL timeouts and locale-aware layout planned. |
| JSON, validation, TOML | `penoos-json`, `penoos-validate`, `penoos-toml` | Done | Bounded parsers, path-aware errors. |
| Accessible UI components | `penoos-ui-components` | Partial | More than 50 components, each with a page. Many pages list "Not yet" items. |
| Design tokens | `penoos-ui-tokens` | Done | Semantic tokens and a generated stylesheet. |
| PDF parsing (bounded subset) | `penoos-pdf-core` | Partial | Plain objects, page tree, text and search structures. Stream filters, fonts, and rendering planned. |
| PDF viewer state | `penoos-pdf-viewer` | Partial | Modes, zoom, search, links, and outline state. Painting is left to a backend. |
| 3D scene core | `penoos-3d-core` | Partial | Scene graph, transforms, cameras, and frame budgets. Materials, animation, and GPU painting planned. |
| WebGL bindings | `penoos-webgl-api` | Partial | Context and buffer helpers. |
| SSG, PWA, offline | `penoos-ssg`, `penoos-pwa` | Partial | Static output and service-worker helpers. |
| Native GTK and desktop | `penoos-backend-gtk`, `penoos-backend-desktop` | Early | Scaffolding only. Phases 8 and 9 of the roadmap. |
| Android and iOS | `penoos-backend-android`, `penoos-backend-ios` | Planned | Phase 9 of the roadmap. |
| Local AI and speech | `penoos-local-ai`, `penoos-speech-api` | Early | Interfaces and bounded helpers. Phase 14 of the roadmap. |

The per-phase plan and exit gates are in [10-roadmap](docs/architecture/drafts/10-roadmap.md). The feature list each phase delivers is in [16-feature-support-matrix](docs/architecture/drafts/16-feature-support-matrix.md).

## Quick start

A minimal component, rendered on the server with `penoos-ssr`:

```rust
use penoos_ssr::render_to_string;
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

## Repository layout

```text
crates/     Rust crates, grouped by layer (core, platform-api, framework, backends, ui, domain, quality, tooling)
examples/   Runnable examples, built by `cargo build --workspace`
tests/      Cross-crate, end-to-end, and browser tests
scripts/    Helper scripts, including install-hooks.sh
.githooks/  Git hooks: pre-commit, commit-msg, pre-push
.agents/    AI agent roles and skills
docs/       Architecture drafts and decision records
```

The full tree and layer rules are in [29-project-structure-plan](docs/architecture/drafts/29-project-structure-plan.md).

## Getting started

Prerequisites: git, curl, a C linker, and a Rust toolchain from [rustup](https://rustup.rs). The project targets stable Rust 1.100 or newer. `rust-toolchain.toml` pins the stable channel, the `rustfmt`, `clippy`, and `rust-src` components, and the `wasm32-unknown-unknown` target.

```bash
git clone git@github.com:lenoos-solutions/penoos-ui.git
cd penoos-ui
scripts/install-dev-tools.sh          # installs or checks everything below
scripts/install-dev-tools.sh --check  # report only, changes nothing
```

`scripts/install-dev-tools.sh` is idempotent. It installs the mobile targets (`aarch64-linux-android`, `aarch64-apple-ios`), `cargo-deny`, and `wasm-bindgen-cli`, then runs `scripts/install-hooks.sh`, which points git at `.githooks/`.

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
