# penoos-ui-router: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-ROUTE-01 | P1 | Loaders | Async loaders and pending-navigation cancel are not implemented. The router doc says loaders arrive with the SSR work. | Run loaders on the SSR data path ([doc 05](../../../../docs/architecture/drafts/05-reactivity-router-state.md) §4, [roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 4, step 1). |
| KL-ROUTE-02 | P1 | History | Hash and static router modes are not implemented. Only `MemoryHistory` and the web `BrowserHistory` exist. | Add `History` implementations for hash and static modes ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 4, step 2). |
| KL-ROUTE-03 | P1 | Route views | `keep_alive` for route views is not implemented. | Keep route views alive across navigation ([doc 05](../../../../docs/architecture/drafts/05-reactivity-router-state.md) §4, [doc 16](../../../../docs/architecture/drafts/16-feature-support-matrix.md)). |
| KL-ROUTE-04 | P1 | Lazy routes | Lazy route chunks are not implemented. | Load a route's module on first entry ([doc 05](../../../../docs/architecture/drafts/05-reactivity-router-state.md) §4, [doc 16](../../../../docs/architecture/drafts/16-feature-support-matrix.md)). |
| KL-ROUTE-05 | P1 | Links | `link` does not handle modifier-key clicks, because the handler gets no event payload. | Add the web event payload API under KL-BWEB-01, then handle modifier keys. |
| KL-ROUTE-06 | P2 | Scroll | Scroll restoration is not implemented. | Restore the scroll position on history pop ([doc 05](../../../../docs/architecture/drafts/05-reactivity-router-state.md) §4). |

Last reviewed: 2026-12-02.
