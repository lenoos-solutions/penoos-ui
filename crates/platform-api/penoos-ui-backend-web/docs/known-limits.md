# penoos-ui-backend-web: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-BWEB-01 | P1 | Events | Event handlers take no arguments. The web-only event payload API is not added yet, so `link` cannot read modifier keys. | Add the web-only payload API, then pass event payloads through it ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 3, step 7). |
| KL-BWEB-02 | P1 | Hydration | Hydration rebuilds the nodes instead of adopting the server's nodes in place. The page does not change on screen, but the nodes are replaced. | Adopt the server nodes in place ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 4, step 4). |

Last reviewed: 2026-12-02.
