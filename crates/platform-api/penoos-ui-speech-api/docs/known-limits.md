# penoos-ui-speech-api: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-SPCH-01 | P2 | Adapters | No platform adapter implements the `Speech` trait for TTS or ASR. The crate has the contracts only. | Add a web adapter and one native adapter ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 14, step 1; [doc 12](../../../../docs/architecture/drafts/12-web-apis-extended.md) §8). |

Last reviewed: 2026-12-02.
