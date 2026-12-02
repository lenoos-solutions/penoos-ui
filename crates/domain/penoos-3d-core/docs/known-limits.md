# penoos-3d-core: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

The owning draft is [doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md). The track is in [roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phases 12 to 14.

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-3D-01 | P1 | Assets | There is no glTF (`.glb`) loader and no asset registry. | Add the loader and the registry ([doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md) §14, Phase 12, step 6). |
| KL-3D-02 | P1 | Materials and camera | There is no PBR material and no orbit controls. | Add PBR materials and orbit controls ([doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md) §14, Phase 12, step 5). |
| KL-3D-03 | P1 | Picking | There is no picking. | Add picking against the scene graph ([doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md) §14, Phase 12, step 6). |
| KL-3D-04 | P1 | Lighting | There are no shadows. | Add shadows ([doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md) §14, Phase 12, step 6). |
| KL-3D-05 | P1 | Backends | There is no WebGPU backend. The shared scene and camera types have no GPU path yet. | Add the WebGPU backend, with the WebGL2 backend under KL-GL-01 ([doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md) §14, Phase 12, step 6). |
| KL-3D-06 | P2 | Animation and loaders | There is no skinning, and there are no OBJ or STL loaders. | Add them ([doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md), Phase 13, step 3). |
| KL-3D-07 | P2 | Textures and effects | There are no KTX2 textures and no post-processing. | Add them ([doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md) §8.1, Phase 13, step 4). |
| KL-3D-08 | P2 | Native backend | There is no native GPU backend for desktop 3D. | Add it ([doc 14](../../../../docs/architecture/drafts/14-model-3d-renderer.md) §14, Phase 14, step 3). |

Last reviewed: 2026-12-02.
