# penoos-ui-onscreen-keyboard: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-KBD-01 | P2 | Integration | There is no native system keyboard or SDK integration. The crate has English and Persian layouts and key events only. | Integrate with the native keyboard APIs ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 16a, step 2). |

Last reviewed: 2026-12-02.
