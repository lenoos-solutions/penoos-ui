# 14 — 3D and Model Renderer

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.0      |
| Status       | Draft      |
| Last updated | 2026-12-02 |

This document designs `penoos-ui-3d`, a scene graph and renderer for 3D objects and models, comparable in purpose to three.js. It covers scene, cameras, model loading, materials and lights, animation, physics, audio, XR, picking, and integration with camera, location, storage, file, and streaming APIs. It is an optional subsystem behind the `3d` feature flag. The feature list, crate plan, stages, and estimates are in [30](./30-3d-feature-plan.md).

## 1. Scope

| Area              | Requirement                                                                                          | Priority |
|-------------------|------------------------------------------------------------------------------------------------------|----------|
| Scene graph       | Nodes with transforms, hierarchy, visibility, layers, and bounding volumes                           | P0       |
| Geometry          | Built-in primitives (box, sphere, plane, cylinder, torus), custom mesh buffers, instancing           | P0       |
| Materials         | PBR metallic-roughness, unlit, and wireframe; textures with mipmaps                                  | P0       |
| Lights            | Directional, point, spot, ambient; shadow maps for directional and spot                              | P1       |
| Cameras           | Perspective and orthographic; orbit, fly, first-person, and follow controllers; device orientation   | P0       |
| Models            | glTF 2.0 (`.glb` and `.gltf`), with meshes, materials, skins, morph targets, and animations; OBJ and STL import | P0 |
| Animation         | Keyframe clips, skeletal skinning, morph target weights, blending, and timelines                     | P1       |
| Picking           | Ray picking from pointer or touch, returning node and hit point                                       | P0       |
| Post-processing   | Tone mapping, anti-aliasing (MSAA or FXAA), optional bloom                                           | P1       |
| 3D model and scene | Scope in 1.x | Priority |
|--------------------|--------------|----------|
| XR (AR and VR)    | WebXR on web in stage D; native OpenXR and ARKit and ARCore in stage E | P1 web, P2 native |
| Physics           | Rapier behind a `penoos-ui-3d-physics` adapter (stage C); see [30](./30-3d-feature-plan.md) | P1 |
| Audio             | Spatial audio with Web Audio on web (stage C); see [30](./30-3d-feature-plan.md) §4.11 | P0 |
| Input and debug   | Device-neutral input and logging (stage A); see [30](./30-3d-feature-plan.md) §4.8 and §4.16 | P0 |
| Scripting         | No user scripts inside model files                                                                   | Out of scope |

## 2. Architecture

```mermaid
flowchart TB
    subgraph Scene[penoos-ui-3d-scene, no GPU]
        GRAPH[scene graph]
        CAM[camera model]
        ASSET[asset registry and loaders]
        ANIM[animation system]
        PICK[picking math]
        MATH[math: vec, mat, quat, aabb]
    end
    subgraph Gfx[penoos-ui-3d-gfx]
        RG[render graph]
        WGPU[WebGPU backend]
        GL[WebGL2 backend]
        NATIVE[native GPU backend: Vulkan, Metal, GL]
        SHADER[shader set, WGSL]
    end
    subgraph Glue[Framework integration]
        VIEW[Canvas component: penoos-ui-3d-view]
        SIGNALS[reactive bindings]
        LOOP[frame loop and resize]
    end
    LOADERS[glTF, OBJ, STL loaders] --> ASSET
    ASSET --> GRAPH
    ANIM --> GRAPH
    GRAPH --> RG
    CAM --> RG
    RG --> WGPU
    RG --> GL
    RG --> NATIVE
    SHADER --> RG
    VIEW --> LOOP --> RG
    SIGNALS --> GRAPH
    PICK --> GRAPH
```

### 2.1 Crate split

Feature-level scope, the crate split, stages, and effort are in [30](./30-3d-feature-plan.md). The table below is the summary of this document's architecture.

