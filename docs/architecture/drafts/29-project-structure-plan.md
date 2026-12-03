# 29 — Project Structure Plan

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.2      |
| Status       | Draft      |
| Last updated | 2026-11-29 |

This document is the agent-readable map of the repository. It refines [03-workspace-and-scaffold](./03-workspace-and-scaffold.md) §1 with the test, example, and tooling locations that AI agents and humans need to find code quickly. The root [AGENTS.md](../../../AGENTS.md) points here. If the two disagree, this document and doc 03 win, and `AGENTS.md` must be updated.

## 1. Principles

1. **Predictable paths.** A crate lives at `crates/<layer>/<crate-name>/`, and the crate name is `penoos-ui-<area>`. The `penoos-ui-` prefix is a rule: the project is about UI and frontend for modern apps, so every crate name says so. Agents can derive the path from the name.
2. **Tests beside code.** Unit tests live in the same file under `#[cfg(test)]`. Integration tests live in `crates/<layer>/<crate>/tests/`. Cross-crate and browser tests live in the root `tests/`.
3. **One source of truth per topic.** Architecture lives in `docs/architecture/drafts/`. Crate behavior is documented in each crate's `README.md`. Agent rules live in `AGENTS.md` and `.agents/`.
4. **Architecture artifacts only under `docs/architecture/drafts/`.** This rule applies to design documents, ADRs, and diagrams. Tooling files (hooks, CI, agent rules) stay in their conventional root locations.
5. **Lowest dependencies.** Each crate's external dependencies are listed in doc 03 §2. Adding a dependency needs an ADR, or an entry in ADR-003.

## 2. Target repository tree

The tree below is the target after Phase 0 (doc 10). The current placeholders (`src/`, `modules/`, `scripts/`, `test/e2e/`, `assets/images/`) are migrated during Phase 0 as listed in §5.

```text
penoos-ui/
├── AGENTS.md                      # shared AI agent rules (entry point for all agents)
├── CLAUDE.md                      # thin pointer to AGENTS.md (Claude Code)
├── .github/
│   ├── copilot-instructions.md    # thin pointer to AGENTS.md (GitHub Copilot)
│   └── workflows/                 # CI pipelines (doc 24 §7)
├── .agents/
│   ├── roles/                     # one file per agent role (architect … deployer)
│   └── skills/                    # reusable task playbooks (new-crate, semver-commit, …)
├── .githooks/                     # git hooks: pre-commit, commit-msg, pre-push
├── Cargo.toml                     # workspace root, shared lints, profiles
├── rust-toolchain.toml            # pinned toolchain plus wasm32-unknown-unknown
├── deny.toml                      # cargo-deny: licenses, advisories, dependency rules
├── README.md                      # project overview, status, how to run checks
├── LICENSE
├── crates/
│   ├── core/                      # penoos-ui-reactive, penoos-ui-runtime, penoos-ui-platform
│   ├── platform-api/              # penoos-ui-web-api, penoos-ui-json, penoos-ui-validate, …
│   ├── framework/                 # penoos-ui-view, penoos-ui-macros, penoos-ui-router, penoos, …
│   ├── backends/                  # penoos-ui-backend-ssr, -gtk, -desktop, -android, -ios (penoos-ui-backend-web is in platform-api/ for now)
│   ├── ui/                        # penoos-ui-tokens, penoos-ui-components
│   ├── domain/                    # penoos-ui-pdf-*, penoos-ui-3d-*
│   ├── quality/                   # penoos-ui-a11y-check, penoos-ui-security-tests, penoos-ui-bench
│   └── tooling/                   # penoos-ui-cli, penoos-ui-devserver, penoos-ui-hot-reload, …
│       └── <crate>/
│           ├── Cargo.toml
│           ├── README.md          # purpose line, feature table, minimal example
│           ├── src/lib.rs         # public API re-exports only
│           ├── src/…              # internal modules (pub(crate))
│           └── tests/             # integration tests for this crate
├── templates/                     # `penoos new` scaffolds: csr, ssr, ssg, pwa, native-*
├── examples/                      # workspace members, built and tested in CI
├── tests/
│   ├── e2e/                       # browser tests (Playwright or wasm-bindgen-test)
│   ├── security/                  # OWASP-mapped tests (doc 15)
│   ├── a11y/                      # WCAG 2.2 checks (doc 15)
│   ├── snapshots/                 # SSR and hot-reload patch snapshots
│   └── fixtures/                  # shared sample inputs (PDF, 3D models, JSON)
├── benches/                       # performance benchmarks (doc 09 §2.6)
├── scripts/                       # CI and hook helpers (dependency rules, size budget)
├── docs/
│   ├── architecture/drafts/       # all architecture artifacts (this folder)
│   ├── guides/                    # task guides per rendering mode
│   └── api/                       # generated rustdoc and hand-written references
├── assets/                        # project images and icons (not framework runtime assets)
└── modules/                       # reserved for first-party module packages (doc 23)
```

## 3. Layer rules

