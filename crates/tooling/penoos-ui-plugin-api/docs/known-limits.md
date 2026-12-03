# penoos-ui-plugin-api: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-PLUG-01 | P1 | Protocol | The versioned protocol for out-of-process plugins, which the crate doc describes, is not implemented. | Define and implement the host protocol ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 10, step 5). |
| KL-PLUG-02 | P1 | Samples | There is no sample plugin. | Add one sample plugin ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 10, step 5). |

Last reviewed: 2026-12-02.
