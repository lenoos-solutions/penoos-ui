# penoos-ui-backend-ios: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-IOS-01 | P0 | Launch | `run` returns `Ok(())` when the `ios` feature is on, but it launches nothing. | Launch through the Apple SDK entry point. Return `Err` until the view runs. |
| KL-IOS-02 | P1 | Lifecycle | Lifecycle and safe-area callbacks are not provided. `SafeArea` is a type with no source of insets, although the module doc says both are mapped. | Read insets and app-lifecycle events from UIKit ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 9, step 5). |
| KL-IOS-03 | P1 | Build | The repository has no static library build and no Xcode template. | Add the build and the template, with WKWebView first ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 9, steps 3 and 4). |

Last reviewed: 2026-12-02.
