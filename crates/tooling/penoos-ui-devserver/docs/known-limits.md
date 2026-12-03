# penoos-ui-devserver: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-DEV-01 | P0 | Watcher | There is no file watcher. The crate has the server state and the change classifier. | Add the file watcher with a debouncer ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) `penoos dev`, P0; [roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 3). |
| KL-DEV-02 | P0 | Channel | There is no WebSocket channel for pushing changes to the browser. | Add the WebSocket I/O ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) `penoos dev`, P0; [roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 3). |

Last reviewed: 2026-12-02.