| Crate               | Contents                                                              | Depends on                         |
|---------------------|-----------------------------------------------------------------------|------------------------------------|
| `penoos-ui-3d-math`    | Vectors, matrices, quaternions, transforms, AABB, ray and frustum tests | none                             |
| `penoos-ui-3d-core`    | Scene graph, transforms, layers, events, clock                        | `penoos-ui-3d-math`                   |
| `penoos-ui-3d-geometry`, `penoos-ui-3d-material`, `penoos-ui-3d-light`, `penoos-ui-3d-camera` | Scene data: primitives and buffers; material and texture models; lights and shadow settings; cameras | `penoos-ui-3d-core` |
| `penoos-ui-3d-controls`, `penoos-ui-3d-input` | Controllers, and device-neutral input and action maps                   | `penoos-ui-3d-core`, platform ports   |
| `penoos-ui-3d-animation`, `penoos-ui-3d-physics`, `penoos-ui-3d-audio` | Motion, simulation, and sound; physics wraps `rapier3d` and audio wraps Web Audio or native output | `penoos-ui-3d-core`, `penoos-ui-web-api` (audio) |
| `penoos-ui-3d-loader`  | glTF, OBJ, STL, PLY, KTX2, Draco; asset registry and limits           | geometry, material, core, animation |
| `penoos-ui-3d-gfx`     | Device layer: WebGL2, WebGPU, and native GPU (`wgpu` recommended, OQ-3D-02) | `penoos-ui-3d-core`, `penoos-ui-3d-material` |
| `penoos-ui-3d-pipeline` | Render graph, shading, shadows, post-processing, culling, frame loop | `penoos-ui-3d-gfx` and the scene crates |
| `penoos-ui-3d-xr`      | WebXR, and native OpenXR and ARKit and ARCore later                    | `penoos-ui-3d-camera`, `penoos-ui-3d-input`, `penoos-ui-3d-gfx` |
| `penoos-ui-3d-debug`   | Logging, stats, inspector, helpers, trace export                      | `penoos-ui-3d-core` (observes others)  |
| `penoos-ui-3d-view`    | Framework components: `SceneView`, `ModelViewer`, `XrButton`          | pipeline, controls, input, debug, loader, xr |

The math and scene crates have no GPU and no DOM dependency, so they run in tests and in SSR for bounding box and thumbnail work.

### 2.2 Render graph

- Passes: shadow, opaque, transparent, post-processing, UI overlay.
- Resources are declared by passes; the graph allocates and reuses targets.
- Only dirty passes run. A static scene with no animation costs no frames after the first draw (energy rule, see [15](./15-quality-security-accessibility.md)).

### 2.3 Backends

- **WebGPU** is the preferred web backend when available. **WebGL2** is the fallback. The backend choice is reported in the devtools.
- Shaders are written once in WGSL and translated to GLSL ES for WebGL2 through a build-time step. The translation tool is chosen in phase 9 and is recorded as a dependency decision (D3).
- Native targets use the same render graph on Vulkan, Metal, or GL.

## 3. Scene graph and components

- Nodes hold a `Transform` (translation, rotation, scale), an optional `Mesh`, `Material`, `Light`, `Camera`, or `Skin`.
- Transforms propagate lazily; a node is marked dirty when its local transform changes, and world matrices are recomputed only for dirty subtrees.
- Layers are bit flags used for culling and per-camera visibility.
- A `SceneView` component takes a scene signal, a camera signal, and a size. Scene changes are fine-grained: changing one transform marks one node dirty, not the whole scene.

```rust
// Illustrative API sketch
let scene = Scene::new();
let cube = scene.add(Mesh::primitive(Primitive::Box { size: 1.0 }), Material::pbr().base_color(Rgba::hex("#3b82f6")));
scene.node(cube).translate(Vec3::new(0.0, 0.5, 0.0));

view! {
    <ModelViewer scene=scene camera=orbit_camera() on_pick=move |hit| selected.set(Some(hit.node)) />
}
```

## 4. Cameras and controls

- `Camera::perspective { fov, near, far }` and `Camera::orthographic { ... }`.
- Controllers: `OrbitControls` (default for viewers), `FlyControls`, `FirstPersonControls`, `FollowCamera`. Each is a plain state machine that consumes input events and produces a camera pose.
- Input is pointer, wheel, touch (pinch and rotate), and keyboard. Each control has keyboard equivalents for WCAG (see §10).
- Device orientation is an input source for AR-like views on mobile. It requires a permission step (see [12](./12-web-apis-extended.md)).
- Camera reset and framing (`frame(node)`) use the scene bounding box.

## 5. Model loading