| Layer          | Crates                                              | May depend on                       | Must not depend on                 |
|----------------|-----------------------------------------------------|-------------------------------------|------------------------------------|
| core           | penoos-ui-reactive, penoos-ui-runtime, penoos-ui-platform    | std only                            | any other layer                    |
| platform-api   | penoos-ui-web-api, penoos-ui-json, penoos-ui-validate, penoos-ui-web-ext, penoos-ui-ai-local | core                | framework, backends, ui            |
| framework      | penoos-ui-view, penoos-ui-router, penoos-ui-ssr, penoos-ui-ssg, penoos-ui-pwa, penoos-ui-state, penoos-ui-server-fn, penoos-ui-macros, penoos (facade) | core, platform-api | backends, ui (except via traits)   |
| backends       | penoos-ui-backend-*                                    | core, framework traits              | other backends                     |
| ui             | penoos-ui-tokens, penoos-ui-components              | framework, platform-api             | backend crates                     |
| domain         | penoos-ui-pdf-*, penoos-ui-3d-*                           | core, platform-api, framework view  | backends directly                  |
| quality        | penoos-ui-a11y-check, penoos-ui-security-tests, penoos-ui-bench | any (dev and test only)           | shipped runtime crates             |
| tooling        | penoos-ui-cli, penoos-ui-devserver, penoos-ui-hot-reload, penoos-ui-plugin-api, penoos-ui-test-utils | any (not in runtime graph) | —                                  |

The layer rules are enforced by `scripts/` (dependency-rule check, doc 03 §5). A violation fails CI and the `pre-push` hook.

## 4. Where agents find things

| Question                              | Location                                              |
|---------------------------------------|-------------------------------------------------------|
| What is the architecture?             | `docs/architecture/drafts/02-architecture-overview.md` |
| Which decisions are open or closed?   | `docs/architecture/drafts/20-decisions-and-open-questions.md` |
| Why was a decision made?              | `docs/architecture/drafts/adr/ADR-NNN-*.md`           |
| What is the next phase of work?       | `docs/architecture/drafts/10-roadmap.md`              |
| How do I add a crate?                 | `.agents/skills/new-crate/SKILL.md`                   |
| How do I make a commit?               | `.agents/skills/semver-commit/SKILL.md`               |
| Which checks must pass?               | `AGENTS.md` §4 and `.githooks/`                       |
| Where are unit tests for crate X?     | `crates/<layer>/<crate>/src/**` (`#[cfg(test)]`)      |
| Where are integration tests for X?    | `crates/<layer>/<crate>/tests/`                       |
| Where are cross-crate or browser tests?| `tests/e2e/`, `tests/security/`, `tests/a11y/`        |

## 5. Migration from the current placeholders

| Current path         | Target                                   | Phase |
|----------------------|------------------------------------------|-------|
| `src/`               | `crates/` (empty placeholder removed)    | 0     |
| `modules/`           | `modules/` kept for first-party modules (doc 23) | 0 |
| `scripts/`           | `scripts/` kept, populated with checks   | 0     |
| `test/e2e/`          | `tests/e2e/` (singular `test/` removed)  | 0     |
| `assets/images/`     | `assets/` kept for project media         | 0     |
| (none)               | `Cargo.toml`, `rust-toolchain.toml`, `deny.toml` | 0 |

Each row is a MAJOR-scale structural change for the first implementation milestone. It is recorded in the CHANGELOG when executed.

## 6. Conventions that agents must follow

- Crate names are `penoos-ui-<area>`. Every crate under `crates/` and `examples/` carries the `penoos-ui-` prefix, and its folder under `crates/` has the same name. The crate's library name is the same with underscores (`penoos_ui_<area>`). CSS class names keep their own `penoos-` prefix. This is a naming rule, and a crate that does not follow it fails review.
- Public API is only re-exported from `src/lib.rs`. Internal modules are `pub(crate)`.
- Every public item has rustdoc. `cargo doc` runs with `-D warnings`.
- Every implemented behavior has a test in the same change (see `AGENTS.md` §5).
- Examples are workspace members. A new example needs a row in `examples/README.md` (created in Phase 0).
- Feature flags are additive (doc 03 §3).

## 7. Open items

| ID       | Item                                                                 | Owner  |
|----------|----------------------------------------------------------------------|--------|
| PS-01    | `examples/README.md` and `templates/README.md` are created in the first phase that adds an example or template, not in Phase 0 (no empty placeholders). | Architect |
| PS-02    | Decide whether `modules/` holds first-party module packages or is removed. Default: keep as reserved. | Owner |

## 8. Change log

| Version | Date       | Change |
|---------|------------|--------|
| 0.1.0   | 2026-11-29 | Created. Agent-readable tree, layer rules, locations table, migration from placeholders. |
| 0.2.0   | 2026-11-29 | Phase 0/1 scaffold. The workspace contains only `crates/core/penoos-reactive`. Other crates in §2 are created in the phase that implements them (doc 10), not as empty stubs. PS-01 deferred accordingly. |
| 0.2.1   | 2026-11-29 | Phase 3 step 5. `penoos-backend-web` lives in `crates/platform-api/` next to the other web crates, not under `backends/`. The backends row now records this. |
| 0.2.2   | 2026-12-04 | Crate naming rule: every crate and example is named `penoos-ui-<area>`, and its folder under `crates/` matches. §1 and §6 say so. |
