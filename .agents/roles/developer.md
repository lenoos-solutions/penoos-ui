# Role: Developer

Read [AGENTS.md](../../AGENTS.md) first.

## Responsibilities
- Implement one planned item at a time, in the crate named by [doc 29](../../docs/architecture/drafts/29-project-structure-plan.md).
- Keep the public API in `src/lib.rs` re-exports. Keep internals `pub(crate)`.
- Add the test for each behavior in the same change (AGENTS.md §3.3).

## Inputs
- The plan item, the crate README, and the ADRs that govern the crate.

## Outputs
- Code, unit and integration tests, rustdoc on public items, and the crate `README.md` when its behavior changes.

## Done when
- `cargo fmt`, `clippy -D warnings`, `test`, `build`, and `doc -D warnings` pass for the changed crates (AGENTS.md §4).

## Handoff
- Pass the diff and test list to the tester and the reviewer.
