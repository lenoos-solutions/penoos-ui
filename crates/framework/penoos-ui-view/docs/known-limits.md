# penoos-ui-view: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-VIEW-01 | P1 | Error boundary | `boundary` catches a panic only during the synchronous build. A panic raised later by an effect is not caught, as the function doc says. | Report late errors as `Result` values from the data source, or guard effects inside the boundary's scope ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 3, step 4). |
| KL-VIEW-02 | P2 | Directives | The app-wide `app.directive` registry is not implemented. Directives attach per element only. | Add the registry ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 5, step 6). |

Last reviewed: 2026-12-02.