- **glTF 2.0** is the primary format: `.glb` (binary) and `.gltf` with external buffers. Supported extensions in 1.0: `KHR_materials_unlit`, `KHR_texture_transform`, `KHR_draco_mesh_compression` (optional), `EXT_meshopt_compression` (optional).
- **OBJ and MTL** and **STL** are supported for import.
- Loaders run in a worker on web and in a background thread on native. The main thread receives a finished asset.
- **Asset registry**: each loaded asset has an id, a source (URL, file, bytes), a SHA-256 when declared, and a size. The registry caches by id and releases assets when no scene references them.
- **Limits**: maximum file size (default 200 MB), maximum vertices (default 10 million), maximum texture size (default 8192 px), maximum node depth (default 64). Limits are configurable per app and enforced in the loader.
- **Validation**: indices are bounds-checked; accessors are checked for alignment and length; external URIs are resolved only through the file or fetch module with the app's policy (see §8 and [15](./15-quality-security-accessibility.md)).

## 6. Animation

- Clips contain channels (translation, rotation, scale, morph weights) with keyframes and interpolation (step, linear, cubic spline).
- A mixer blends clips with weights and crossfades.
- Skeletal skinning uses joint matrices computed on the CPU and uploaded per frame, with GPU skinning as an optimization.
- Timelines let apps sequence clips, camera moves, and UI events. The timeline is the same mechanism used by slide and presentation transitions in the PDF viewer (see [13](./13-pdf-subsystem.md)).
- Animation is time-driven by the frame loop. Paused scenes do not advance time.

## 7. Picking and interaction

- Pointer and touch rays are computed from the camera matrix. Picking uses BVH acceleration built per mesh at load time.
- Picking results include node id, distance, hit point, and normal.
- Hover and focus states are reported as events. Keyboard users move focus through a list of selectable nodes provided by the app (the scene cannot be inherently accessible, see §10).

## 8. Integration with platform APIs

| Platform API   | Use in the 3D subsystem                                                              | Notes |
|----------------|--------------------------------------------------------------------------------------|-------|
| Camera (media) | Video texture from the device camera (for example, AR overlays or texture capture)  | Requires `Permission::Camera`; the frame is copied to a texture; no recording by default. |
| Location       | Geo-anchored markers and map-like views (for example, a globe or a building model)   | Coarse location by default; see [12](./12-web-apis-extended.md). |
| Storage        | Caches for downloaded models and textures; user preferences for camera settings       | IndexedDB or Cache Storage on web; app data directory on native. |
| File           | Opening local model files through the file picker; saving scene snapshots             | Uses the platform file dialog; no direct filesystem path access on web. |
| Streaming      | Progressive model download, streamed point clouds, or live mesh updates over WebSocket or WebRTC data channels | Chunked loading with a decoder queue; see the streaming section below. |
| Canvas         | The render target is a canvas element; screenshots use `toBlob`                       | See canvas in [12](./12-web-apis-extended.md). |

### 8.1 Streaming

- **Progressive glTF**: the loader reads the header first, then requests buffers and textures in priority order based on the camera (coarse LODs first).
- **Live updates**: a WebSocket or WebRTC data channel sends transform or mesh deltas. Deltas are validated against the scene schema before applying. Unknown node ids are rejected.
- **Backpressure**: the decode queue has a bound. When it is full, the stream pauses and the network layer is told to slow down.

## 9. Performance, energy, and profiling

- Frame budgets: 60 fps on a mid-range laptop for a 1-million-triangle scene with shadows; 30 fps on a mid-range phone for 300,000 triangles. Budgets are benchmark gates (see [15](./15-quality-security-accessibility.md)).
- The loop is demand-driven: frames are rendered only when the scene, camera, or an animation changes, or when a resize occurs. A static scene stops the loop.
- Frame rate caps: the app can cap at 30 fps, and battery saver mode lowers resolution scale automatically.
- LOD: meshes with multiple LODs (glTF extension, or generated) switch by screen size.
- Profiling: CPU timers per pass, GPU timers where supported (`timestamp-query`), draw call and triangle counts, and memory per asset. Data is exposed as trace events (see [15](./15-quality-security-accessibility.md)).
- Memory: textures are compressed where possible (KTX2 with Basis or BC/ASTC/ETC formats, optional). A GPU memory budget is set per app, and assets are evicted under pressure.

## 10. Accessibility of 3D content

