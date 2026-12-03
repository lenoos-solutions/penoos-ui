# penoos-ui-json: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-JSON-01 | P0 | Serde | The optional serde-compatible derive is not implemented. The crate has no `serde` feature, and the README says it waits for a future flag. The requirement is P0 in the draft. | Add the `serde` feature and derive, as decided in D3 ([doc 04](../../../../docs/architecture/drafts/04-platform-and-web-apis.md) §3.7, [doc 01](../../../../docs/architecture/drafts/01-vision-and-scope.md) FR-10). |

Last reviewed: 2026-12-02.
