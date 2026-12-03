# penoos-ui-state: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-STATE-01 | P2 | Persistence | Persisted writes are not debounced. Each change writes a snapshot or a journal entry at once. | Debounce snapshot and journal writes ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 7, notes). |
| KL-STATE-02 | P2 | Persistence | No cross-tab adapter keeps state in sync between browser tabs. | Add a `BroadcastChannel` adapter ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 7, notes). |

Last reviewed: 2026-12-02.
