# responsive-dashboard: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-DASH-01 | P1 | Tests | There is no browser resize test. The tests render on the server only, because a wasm test cannot resize its window. | Add a browser resize test that checks the layout switch ([roadmap](../../../docs/architecture/drafts/10-roadmap.md) Phase 5, step 5). |
| KL-DASH-02 | P1 | Run | The example is a library with host tests (`tests/dashboard.rs`). It has no binary, no HTML page, and no build script, so it cannot be run as an app. | Add an entry point and a page (static or SSR), then document the run steps in the [development guide](../../../docs/guides/development.md). |

Last reviewed: 2026-12-02.
