# penoos-ui-pwa: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-PWA-01 | P2 | Update and install | The update and install flows have no Rust hook. The page script and the `penoosInstall` window function are the only path. | Add a Rust hook ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 7, step 4). |

Last reviewed: 2026-12-02.
