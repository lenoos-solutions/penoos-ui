# penoos-ui-tokens: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-TOK-01 | P1 | Runtime config | The `penoos.toml` runtime section and environment overrides are not implemented. | Add them ([doc 19](../../../../docs/architecture/drafts/19-theming-and-configuration.md), "Not yet" note in the theme section). |
| KL-TOK-02 | P1 | Rust theme | The theme is not a compile-time Rust value checked by the macro. | Add the compile-time form ([doc 19](../../../../docs/architecture/drafts/19-theming-and-configuration.md), "Not yet" note; [doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) §3). |
| KL-TOK-03 | P1 | Persistence | The user's theme choice is not persisted. | Persist it through the storage layer in the theme provider ([doc 19](../../../../docs/architecture/drafts/19-theming-and-configuration.md), "Not yet" note). |

Last reviewed: 2026-12-02.
