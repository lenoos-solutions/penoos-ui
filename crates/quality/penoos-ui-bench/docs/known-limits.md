# penoos-ui-bench: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-BENCH-01 | P2 | Backends | Frame-pacing and dropped-frame counts are not measured on each rendering backend. The crate has the budgets only. | Measure each backend, with the CPU rasterizer as the oracle ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 15, step 1). |

Last reviewed: 2026-12-02.