3D content is not accessible by default. The subsystem provides the following, and the app must use them:

- Every `ModelViewer` requires a text alternative (`aria-label` or a description slot). The component fails the build in strict mode without one.
- A keyboard control scheme is always present: arrow keys rotate, plus and minus zoom, `R` resets the view, and `Tab` moves through the selectable nodes list.
- A node list (outline) mirrors the scene for screen readers and keyboard users, with names and selection state.
- Motion: auto-rotation and camera animations stop when `prefers-reduced-motion` is set, and a pause control is always visible for animated content (WCAG 2.2.2).
- Color: picking and state must not rely on color alone. Selected nodes get an outline and a label.
- Flashing: no content flashes more than three times per second (WCAG 2.3.1). The renderer checks flash frequency in the devtools.

## 11. Extensibility

- Loader plugins for new formats (for example, USD or FBX).
- Material plugins (custom WGSL with declared inputs).
- Post-processing passes.
- **Physics adapters** (for example, a Rapier-based plugin) are a first-party crate, `penoos-ui-3d-physics`, in 1.x (stage C). It writes to node transforms through a documented interface, and the scene does not depend on the engine. See [30](./30-3d-feature-plan.md) §4.10 and OQ-3D-03.

## 12. Security

- Shaders from apps are compiled and validated; user-supplied shader code is not accepted in 1.0 from untrusted sources.
- Model files are untrusted input. The loader enforces limits (§5), has fuzz targets, and cannot open network connections outside the app's allowlist.
- Texture decoding uses codecs with size limits to prevent decompression bombs.
- WebGL and WebGPU resources are released on unmount to avoid GPU memory leaks, which can also be a denial-of-service vector.

## 13. Testing

- **Math**: property tests for transforms, quaternion interpolation, and ray-AABB intersection.
- **Loaders**: glTF conformance subset (Khronos sample models, with license checks), malformed file corpus, and fuzz targets.
- **Rendering**: golden image tests per backend at fixed camera poses, with tolerance; a headless GPU runner is used where available, otherwise software rasterizer fallback in CI.
- **Interaction**: controller state machines are unit tested with recorded input sequences.
- **Benchmarks**: triangle throughput, load time, picking time, and frame time (see [15](./15-quality-security-accessibility.md)).
- **Accessibility**: keyboard, reduced motion, and text alternative checks (see [15](./15-quality-security-accessibility.md)).

## 14. Phasing

Stage names are the same as in [30](./30-3d-feature-plan.md) §7, which has the exit gates and the roadmap phases.

| Stage | Scope                                                                                          | Roadmap phase |
|-------|------------------------------------------------------------------------------------------------|---------------|
| A     | Math, scene graph, primitives, PBR material, perspective camera, orbit controls, WebGL2 backend, input, logging | 12            |
| B     | glTF loader (`.glb`), picking, asset registry, WebGPU backend, shadows, `ModelViewer`          | 12            |
| C     | Animation (clips, skinning), physics, spatial audio, timeline, OBJ and STL, progressive loading | 13            |
| D     | WebXR (VR and AR), streaming updates, KTX2, post-processing, native GPU backend on desktop     | 13 to 14      |
| E     | Native XR (OpenXR, ARKit, ARCore), FBX and Collada, compute (research spike first)             | Post-1.0      |

## 15. Open questions

Tracked in the single register, [20](./20-decisions-and-open-questions.md), and not repeated here:

- Software rasterizer in 1.0 for SSR thumbnails (shared with the PDF CPU rasterizer, see [13](./13-pdf-subsystem.md) §13): OQ-RND-02.
- WGSL to GLSL translation built in or external: OQ-RND-05.
- Scope of glTF extensions in 1.0 beyond the list in §5: OQ-3D-01.
- Physics engine, audio backend, native XR, logging, GPU device layer, and roadmap fit: OQ-3D-02 to OQ-3D-10 (see [30](./30-3d-feature-plan.md) §12).

## 16. Change log for this document

- 0.2.0 (2026-12-02): physics, XR, audio, input, and debugging moved in scope (see [30](./30-3d-feature-plan.md)). Crate split replaced by the plan's split. Stage table aligned with doc 30 §7. Physics row in §1 and §11 changed from out of scope to a first-party adapter.
- 0.1.1 (2026-11-28): open questions linked to the register (20). Document dates corrected.
