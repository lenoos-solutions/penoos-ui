# penoos-ui-backend-desktop: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-DESK-01 | P1 | Webview | Webview mode returns `Err` because the `wry` feature and the platform window are not wired. | Wire `wry` and the platform window ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 8, step 2). |
| KL-DESK-02 | P2 | Packaging | There is no Flatpak manifest template. | Add the template ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 8, step 5). |

Last reviewed: 2026-12-02.
