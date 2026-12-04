# AGENTS.md — Rules for AI agents working on Penoos UI

This is the single source of truth for AI agents (Claude, GitHub Copilot, and others). `CLAUDE.md` and `.github/copilot-instructions.md` only point here. Keep this file short. Put detail in the linked documents, not here.

## 1. Project

Penoos UI is a Rust-first UI framework for CSR, SSR, SSG, PWA, GTK, desktop, Android, and iOS. Architecture is in [docs/architecture/drafts/](docs/architecture/drafts/README.md). The Cargo workspace exists and currently contains only `crates/core/penoos-ui-reactive` (Phase 1 of [10-roadmap](docs/architecture/drafts/10-roadmap.md)). Other crates are added in the phase that implements them.

Read first, in this order:
1. [02-architecture-overview](docs/architecture/drafts/02-architecture-overview.md)
2. [29-project-structure-plan](docs/architecture/drafts/29-project-structure-plan.md) (where code goes)
3. [20-decisions-and-open-questions](docs/architecture/drafts/20-decisions-and-open-questions.md) (what is decided)
4. The ADRs in [docs/architecture/drafts/adr/](docs/architecture/drafts/adr/)

## 2. Roles

Use one role per task. A role file in `.agents/roles/` has the full instructions. Hand off between roles through the plan, not through hidden state.

| Role       | File                             | Purpose                                              | Sub-agent use                        |
|------------|----------------------------------|------------------------------------------------------|--------------------------------------|
| Architect  | `.agents/roles/architect.md`     | Decide structure, record ADRs, keep drafts consistent | Explore for cross-doc consistency    |
| Designer   | `.agents/roles/designer.md`      | Component behavior, mockups, accessibility design     | Explore for catalog lookups          |
| Planner    | `.agents/roles/planner.md`       | Break work into phases, todos, and dependencies       | None                                 |
| Developer  | `.agents/roles/developer.md`     | Implement crates, tests, and docs                     | Task agent for long builds and tests |
| Tester     | `.agents/roles/tester.md`        | Unit, integration, e2e, security, a11y, bench tests   | Task agent for test runs             |
| Reviewer   | `.agents/roles/reviewer.md`      | Review diffs for correctness, rules, and security     | Code-review agent                    |
| Deployer   | `.agents/roles/deployer.md`      | Packaging, CI, release, versioning, and hooks         | Task agent for pipeline logs         |

Sub-agents are for independent, bounded work with a clear stop condition. Do not delegate a single continuous trace, and do not run a sub-agent for something you can finish in five direct tool calls.

## 3. Rules

### 3.1 Architecture

- Architecture artifacts (design docs, ADRs, diagrams, mockups) go only under `docs/architecture/drafts/`.
- Every edited document bumps its `Version` table (MINOR for decisions and status, PATCH for wording) and gets a change-log entry. `drafts/README.md` and `drafts/CHANGELOG.md` must match.
- Do not reopen an Accepted decision. Propose a change through a new ADR that supersedes it.
- Record each new open question in `20-decisions-and-open-questions.md` with an ID, category, and recommendation.

### 3.0 Engineering principles

These principles apply to every change, human or agent. A review rejects code that breaks them.

- **One responsibility per file.** A file serves one component, one domain concept, or one helper, and its name says which. A component file contains only that component. A file named after a component must not contain another component.
- **KISS.** Choose the simplest code that meets the stated behavior. No clever abstractions, no hidden state.
- **DRY.** Shared behavior lives once, in `util.rs` or the owning crate. Do not copy helpers or markup between components.
- **YAGNI.** Build only what the current roadmap item needs. Do not add options, traits, or features for a future that is not planned.
- **SOLID.** Depend on small traits and props, not concrete renderers or global state. A component takes its inputs through props and exposes behavior through events.
- **Complete behavior.** A component implements its documented props, variants, reactive state, keyboard, pointer, and accessibility behavior, not just the markup.
- **Documentation and tests travel together.** Each component has a page in `docs/components/` (behavior, props, variants, example) and tests beside its code.
- **Comments.** Comment only code that needs clarification, such as a non-obvious invariant. Do not comment what the code already says.

### 3.2 Code

- Follow the layer rules in doc 29 §3. A crate must not import a layer it may not depend on.
- Crate names: every crate under `crates/` and every example uses the `penoos-ui-` prefix. Crate folders under `crates/` match the crate name. The rule is in doc 29 §1 and §6, and it applies to new crates (see the new-crate skill).
- Public API is re-exported from `src/lib.rs`. Internal modules are `pub(crate)`.
- Keep dependencies minimal. Any new external dependency needs a reason in the commit body and must pass `cargo deny`.
- Comment only code that needs clarification. Do not add comments that restate the code.
- Do not add `unsafe` without a `// SAFETY:` note and a test.
- Never commit secrets, tokens, or personal data. Never log them.
- Never commit lock files (`*.lock`, including `Cargo.lock`), logs (`*.log`), backups (`*.bak`), or `.DS_Store`. They are in `.gitignore`. Pin dependency versions in the manifests, not through a committed lock file. Cargo commands in CI do not use `--locked`.

