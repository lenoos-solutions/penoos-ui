# penoos-ui-hot-reload: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-HMR-01 | P0 | Client runtime | The client runtime for view hot patches is pending. The crate has the protocol and the remount and value patches only. | Add the client runtime ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 4; [doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md), hot reload, P0). |
| KL-HMR-02 | P1 | Styles and remount | There is no CSS hot swap and no component remount in the browser. | Add both ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 5). |
| KL-HMR-03 | P1 | Errors | There is no error overlay. | Add the overlay ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 6). |

Last reviewed: 2026-12-02.
