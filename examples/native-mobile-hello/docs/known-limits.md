# native-mobile-hello: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-MOB-01 | P1 | Launch | The example builds the Android and iOS views, but it does not launch them on an emulator or simulator. Both backends must launch first (KL-AND-01, KL-IOS-01). | Run both apps on an emulator and a simulator ([roadmap](../../../docs/architecture/drafts/10-roadmap.md) Phase 9, step 7 and exit gate). |

Last reviewed: 2026-12-02.
