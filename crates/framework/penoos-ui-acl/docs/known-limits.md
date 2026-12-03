# penoos-ui-acl: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-ACL-01 | P1 | Timeouts | Async rule timeouts are not implemented. A rule that never finishes leaves its entry `Pending`. | Add a timer port to `penoos-ui-platform`, then wrap async rules with it ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 4, step 11). |

Last reviewed: 2026-12-02.