### 3.2.1 Component files

- One component implementation per file. Name the file after the component in `kebab-case`, for example `button.rs`, `radio-group.rs`, `data-table.rs`.
- Do not combine components in `extended.rs`, `catalog.rs`, `catalog2.rs`, or a catch-all file. Reuse shared helpers from `util.rs` and split props/types with the component, not into a separate aggregate module.
- Use `button.rs` as the component quality sample: typed props/builders, explicit defaults, fine-grained bindings, reactive state, keyboard and accessibility semantics, and focused tests beside the component.
- `src/lib.rs` may only declare modules and re-export public component APIs. It must not contain component implementations.

### 3.3 Tests

- Every implemented behavior ships with a test in the same change. Bug fixes ship with a test that fails before the fix.
- Test the edge cases of the change. Do not write tests that only check constants, re-exports, or language behavior.
- Unit tests go in `#[cfg(test)]` beside the code. Integration tests go in `crates/<layer>/<crate>/tests/`. Cross-crate and browser tests go in `tests/`.
- Do not copy the same test into mirrored crates. Write it once.

### 3.4 Documentation

- Each crate has a `README.md` (purpose line, feature table, minimal example).
- Public items have rustdoc. `cargo doc` must pass with `-D warnings`.
- Update the directly related docs in the same change.

### 3.5 Known limits and priorities

- Each crate, module, and sub-project with unfinished scope keeps its limits in `docs/known-limits.md` and links that file from its README. Architecture-level limits belong in the owning draft. For the PDF subsystem that is doc 13 §14.
- Every limit has a stable ID, a priority, and a next step. P0 blocks a documented P0 requirement or is a correctness or safety defect. P1 is a documented requirement that is not blocking. P2 belongs to a later stage or is a convenience.
- Future implementation starts from the highest-priority open limit (P0, then P1, then P2), unless the user sets another order. Name the limit you are working on in your progress update.
- A limit is removed from every list in the same change that fixes it. Never drop a limit silently.
- Docs-only changes to these lists leave the workspace version unchanged.

## 4. Checks (must pass before commit and push)

The git hooks in `.githooks/` run these. Run them yourself when you change code.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --lib --bins --tests --examples -- -D warnings
cargo test --workspace --lib --bins --tests --examples
cargo build --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo deny check
```

The hooks run the commit-message and drafts checks always, and the Rust checks whenever `Cargo.toml` exists (it does now). Never remove a check to make a commit pass. Fix the cause.

## 5. Commits and versioning

Use Conventional Commits. The `commit-msg` hook enforces the format. Full procedure: [.agents/skills/semver-commit/SKILL.md](.agents/skills/semver-commit/SKILL.md).

| Type       | Meaning                                  | SemVer effect       |
|------------|------------------------------------------|---------------------|
| `feat`     | New user-visible capability              | MINOR               |
| `fix`      | Bug fix                                  | PATCH               |
| `hotfix`   | Urgent production fix                    | PATCH               |
| `perf`     | Performance change without behavior change | PATCH             |
| `docs`     | Documentation only                       | none                |
| `test`     | Tests only                               | none                |
| `refactor` | Code change without behavior change      | none                |
| `chore`    | Tooling, dependencies, housekeeping      | none                |
| `ci`       | CI and pipeline changes                  | none                |
| `build`    | Build system and packaging               | none                |

A breaking change uses `!` after the type (for example `feat(penoos-ui-router)!: ...`) or a `BREAKING CHANGE:` footer, and is MAJOR. Scope is the crate or area, for example `feat(penoos-ui-router): ...`. Add the trailer `Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>` unless the user asks otherwise.

**Version until the first tag.** The workspace version stays on `0.1.x`. Each commit that changes code increments only the PATCH number in the root `Cargo.toml` (`[workspace.package] version`, for example `0.1.1` then `0.1.2`). This overrides the SemVer effect column above: `feat`, `fix`, and breaking changes all bump PATCH only. MINOR and MAJOR bumps wait for the tag. Docs-only, test-only, and other no-release commits leave the version unchanged.

**Release procedure.** Branch gates, tag releases, crates.io publishing, and the SRE runbook are in [31-cicd-and-release](docs/architecture/drafts/31-cicd-and-release.md). The workflows are in `.github/workflows/`.

## 6. Safety, security, accessibility, and efficiency

These are critical principles (doc 15). Treat a violation as a bug.

- Security: OWASP Top 10:2025 applies to every change. Validate all input at the boundary. Escape output. Use no `innerHTML` with untrusted data.
- Accessibility: WCAG 2.2 AA is the target. Every interactive component needs keyboard, focus, and name or role behavior, with a test.
- Performance: no unbounded allocation in render paths. Benchmark any change to the reactive core.
- Energy: avoid polling and needless re-render. Prefer event-driven updates.
- Token economy: read only the files you need. Use the doc index instead of rereading every doc. Do not restate architecture in code comments or commits.

## 7. Where to find things

Use [29-project-structure-plan](docs/architecture/drafts/29-project-structure-plan.md) §4 for a table of locations. Skills are in `.agents/skills/`. Do not create markdown files for planning or notes unless asked.
