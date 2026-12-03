# ADR-005 — 3D GPU device layer

| Field        | Value                                   |
|--------------|-----------------------------------------|
| Version      | 0.1.0                                   |
| Status       | Proposed                                |
| Date         | 2026-12-02                              |
| Decision ID  | OQ-3D-02                                |
| Supersedes   | None                                    |

## Context

The 3D subsystem ([30](../30-3d-feature-plan.md)) must run on WebGL2 and WebGPU in the browser and on Metal, Vulkan, DX12, and GL natively, with one render graph ([30](../30-3d-feature-plan.md) §5.2). Two options were considered:

- **Own bindings.** Write a WebGL2 backend and a WebGPU backend over `penoos-ui-web-api` and a native backend for each platform API.
- **A portable device layer.** Use the `wgpu` crate for every target. It provides WebGPU on the web, a WebGL2 fallback on the web, and the native APIs.

The estimate is about 6 person-weeks for `penoos-ui-3d-gfx` with `wgpu` and about 14 without it ([30](../30-3d-feature-plan.md) §8.3).

## Decision

Proposed: use `wgpu` as the only device layer in `penoos-ui-3d-gfx`. The render graph, shaders, and pass logic stay in `penoos-ui-3d-pipeline` and do not depend on `wgpu` types outside the gfx crate.

Conditions before the status changes to Accepted:

1. A spike builds a minimal scene for `wasm32-unknown-unknown` with WebGPU and WebGL2 and records the wasm size. The budget is set before the spike and written here.
2. The dependency passes [ADR-003](./ADR-003-dependency-policy.md) and `cargo deny`.
3. Shaders are WGSL. Naga translates to GLSL only where `wgpu` needs it, at build time.

## Alternatives considered

| Option | Result |
|--------|--------|
| A. `wgpu` (proposed) | Lowest effort, one API for the web and native targets. Cost: a larger wasm bundle and a dependency we do not fully control. |
| B. Own WebGL2 and WebGPU bindings, plus native backends | Full control and smaller bundles for simple scenes. About 8 person-weeks more, and three backends to test. Kept as the fallback if the spike fails the size budget. |
| C. Only WebGL2 in 1.x | Simplest, but misses WebGPU features (compute, timestamps) that the plan needs for the advanced example. Rejected. |

## Consequences

- Positive: one render path to test on each target; faster reach to stage B; WebGPU and WebGL2 differences are contained in one crate.
- Negative: the device layer depends on a third-party release cycle; bundle size grows; upgrades may change shader behavior, so golden-image tests run on each upgrade.
- Risk: device-lost and context-lost recovery (F3D-GFX-06) depends on the crate's behavior. Mitigation: a test that forces a device loss on each backend.

## References

- [30](../30-3d-feature-plan.md) §5.1 and §8.3, and [14](../14-model-3d-renderer.md) §2.3.
- [18](../18-rendering-and-displays.md) §13 (OQ-RND-03, WebGL2 baseline) and OQ-RND-05 (naga, build time only).
