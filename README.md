# Penoos UI

Penoos UI is a Rust-first UI framework for client-side rendering (CSR), server-side rendering (SSR), static generation (SSG), progressive web apps (PWA), and native targets (GTK, desktop, Android, iOS). It is designed to be simple, fast, accessible, secure, and extensible. Components follow a copy-in model, and every feature is optional.

> **Status: draft architecture.** The repository holds the architecture, decisions, and agent rules. The Cargo workspace is created in Phase 0 of the roadmap. No runtime API is stable yet.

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
examples/   Runnable examples, built and tested in CI
templates/  Project scaffolds for `penoos new`
tests/      Cross-crate, end-to-end, security, accessibility, and snapshot tests
benches/    Performance benchmarks
scripts/    Helper scripts, including install-hooks.sh
.githooks/  Git hooks: pre-commit, commit-msg, pre-push
.agents/    AI agent roles and skills
docs/       Architecture drafts, guides, and API docs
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
| commit-msg | Conventional Commit subject, 72-character limit, blank line before body                              |
| pre-push   | `fmt`, `clippy`, tests, doctests, `doc -D warnings`, `cargo deny check`. Benches are excluded from hooks (run `cargo bench -p <crate>`). |

Until the Cargo workspace exists, the Rust checks are skipped and the other rules still apply.

## Contributing

- Read [AGENTS.md](AGENTS.md). It holds the rules for humans and AI agents: architecture, code, tests, documentation, commits, and versioning.
- Commits follow Conventional Commits with SemVer effects: `feat` (MINOR), `fix` and `hotfix` (PATCH), and `!` or `BREAKING CHANGE:` (MAJOR). Example: `feat(penoos-router): add nested route guards`.
- Architecture changes are recorded as versioned drafts with a change log entry, and each decision has an ADR.

## AI agents

[AGENTS.md](AGENTS.md) is the shared entry point. [CLAUDE.md](CLAUDE.md) (Claude Code) and [.github/copilot-instructions.md](.github/copilot-instructions.md) (GitHub Copilot) point to it. Role instructions for the architect, designer, planner, developer, tester, reviewer, and deployer are in [.agents/roles/](.agents/roles/). Reusable playbooks are in [.agents/skills/](.agents/skills/).

## Principles

Accessibility (WCAG 2.2 AA), security (OWASP Top 10:2025), performance, energy efficiency, and safety are critical principles. Each is checked by tests in the relevant layer.

## License

See [LICENSE](LICENSE).
