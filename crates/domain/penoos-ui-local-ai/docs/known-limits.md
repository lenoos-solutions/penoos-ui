# penoos-ui-local-ai: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-LAI-01 | P2 | Runtime | No runtime implements the `Inference` trait. The crate has the registry, consent, licence, and budget checks only. The runtime choice, ONNX Runtime or candle, is still open. | Decide the runtime by spike, then implement `Inference` ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 9, step 8 and Phase 14, step 2; [doc 12](../../../../docs/architecture/drafts/12-web-apis-extended.md) §9). |

Last reviewed: 2026-12-02.
