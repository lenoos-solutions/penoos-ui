# penoos-ui-3d-core: known limits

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
| KL-3D-09 | P0 | Input | There is no device-neutral input or action map. The scene cannot be operated from mouse, touch, pen, or keyboard. The owner is the planned `penoos-ui-3d-input` crate. | Create it in stage A ([doc 30](../../../../docs/architecture/drafts/30-3d-feature-plan.md) §4.8, F3D-INP-01 to 04 and 11). |
| KL-3D-10 | P0 | Debug | There is no logging, stats overlay, or debug helpers. The owner is the planned `penoos-ui-3d-debug` crate. | Create it in stage A ([doc 30](../../../../docs/architecture/drafts/30-3d-feature-plan.md) §4.16, F3D-DBG-01, 02, 04, 05, 12, and 16). |
| KL-3D-11 | P1 | Physics | There is no physics, no collision events, and no scene queries. The owner is the planned `penoos-ui-3d-physics` crate, a Rapier adapter (OQ-3D-03). | Create it in stage C ([doc 30](../../../../docs/architecture/drafts/30-3d-feature-plan.md) §4.10). |
| KL-3D-12 | P1 | Audio | There is no spatial audio. The owner is the planned `penoos-ui-3d-audio` crate. | Create it in stage C ([doc 30](../../../../docs/architecture/drafts/30-3d-feature-plan.md) §4.11, OQ-3D-05). |
| KL-3D-13 | P1 | XR | There are no WebXR sessions and no XR input. Native XR is post-1.0. The owner is the planned `penoos-ui-3d-xr` crate. | Create it in stage D for web and stage E for native ([doc 30](../../../../docs/architecture/drafts/30-3d-feature-plan.md) §4.15). |
| KL-3D-14 | P1 | Scene extras | Missing in this crate: LOD, instanced and batched meshes, clipping groups, interleaved buffers, scene JSON serialization, and the orbit and fly controls. | Add them in stages B to D ([doc 30](../../../../docs/architecture/drafts/30-3d-feature-plan.md) §4.2, §4.3, §4.7). |

Last reviewed: 2026-12-02.
