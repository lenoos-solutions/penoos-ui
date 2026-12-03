# penoos-ui-macros: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-MAC-01 | P2 | Routes | The `routes!` macro is not implemented. Routes are built with `RouteSpec` in code. | Add `routes!` ([doc 05](../../../../docs/architecture/drafts/05-reactivity-router-state.md) §4, line 324). |

Last reviewed: 2026-12-02.
