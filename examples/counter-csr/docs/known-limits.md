# counter-csr: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-EX-CSR-01 | P1 | Run | The example has no HTML entry page and no build script. The counter runs only as a browser test (`tests/browser.rs`), so it cannot be opened in a browser from this repository. | Add a static page and a build script in the same pattern as [todo-ssr-hydrate](../../todo-ssr-hydrate/build.sh), then document the run steps in the [development guide](../../../docs/guides/development.md). |

Last reviewed: 2026-12-03.
