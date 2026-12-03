# penoos-ui-web-api: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-WAPI-01 | P0 | Callbacks | Dropping a `WebSocket` or `Timeout` inside its own callback can invalidate the closure. Cleanup from inside a callback is not supported. | Make the adapter defer the drop until the callback returns, so the closure is never invalidated during its own call. |
| KL-WAPI-02 | P1 | Tests | Binary receive (`SocketEvent::Binary`) has no browser test, because the test setup has no echo server. Binary send is tested only on a closed socket. | Add an echo server to the browser test setup ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 2, step 3). |

Last reviewed: 2026-12-02.
