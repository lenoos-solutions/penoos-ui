# penoos-ui-webgl-api: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-GL-01 | P1 | Frame renderer | There is no WebGL2 `FrameRenderer`. `CpuFrameRenderer` is the only implementation. | Add a WebGL2 renderer that uploads buffers and textures ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 12, step 5). |

Last reviewed: 2026-12-02.
