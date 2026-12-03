# penoos-ui-rich-editor: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-EDIT-01 | P2 | Editing | There is no toolbar and no export. The crate has the document model and the sanitizer only. | Add the toolbar and export ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 16a, step 1). |
| KL-EDIT-02 | P2 | Sanitizer | The sanitizer corpus is not complete. The exit gate needs no open cases. | Build the corpus, and fix every open case before the gate ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 16a, exit gate). |

Last reviewed: 2026-12-02.
