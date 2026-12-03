# penoos-ui-ssr: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-SSR-01 | P1 | Suspense | Async loaders and suspended regions are not implemented, so a server render cannot wait for data inside the view. Shell and tail streaming exists. | Add suspended regions on top of the loaders under KL-ROUTE-01 ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 4, step 3). |

Last reviewed: 2026-12-02.
