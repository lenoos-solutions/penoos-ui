---
name: new-crate
description: Add a new Penoos workspace crate in the layer and folder defined by doc 29, with README, tests, and layer-rule compliance.
---

# New crate

Read [AGENTS.md](../../../AGENTS.md) §3 and [doc 29](../../../docs/architecture/drafts/29-project-structure-plan.md) §2–§3 first.

## Steps

1. Confirm the crate is in doc 03 §2 (crate map). If it is not, record an open question in doc 20 before you continue.
2. Choose the layer folder from doc 29 §2 (`core`, `platform-api`, `framework`, `backends`, `ui`, `domain`, `quality`, or `tooling`). The path is `crates/<layer>/<crate-name>/`.
3. Create the crate with `cargo new --lib crates/<layer>/<crate-name>` (or `--bin` for `penoos-ui-cli`). Add it to the workspace `members` in the root `Cargo.toml`.
4. Set the dependencies from the doc 03 §2 "Depends on" column only. Check that no dependency breaks the layer rules in doc 29 §3.
5. Write `src/lib.rs` with re-exports only. Keep modules `pub(crate)` unless they are public API.
6. Add `README.md` with a purpose line, a feature table, and a minimal example.
7. Add unit tests in `#[cfg(test)]` and integration tests in `tests/`. Each test covers a behavior, not a constant.
8. Run the checks in AGENTS.md §4 for this crate: `cargo fmt --all -- --check`, `cargo clippy -p <crate> --lib --bins --tests --examples -- -D warnings`, `cargo test -p <crate> --lib --bins --tests --examples`, `cargo build -p <crate>`.
9. Commit with `feat(<crate>): ...` using the semver-commit skill.

## Done when

- The crate builds, its tests pass, and its README exists.
- The crate appears in doc 03 §2 and doc 29 §2 with the same name and layer.
