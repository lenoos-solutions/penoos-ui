# penoos-ui-backend-android: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-AND-01 | P0 | Launch | `run` returns `Ok(())` when the `android` feature is on, but it launches nothing. | Launch through the Android SDK and NDK entry point. Return `Err` until the view runs. |
| KL-AND-02 | P1 | Lifecycle | Lifecycle, safe-area, and form-factor callbacks are not provided, although the module doc says app-lifecycle events are mapped. | Add lifecycle signals, safe areas, and form-factor detection ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 9, step 5). |
| KL-AND-03 | P1 | Build | The repository has no `cargo-ndk` build and no host Activity template. | Add the build and the template ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 9, step 1). |

Last reviewed: 2026-12-02.
