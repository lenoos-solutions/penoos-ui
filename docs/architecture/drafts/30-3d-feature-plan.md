# 30 — 3D Feature Plan and Implementation Estimate

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.0      |
| Status       | Draft      |
| Last updated | 2026-12-02 |

This document is the feature list, crate plan, implementation steps, and effort estimate for the Penoos 3D subsystem. It refines [14](./14-model-3d-renderer.md), which keeps the architecture principles, and it replaces that document's crate split and scope table (see 14 §2.1 and §1). It does not contain code. The implementation starts only after the open questions in §12 are decided.

## 1. Goal and definition of parity

The goal is functional coverage of the three.js feature set ([threejs.org/docs](https://threejs.org/docs/), r18x core and addons), with the following rules:

- **Functional parity, not API parity.** Each feature exists under a Rust-idiomatic name and type. Names are mapped in §4, so a three.js user can find the equivalent.
- **Shader authoring is WGSL.** three.js node materials (TSL) are not copied. Custom materials are WGSL with declared inputs (see [14](./14-model-3d-renderer.md) §11). A node graph editor is out of scope for 1.x.
- **Two GPU paths, one render graph.** WebGL2, WebGPU, and native GPU (Metal, Vulkan, DX12, GL) share one render graph (§5.2).
- **Every feature has a test and an example use.** Each area ships with a test in the same change, and the three example crates (§9) exercise the features together.
- **Physics, audio, input, XR, and debugging are in scope.** This revises the out-of-scope entries in doc 14 §1.

Priorities follow the limits rule in [AGENTS.md](../../../AGENTS.md) §3.5:

| Priority | Meaning in this plan |
|----------|----------------------|
| P0 | Needed for the exit gate of its stage (§7). |
| P1 | Needed for the 1.x feature set, after the stage gate. |
| P2 | Later, or post-1.0. Built on demand. |

Stages (A to E) match doc 14 §14 and map to roadmap phases in §7.

## 2. Architecture overview

```mermaid
flowchart TB
    subgraph Pure[No GPU, no DOM]
        MATH[penoos-ui-3d-math]
        CORE[penoos-ui-3d-core]
        GEO[penoos-ui-3d-geometry]
        MAT[penoos-ui-3d-material]
        LGT[penoos-ui-3d-light]
        CAM[penoos-ui-3d-camera]
        ANM[penoos-ui-3d-animation]
        PHY[penoos-ui-3d-physics]
        AUD[penoos-ui-3d-audio]
        LDR[penoos-ui-3d-loader]
        INP[penoos-ui-3d-input]
        CTL[penoos-ui-3d-controls]
        DBG[penoos-ui-3d-debug]
    end
    subgraph Gpu[GPU and render]
        GFX[penoos-ui-3d-gfx]
        PPL[penoos-ui-3d-pipeline]
        XR[penoos-ui-3d-xr]
    end
    subgraph Glue[Framework and platform]
        VIEW[penoos-ui-3d-view]
        WEBAPI[penoos-ui-web-api: audio, xr, gamepad, orientation]
        WGPU[wgpu or own WebGL2 and WebGPU bindings]
    end
    MATH --> CORE
    CORE --> GEO & MAT & LGT & CAM
    CORE --> ANM & PHY & AUD & INP & CTL
    LDR --> GEO & MAT & CORE & ANM
    GFX --> WGPU
    PPL --> GFX
    PPL --> CORE & MAT & LGT & CAM
    XR --> CAM & INP
    VIEW --> PPL & CTL & INP & DBG & LDR & XR
    AUD --> WEBAPI
    XR --> WEBAPI
    INP --> WEBAPI
    DBG -. observes .-> CORE & PPL & PHY & AUD & LDR
```

The frame flow is in §6.1. Math, core, geometry, material, light, camera, animation, physics, audio, input, controls, and debug have no GPU and no DOM dependency. Their tests run natively and under SSR. Only `penoos-ui-3d-gfx`, `penoos-ui-3d-pipeline`, `penoos-ui-3d-xr`, and `penoos-ui-3d-view` touch the GPU or the DOM.

## 3. Crate plan

Layer rules are in [29](./29-project-structure-plan.md) §3. Every crate is in the `domain` layer, which may depend on core, platform-api, and framework view. Effort is in person-weeks (one engineer, including tests and docs); LOC counts source and tests. See §8 for the basis.

| Crate | Responsibility | Depends on | Stage | Est. LOC | Est. person-weeks |
|-------|----------------|------------|-------|---------:|------------------:|
| `penoos-ui-3d-math` | Vec2/3/4, Mat3/4, quaternion, Euler, color, AABB, OBB, sphere, ray, plane, triangle, frustum, curves, interpolants, MathUtils | none | A | 2,500 | 3 |
| `penoos-ui-3d-core` | Object3D, Group, Scene, transforms with dirty propagation, layers, events, Clock and Timer, LOD, fog and background, JSON serialization | math | A | 3,000 | 3.5 |
| `penoos-ui-3d-geometry` | Primitives, BufferGeometry and attributes, polyhedra, lathe, extrude, shape and tube, edges and wireframe, convex hull, normals and tangents, BVH, text outlines | math, core | A to D | 4,000 | 4.5 |
| `penoos-ui-3d-material` | Material models, texture descriptors and kinds, sampler state, color spaces, environment descriptors, custom WGSL material contract | core | A to B | 3,500 | 4 |
| `penoos-ui-3d-light` | Ambient, hemisphere, directional, point, spot, rect area, light probe, projector; shadow configuration | core | A to B | 2,000 | 3 |
| `penoos-ui-3d-camera` | Perspective, orthographic, cube, array, stereo; jitter for TAA; view and projection math for XR views | math, core | A | 1,000 | 1.5 |
| `penoos-ui-3d-controls` | Orbit, trackball, arcball, fly, first-person, pointer lock, map, drag, transform gizmo; damping, inertia, limits, frame and reset | camera, input | A to C | 3,000 | 3.5 |
| `penoos-ui-3d-input` | Device-neutral pointer, touch, pen, keyboard, gamepad, device orientation, XR controllers and hands; action maps, rebinding, gestures, focus order | core | A to B | 2,500 | 3 |
| `penoos-ui-3d-animation` | Keyframe tracks, clips, actions, mixer and crossfade, property binding, morph targets, skeleton and skinning, CCD IK, timeline | core, math | C | 3,500 | 4 |
| `penoos-ui-3d-physics` | Rigid bodies, colliders, joints, character controller, queries, events, fixed-step simulation, debug draw; adapter over `rapier3d` (OQ-3D-03) | core, math | C | 3,000 | 4 |
| `penoos-ui-3d-audio` | Listener, global and positional sources, distance models, cones, buses, analyser, streamed media, gesture unlock; web and native adapters | core, platform-api | C | 2,500 | 3 |
| `penoos-ui-3d-loader` | glTF 2.0 (`.glb`, `.gltf`), OBJ and MTL, STL, PLY; KTX2 and Draco (D); HDR env maps; font loading; asset registry, limits, progress, worker isolation | geometry, material, core, animation | B to D | 5,500 | 6 |
| `penoos-ui-3d-gfx` | Device and surface, buffers, textures, samplers, pipeline cache, WebGL2 and WebGPU and native paths, device-lost recovery, timestamps, readback | core, material, platform-api | A to E | 5,000 | 6 |
| `penoos-ui-3d-pipeline` | Render graph and passes, forward and deferred shading, shadows (PCF, VSM, CSM), IBL, post-processing, instancing and batching, culling and sorting, pick pass, frame loop | gfx, core, material, light, camera | A to D | 6,000 | 7 |
| `penoos-ui-3d-xr` | WebXR sessions (VR and AR), reference spaces, view poses, layers, controllers and hands, hit test, anchors (P2); native OpenXR and ARKit and ARCore (E) | camera, input, gfx | D (web), E (native) | 3,000 | 4 |
| `penoos-ui-3d-debug` | Logging by category, ring-buffer log, structured events, stats, scene inspector, helpers, GPU timings, trace export, frame capture, input replay | core, tracing (OQ-3D-09) | A to D | 2,500 | 3 |
| `penoos-ui-3d-view` | Framework components: `SceneView`, `ModelViewer`, `XrButton`; canvas lifecycle, resize, DPR, visibility, reduced motion, accessibility contract | pipeline, controls, input, debug, loader, xr | A to D | 3,000 | 3.5 |
| `penoos-ui-web-api` (extension) | Audio, WebXR, Gamepad, Device orientation, Pointer lock, Wake lock, WebCodecs video frames | platform-api | A to D | 1,500 | 2 |
| Conformance harness | Golden-image runner per backend, glTF sample runner, recorded input replays, physics determinism checks | all of the above (dev and test only) | A to D | 2,000 | 3 |

Crate count: 17 new domain crates, one extended platform-api crate, and one test harness. Doc 29 §2 lists the target tree; this plan adds the names above. Each crate gets a `README.md` and `docs/known-limits.md` when it is created, as [AGENTS.md](../../../AGENTS.md) §3.4 and §3.5 require.

Small crates are kept separate on purpose. Camera, light, and material change at different rates and have different owners, and each one has its own tests. If a crate ends up with fewer than 800 lines after Stage D, merge it into `penoos-ui-3d-core`.

### 3.1 Naming and layering rules

- The math crate has no dependencies. It is used by tests, SSR, and the loader.
- Physics and audio are behind traits (`PhysicsWorld`, `AudioBackend`) so that the scene does not depend on the engine.
- The loader never talks to the GPU. It produces `Asset` values, and the pipeline uploads them.
- Input never calls controls directly. It emits typed actions, and controls subscribe to them.

## 4. Feature catalog

Each row names the feature, the three.js reference it matches, the priority (§1), and the stage (§7). IDs are stable; new features get new IDs.

### 4.1 Math (`penoos-ui-3d-math`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-MTH-01 | Vec2, Vec3, Vec4 with arithmetic, dot, cross, normalize, lerp | Vector2–4 | P0 | A |
| F3D-MTH-02 | Mat3 and Mat4 with inverse, multiply, compose and decompose, look-at, perspective and ortho projections | Matrix3, Matrix4 | P0 | A |
| F3D-MTH-03 | Quaternion (slerp, multiply, from axis-angle) and Euler with order | Quaternion, Euler | P0 | A |
| F3D-MTH-04 | Color with sRGB and linear conversion and hex parsing | Color | P0 | A |
| F3D-MTH-05 | AABB (Box3), OBB, sphere, ray, plane, triangle, line segment, frustum with plane extraction | Box3, Sphere, Ray, Plane, Triangle, Line3, Frustum | P0 | A |
| F3D-MTH-06 | Ray intersection against AABB, sphere, plane, and triangle | Ray.intersect* | P0 | B |
| F3D-MTH-07 | Curves: line, quadratic and cubic Bézier, Catmull-Rom, ellipse, arc, helix, NURBS (P2) | Curve family, NURBSCurve | P1 | C |
| F3D-MTH-08 | Interpolants: linear, cubic, discrete, Bézier, quaternion linear | Interpolant family | P1 | C |
| F3D-MTH-09 | Spherical harmonics (order 3) for light probes | SphericalHarmonics3 | P1 | D |
| F3D-MTH-10 | Polar coordinates (Spherical, Cylindrical) and MathUtils (clamp, damp, lerp, degrees and radians, seeded random) | Spherical, Cylindrical, MathUtils | P0 | A |

### 4.2 Scene graph (`penoos-ui-3d-core`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-SCN-01 | Object3D with name, user data, visible flag, and local transform (translation, rotation, scale) | Object3D | P0 | A |
| F3D-SCN-02 | Hierarchy: add, remove, reparent, traverse, find by name or path | Object3D.add, traverse | P0 | A |
| F3D-SCN-03 | Dirty-flag transform propagation; only changed subtrees recompute world matrices | matrixWorld, matrixAutoUpdate | P0 | A |
| F3D-SCN-04 | Group and empty node | Group | P0 | A |
| F3D-SCN-05 | Layers as a bit set, used by cameras, raycast, and lights | Layers | P0 | A |
| F3D-SCN-06 | Scene with background (color, texture, cube), environment, and fog (linear and exponential) | Scene, Fog, FogExp2 | P0 | A |
| F3D-SCN-07 | Typed event dispatch (added, removed, transform changed, picked) without global state | EventDispatcher | P0 | A |
| F3D-SCN-08 | Clock and Timer with delta, elapsed, pause, and a fixed step accumulator | Clock, Timer | P0 | A |
| F3D-SCN-09 | Level of detail nodes switching by screen size | LOD | P1 | B |
| F3D-SCN-10 | Instanced mesh (one geometry, many transforms and colors) | InstancedMesh | P1 | D |
| F3D-SCN-11 | Batched mesh (many geometries in one buffer, per-item visibility) | BatchedMesh | P2 | D |
| F3D-SCN-12 | Clipping group with clipping planes | ClippingGroup | P1 | D |
| F3D-SCN-13 | Scene serialization to and from JSON through `penoos-ui-json` | toJSON, ObjectLoader | P1 | C |
| F3D-SCN-14 | Points, lines, line loops, and line segments with width and dash | Points, Line, LineLoop, LineSegments, Line2 | P0 | A |
| F3D-SCN-15 | Sprites that always face the camera | Sprite | P1 | B |
| F3D-SCN-16 | Per-object flags: cast shadow, receive shadow, frustum culled, render order | Object3D flags | P0 | A |

### 4.3 Geometry (`penoos-ui-3d-geometry`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-GEO-01 | BufferGeometry with typed attributes (f32, f16, i8–i32, u8–u32, normalized), indices, draw range, bounding box and sphere | BufferGeometry, *BufferAttribute | P0 | A |
| F3D-GEO-02 | Interleaved buffers and instanced attributes | InterleavedBuffer, InstancedBufferAttribute | P1 | C |
| F3D-GEO-03 | Primitives: box, sphere, plane, circle, cylinder, cone, capsule, torus, torus knot, ring | BoxGeometry and related | P0 | A |
| F3D-GEO-04 | Platonic solids and custom polyhedron | Tetrahedron, Octahedron, Icosahedron, Dodecahedron, PolyhedronGeometry | P1 | A |
| F3D-GEO-05 | Lathe, extrude (with bevel), tube, shape geometry with triangulation (ear clipping) | LatheGeometry, ExtrudeGeometry, TubeGeometry, ShapeGeometry, Earcut | P1 | C |
| F3D-GEO-06 | Shape and path builders on top of curves | Shape, Path, ShapePath | P1 | C |
| F3D-GEO-07 | Edges (feature angle) and wireframe geometry | EdgesGeometry, WireframeGeometry | P1 | B |
| F3D-GEO-08 | Normal and tangent generation, vertex merging, index generation | computeVertexNormals, computeTangents | P0 | B |
| F3D-GEO-09 | Convex hull geometry | ConvexGeometry | P1 | C |
| F3D-GEO-10 | Rounded box and parametric surface | RoundedBoxGeometry, ParametricGeometry | P2 | D |
| F3D-GEO-11 | Decal projection onto a mesh | DecalGeometry | P2 | D |
| F3D-GEO-12 | Text geometry from TrueType or OpenType outlines (shares the font parser, OQ-3D-07) | TextGeometry, FontLoader | P1 | D |
| F3D-GEO-13 | Bounding volume hierarchy per mesh, built at load time, used for picking | Raycaster (BVH as in the three-mesh-bvh addon) | P0 | B |
| F3D-GEO-14 | Loft and surface of revolution from curve lists | LoftGeometry | P2 | D |

### 4.4 Materials and textures (`penoos-ui-3d-material`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-MAT-01 | Basic (unlit) material with color, opacity, vertex colors | MeshBasicMaterial | P0 | A |
| F3D-MAT-02 | Lambert (diffuse) and Phong (specular highlight) | MeshLambertMaterial, MeshPhongMaterial | P1 | A |
| F3D-MAT-03 | Standard PBR: base color, metalness, roughness, normal, AO, emissive | MeshStandardMaterial | P0 | A |
| F3D-MAT-04 | Physical PBR extensions: clearcoat, sheen, transmission, specular and specular color, iridescence, anisotropy, IOR | MeshPhysicalMaterial | P1 | C |
| F3D-MAT-05 | Toon (stepped diffuse) and matcap | MeshToonMaterial, MeshMatcapMaterial | P1 | C |
| F3D-MAT-06 | Debug materials: normal, depth, distance | MeshNormalMaterial, MeshDepthMaterial, MeshDistanceMaterial | P0 | B |
| F3D-MAT-07 | Shadow-only material (catches shadows on a transparent plane) | ShadowMaterial | P1 | B |
| F3D-MAT-08 | Point, line, and sprite materials (dashed lines, point size and attenuation) | PointsMaterial, LineBasicMaterial, LineDashedMaterial, SpriteMaterial | P0 | A |
| F3D-MAT-09 | Custom WGSL material with declared uniforms, textures, and vertex inputs; validated before use | ShaderMaterial, RawShaderMaterial | P1 | B |
| F3D-MAT-10 | Render state: side (front, back, double), blend (normal, additive, multiply, premultiplied, custom), depth test and write, alpha test, polygon offset, wireframe, flat shading | Material flags | P0 | A |
| F3D-MAT-11 | Texture kinds: 2D, cube, array, 3D volume, data, canvas, video frame, compressed (KTX2), depth, render target, external | Texture family | P0 for 2D, cube, data; P1 for rest | A–D |
| F3D-MAT-12 | Sampler state: nearest, linear, mipmaps, anisotropy, wrap (clamp, repeat, mirror), flipY, premultiplied alpha, color space (sRGB or linear) | Texture properties | P0 | A |
| F3D-MAT-13 | Texture transform (offset, repeat, rotation, center) per map | Texture.offset, repeat, rotation | P1 | B |
| F3D-MAT-14 | Environment descriptor: prefiltered cube (PMREM), equirectangular source, irradiance SH | PMREMGenerator, EnvironmentNode | P0 | C |
| F3D-MAT-15 | Light map and ambient occlusion map channels | lightMap, aoMap | P1 | C |
| F3D-MAT-16 | Displacement and bump maps | displacementMap, bumpMap | P1 | C |
| F3D-MAT-17 | Compressed texture formats: BC, ASTC, ETC2 through KTX2 with transcoding | CompressedTexture, KTX2Loader | P1 | D |

### 4.5 Lights and shadows (`penoos-ui-3d-light`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-LGT-01 | Ambient light | AmbientLight | P0 | A |
| F3D-LGT-02 | Hemisphere light (sky and ground colors) | HemisphereLight | P0 | A |
| F3D-LGT-03 | Directional light with target | DirectionalLight | P0 | A |
| F3D-LGT-04 | Point light with distance and decay | PointLight | P0 | A |
| F3D-LGT-05 | Spot light with cone, penumbra, decay, and target | SpotLight | P0 | A |
| F3D-LGT-06 | Rect area light with LTC tables | RectAreaLight | P2 | D |
| F3D-LGT-07 | Light probes (SH3 irradiance) and probe generation | LightProbe, LightProbeGenerator | P1 | D |
| F3D-LGT-08 | Projector light with texture | ProjectorLight | P2 | D |
| F3D-LGT-09 | IES profile spot light | IESSpotLight | P2 | D |
| F3D-LGT-10 | Directional shadows with PCF and PCF-soft filters, bias, normal bias, radius | DirectionalLightShadow | P0 | B |
| F3D-LGT-11 | Spot shadows | SpotLightShadow | P0 | B |
| F3D-LGT-12 | Point light cube shadows | PointLightShadow | P1 | C |
| F3D-LGT-13 | Variance shadow maps | LightShadow (VSM) | P1 | C |
| F3D-LGT-14 | Cascaded shadow maps for large outdoor scenes | CSM | P1 | D |
| F3D-LGT-15 | Sun light with sky-driven direction | SunLight | P2 | D |

### 4.6 Cameras (`penoos-ui-3d-camera`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-CAM-01 | Perspective camera (fov, aspect, near, far, zoom, view offset) | PerspectiveCamera | P0 | A |
| F3D-CAM-02 | Orthographic camera | OrthographicCamera | P0 | A |
| F3D-CAM-03 | Cube camera for environment capture | CubeCamera | P1 | C |
| F3D-CAM-04 | Array camera for split views and multiple viewports | ArrayCamera | P1 | D |
| F3D-CAM-05 | Stereo camera pair for anaglyph and parallax views | StereoCamera | P2 | D |
| F3D-CAM-06 | Sub-pixel jitter for temporal anti-aliasing | camera.setViewOffset | P1 | D |
| F3D-CAM-07 | Frustum culling against layers and per-object flags | Frustum, frustumCulled | P0 | B |
| F3D-CAM-08 | Projection matrices from XR view poses (asymmetric fov) | WebXRManager | P0 (web XR, D) | D |

### 4.7 Controls (`penoos-ui-3d-controls`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-CTL-01 | Orbit controls: rotate, pan, zoom, damping, polar and azimuth limits, target, auto-rotate | OrbitControls | P0 | A |
| F3D-CTL-02 | Frame and reset: fit a bounding box or selection, reset to the saved pose | Box3, OrbitControls.reset | P0 | A |
| F3D-CTL-03 | Map controls (pan on the ground plane, zoom to cursor) | MapControls | P1 | A |
| F3D-CTL-04 | Trackball controls with no up-axis limit | TrackballControls | P1 | B |
| F3D-CTL-05 | Arcball controls (drag rotates around a sphere) | ArcballControls | P2 | B |
| F3D-CTL-06 | Fly controls (six-degree movement with speed and roll) | FlyControls | P1 | B |
| F3D-CTL-07 | First-person controls (walk with eye height, look, gravity hook) | FirstPersonControls | P1 | B |
| F3D-CTL-08 | Pointer lock controls (mouse look with capture) | PointerLockControls | P1 | B |
| F3D-CTL-09 | Drag controls to move objects on a plane, with hover and drag events | DragControls | P1 | B |
| F3D-CTL-10 | Transform gizmo (translate, rotate, scale) with snapping and axis or plane selection | TransformControls | P1 | C |
| F3D-CTL-11 | Teleport and snap-turn locomotion for XR | (custom) | P1 | D |
| F3D-CTL-12 | Every control is driven by actions from `penoos-ui-3d-input` (§5.3), so one control works with mouse, touch, pen, keyboard, and gamepad | (custom) | P0 | A |

### 4.8 Input (`penoos-ui-3d-input`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-INP-01 | Pointer events for mouse and pen with buttons, pressure, and tilt | (DOM pointer events) | P0 | A |
| F3D-INP-02 | Multi-touch with tracked contacts, pinch zoom, two-finger pan, two-finger rotate | (DOM touch events) | P0 | A |
| F3D-INP-03 | Keyboard mapping with modifiers and repeat, and focus order through selectable nodes | (DOM key events) | P0 | A |
| F3D-INP-04 | Action map: named actions bound to devices, user rebinding, conflict detection | (custom) | P0 | A |
| F3D-INP-05 | Gesture recognizer: tap, double tap, long press, drag, swipe, pinch, rotate with thresholds | (custom) | P0 | B |
| F3D-INP-06 | Gamepad (standard mapping), with dead zones and axis curves | Gamepad API | P1 | B |
| F3D-INP-07 | Device orientation as a look input, with a permission step | DeviceOrientationControls | P1 | B |
| F3D-INP-08 | XR controllers and hands as pointer, select, squeeze, and joint inputs | WebXRManager | P0 (XR, D) | D |
| F3D-INP-09 | Voice commands through `penoos-ui-speech-api` mapped to actions | (custom) | P2 | D |
| F3D-INP-10 | Input recording and replay with timestamps (used by tests and debugging) | (custom) | P1 | D |
| F3D-INP-11 | Pointer capture, cancel on blur, and no input lost during a frame | (custom) | P0 | A |

### 4.9 Animation (`penoos-ui-3d-animation`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-ANM-01 | Keyframe tracks for number, vector, quaternion, color, bool, and string values | KeyframeTrack family | P0 | C |
| F3D-ANM-02 | Interpolation: discrete, linear, cubic spline, quaternion slerp | Interpolant family | P0 | C |
| F3D-ANM-03 | Clips with duration, trimming, and rescaling; clip creation from keyframe lists | AnimationClip, AnimationUtils | P0 | C |
| F3D-ANM-04 | Actions with play, pause, stop, time scale, weight, loop modes (once, repeat, ping-pong), and clamp | AnimationAction | P0 | C |
| F3D-ANM-05 | Mixer with crossfade, warp, and synchronization of actions; finished and loop events | AnimationMixer | P0 | C |
| F3D-ANM-06 | Property binding by node name and path, with a binding cache | PropertyBinding, PropertyMixer | P0 | C |
| F3D-ANM-07 | Morph target weights animated by clips | morphTargetInfluences | P0 | C |
| F3D-ANM-08 | Skeleton and skinned mesh with CPU joint matrices; GPU skinning as a pipeline option | Skeleton, SkinnedMesh, Bone | P0 | C |
| F3D-ANM-09 | Cyclic coordinate descent IK with per-joint limits | CCDIKSolver | P1 | C |
| F3D-ANM-10 | FABRIK IK for chains | (custom, P2 in three.js ecosystem) | P2 | D |
| F3D-ANM-11 | Timeline: sequence clips, camera moves, and UI events; shared with the PDF viewer transitions (see [13](./13-pdf-subsystem.md)) | (custom) | P1 | C |
| F3D-ANM-12 | Tweens with easing curves for values not in clips | (custom) | P1 | C |
| F3D-ANM-13 | Animation time comes from the frame loop; paused scenes do not advance | Clock | P0 | C |

### 4.10 Physics (`penoos-ui-3d-physics`)

three.js has no physics in core. The reference column points to the Rapier integration that its examples use. The physics engine is `rapier3d` behind the adapter (OQ-3D-03). The adapter owns no world state that the scene does not also expose.

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-PHY-01 | Rigid bodies: dynamic, fixed, kinematic position-based and velocity-based | (addon: Rapier) | P0 | C |
| F3D-PHY-02 | Colliders: box, sphere, capsule, cylinder, cone, convex hull, triangle mesh (static), heightfield, compound | (addon: Rapier) | P0 for box, sphere, capsule, convex; P1 for rest | C |
| F3D-PHY-03 | Material properties: friction, restitution, density, and collision groups | (addon: Rapier) | P0 | C |
| F3D-PHY-04 | Fixed-step simulation (60 Hz default) with render interpolation between steps | (custom) | P0 | C |
| F3D-PHY-05 | Synchronization of body transforms with scene nodes in both directions | (addon: Rapier) | P0 | C |
| F3D-PHY-06 | Forces, impulses, torques, and velocity on bodies | (addon: Rapier) | P0 | C |
| F3D-PHY-07 | Queries: ray cast, shape cast, overlap; results include node, distance, point, normal | (addon: Rapier) | P0 | C |
| F3D-PHY-08 | Collision and trigger (sensor) events with enter, stay, and exit | (addon: Rapier) | P0 | C |
| F3D-PHY-09 | Joints: fixed, revolute, prismatic, spherical | (addon: Rapier) | P1 | C |
| F3D-PHY-10 | Rope and spring joints | (addon: Rapier) | P2 | D |
| F3D-PHY-11 | Character controller: slopes, steps, ground snapping, and movement with collision | (addon: Rapier) | P1 | C |
| F3D-PHY-12 | Continuous collision detection for fast bodies | (addon: Rapier) | P1 | D |
| F3D-PHY-13 | Sleep and wake thresholds | (addon: Rapier) | P1 | C |
| F3D-PHY-14 | Determinism mode: fixed order, fixed step, and a seeded solver for tests and replay | (custom) | P1 | D |
| F3D-PHY-15 | Debug draw of colliders, contacts, and joints through `penoos-ui-3d-debug` | RapierHelper | P1 | C |

### 4.11 Audio (`penoos-ui-3d-audio`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-AUD-01 | Audio listener attached to the active camera | AudioListener | P0 | C |
| F3D-AUD-02 | Global (non-positional) audio with play, pause, stop, loop, offset, and playback rate | Audio | P0 | C |
| F3D-AUD-03 | Positional audio with pan (HRTF on web) and distance models: linear, inverse, exponential | PositionalAudio | P0 | C |
| F3D-AUD-04 | Directional cones (inner, outer, and outer gain) | PositionalAudio.setDirectionalCone | P1 | C |
| F3D-AUD-05 | Doppler effect | (Web Audio) | P2 | D |
| F3D-AUD-06 | Buses with volume per category (music, effects, voice) and mute | (custom) | P0 | C |
| F3D-AUD-07 | Analyser with frequency and waveform data for visualizers | AudioAnalyser | P1 | C |
| F3D-AUD-08 | Streamed media sources for long audio (no full decode) | (custom) | P1 | D |
| F3D-AUD-09 | Gesture unlock: audio starts only after a user action; the app is told when it is locked | AudioContext policy | P0 | C |
| F3D-AUD-10 | Reverb with convolution impulse response | (Web Audio ConvolverNode) | P2 | D |
| F3D-AUD-11 | Decoding for WAV, OGG, MP3, and AAC through the platform decoder (web) or a native decoder | AudioLoader | P0 | C |
| F3D-AUD-12 | Native audio output through a platform adapter (desktop first) | (custom) | P1 | E |

### 4.12 Loading and assets (`penoos-ui-3d-loader`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-LDR-01 | glTF 2.0 (`.glb` and `.gltf` with external buffers), with meshes, materials, skins, morph targets, animations, cameras, and lights | GLTFLoader | P0 | B |
| F3D-LDR-02 | glTF extensions in 1.x: `KHR_materials_unlit`, `KHR_texture_transform`, `KHR_materials_clearcoat`, `KHR_materials_sheen`, `KHR_materials_transmission`, `KHR_materials_iridescence`, `KHR_lights_punctual`, `EXT_meshopt_compression` (P1) | GLTFLoader plugins | P0 (base) / P1 (extensions) | B–D |
| F3D-LDR-03 | OBJ with MTL materials | OBJLoader, MTLLoader | P0 | B |
| F3D-LDR-04 | STL, ASCII and binary | STLLoader | P0 | B |
| F3D-LDR-05 | PLY (ASCII and binary) | PLYLoader | P1 | C |
| F3D-LDR-06 | Draco mesh compression for glTF | DRACOLoader | P1 | D |
| F3D-LDR-07 | KTX2 texture loading with Basis transcoding | KTX2Loader | P1 | D |
| F3D-LDR-08 | HDR (Radiance) and EXR environment maps | RGBELoader, EXRLoader | P1 | C |
| F3D-LDR-09 | Asset registry: id, source, SHA-256 when declared, size, reference count, eviction under memory pressure | Cache, LoadingManager | P0 | B |
| F3D-LDR-10 | Limits: file size, vertex count, texture size, node depth, and external URI policy; bounds-checked indices and accessors | (custom, see [14](./14-model-3d-renderer.md) §5) | P0 | B |
| F3D-LDR-11 | Progress events and a loading manager that groups requests | LoadingManager | P0 | B |
| F3D-LDR-12 | Parsing in a worker on web and a background thread on native; the main thread gets finished assets | (custom) | P0 | B |
| F3D-LDR-13 | Progressive glTF with coarse-first buffer requests and cancellation | (custom) | P1 | D |
| F3D-LDR-14 | Font loading (TrueType, OpenType) for text geometry | FontLoader | P1 | D |
| F3D-LDR-15 | Audio decoding through the audio crate | AudioLoader | P0 | C |
| F3D-LDR-16 | FBX, Collada, BVH, and USD import | FBXLoader, ColladaLoader, BVHLoader | P2 | E |
| F3D-LDR-17 | glTF export of the current scene | GLTFExporter | P2 | D |
| F3D-LDR-18 | OBJ, STL, PLY, and glTF export | OBJExporter, STLExporter, PLYExporter | P2 | D |

### 4.13 Rendering backends (`penoos-ui-3d-gfx`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-GFX-01 | Device and surface abstraction with resize, pixel ratio cap, and present | WebGLRenderer, WebGPURenderer | P0 | A |
| F3D-GFX-02 | WebGL2 backend (baseline on web, OQ-RND-03) | WebGLRenderer | P0 | A |
| F3D-GFX-03 | WebGPU backend (preferred on web when present) | WebGPURenderer | P0 | B |
| F3D-GFX-04 | Capability report: backend, limits, features (timestamp query, float render targets, compressed formats, multiview) | Info, WebGL/WebGPU capabilities | P0 | A |
| F3D-GFX-05 | Native backend on desktop: Metal, Vulkan, DX12, and GL, using the same device and render graph | (custom) | P1 | D |
| F3D-GFX-06 | Device lost and context lost recovery: rebuild resources, re-upload assets, and report to the app | (custom) | P0 | B |
| F3D-GFX-07 | Buffer, texture, sampler, and pipeline cache; release on unmount to avoid GPU leaks | (custom) | P0 | A |
| F3D-GFX-08 | Timestamp queries for pass timings where supported | WebGPUTimestampQueryPool | P1 | D |
| F3D-GFX-09 | Readback for picking and screenshots (async, does not stall the frame) | ReadbackBuffer, toDataURL | P0 | B |
| F3D-GFX-10 | Compute passes (WebGPU) for particles and GPGPU sorts | ComputeNode, GPGPU | P2 | E |
| F3D-GFX-11 | Multiview rendering for stereo XR | WebXRManager | P0 (XR, D) | D |
| F3D-GFX-12 | Shader compilation with validation and error reporting in the debug layer | (custom) | P0 | A |
| F3D-GFX-13 | Multisample anti-aliasing (MSAA) where supported | antialias option | P0 | A |

### 4.14 Pipelines and effects (`penoos-ui-3d-pipeline`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-PPL-01 | Render graph: declared passes and resources, transient targets reused between frames | (custom) | P0 | A |
| F3D-PPL-02 | Forward shading with the material models in §4.4 and the lights in §4.5 | Renderer | P0 | A |
| F3D-PPL-03 | Opaque, transparent (sorted), and overlay passes; render order and depth rules | renderOrder | P0 | A |
| F3D-PPL-04 | Shadow pass for each shadow-casting light (§4.5) | shadowMap | P0 | B |
| F3D-PPL-05 | Order-independent transparency | (custom, P1 in three.js) | P1 | D |
| F3D-PPL-06 | Background and environment pass (sky, cube, equirectangular) | Scene.background | P0 | A |
| F3D-PPL-07 | Tone mapping: linear, ACES filmic, AgX, neutral | toneMapping | P0 | B |
| F3D-PPL-08 | Anti-aliasing: FXAA and SMAA (post), MSAA (in pass) | (addon: effects) | P0 | B |
| F3D-PPL-09 | Bloom | UnrealBloomPass | P1 | C |
| F3D-PPL-10 | Outline pass for selected objects | OutlinePass, OutlineEffect | P1 | C |
| F3D-PPL-11 | Screen-space ambient occlusion | SAOPass, GTAOPass | P1 | D |
| F3D-PPL-12 | Temporal anti-aliasing with jitter from §4.6 | TAAPass | P1 | D |
| F3D-PPL-13 | Depth of field | BokehPass | P2 | D |
| F3D-PPL-14 | Color grading with 3D LUT | LUT pass | P1 | D |
| F3D-PPL-15 | Screen-space and planar reflections | SSRPass, Reflector | P2 | E |
| F3D-PPL-16 | Culling: frustum, occlusion (P2), layers; sorting by material and depth | Frustum | P0 | B |
| F3D-PPL-17 | Instancing and batching paths in the pipeline | InstancedMesh | P1 | D |
| F3D-PPL-18 | GPU skinning path and CPU fallback | SkinnedMesh | P0 | C |
| F3D-PPL-19 | Pick pass that renders object ids for exact picking | (custom) | P1 | B |
| F3D-PPL-20 | Clipping planes in shaders | clipping | P1 | D |
| F3D-PPL-21 | Stereo and multiview passes for XR | WebXRManager | P0 (XR, D) | D |
| F3D-PPL-22 | Frame loop: demand-driven; runs only when the scene, camera, or an animation changes | (custom) | P0 | A |
| F3D-PPL-23 | Post-processing chain with pass order declared in the graph | EffectComposer | P1 | C |

### 4.15 XR (`penoos-ui-3d-xr`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-XR-01 | Feature detection for immersive VR and AR sessions; the XR button is disabled with a reason when unsupported | navigator.xr | P0 | D |
| F3D-XR-02 | Session request from a user gesture only; session start, end, and visibility change events | XRSession | P0 | D |
| F3D-XR-03 | Reference spaces: viewer, local, local-floor, bounded-floor, unbounded | XRReferenceSpace | P0 | D |
| F3D-XR-04 | View poses to camera arrays with asymmetric projections (§4.6, F3D-CAM-08) | WebXRManager | P0 | D |
| F3D-XR-05 | Projection and multiview layers, with a fallback to a single layer | XRProjectionLayer | P0 | D |
| F3D-XR-06 | Controllers: target ray, grip pose, select, squeeze, and gamepad | XRInputSource | P0 | D |
| F3D-XR-07 | Hand tracking: 25 joints per hand and pinch and grip gestures | XRHand | P1 | D |
| F3D-XR-08 | Hit testing against real surfaces for AR placement | XRHitTestSource | P1 | D |
| F3D-XR-09 | Anchors, plane detection, and light estimation | XRAnchor, XRPlane | P2 | D |
| F3D-XR-10 | Depth sensing for occlusion | WebXRDepthSensing | P2 | E |
| F3D-XR-11 | Comfort: teleport and snap turn locomotion, vignette on movement, height calibration | (custom) | P1 | D |
| F3D-XR-12 | Non-XR fallback: the same scene runs as a 2D view with the same controls | (custom) | P0 | D |
| F3D-XR-13 | Native OpenXR on desktop and Android VR headsets | (none) | P2 | E |
| F3D-XR-14 | Native ARKit (iOS) and ARCore (Android) with the same API | (none) | P2 | E |
| F3D-XR-15 | Camera permission for AR and sensor permission for orientation, requested through the platform port (see [12](./12-web-apis-extended.md)) | (custom) | P0 | D |

### 4.16 Debugging, logging, and diagnostics (`penoos-ui-3d-debug`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-DBG-01 | Logging by category (`gfx`, `pipeline`, `loader`, `anim`, `physics`, `audio`, `input`, `xr`, `controls`) and by level (error, warn, info, debug, trace) | console logs | P0 | A |
| F3D-DBG-02 | Structured events with timestamps, ids, and fields; sinks for the web console, native stderr, and a ring buffer | (custom) | P0 | A |
| F3D-DBG-03 | Log control at run time: change categories and levels without a reload | (custom) | P1 | B |
| F3D-DBG-04 | Compile-time removal of debug code in release builds (feature flag `3d-debug`) | (custom) | P0 | A |
| F3D-DBG-05 | Stats overlay: frame time, fps, draw calls, triangles, textures, buffers, memory per asset | Stats.js | P0 | A |
| F3D-DBG-06 | GPU timings per pass where timestamp queries exist | Info, TimestampQueryPool | P1 | D |
| F3D-DBG-07 | Scene inspector: tree, selected node properties, edit transforms and material values live | three.js Inspector | P1 | C |
| F3D-DBG-08 | Helpers: axes, grid, polar grid, bounding box, camera, light, skeleton, arrow, plane, vertex normals and tangents | AxesHelper and related | P0 for axes, grid, bounding box; P1 for rest | A–C |
| F3D-DBG-09 | Physics debug draw (colliders, contacts, joints) | RapierHelper | P1 | C |
| F3D-DBG-10 | Trace export in Chrome trace format for frame, load, and simulation spans | (custom) | P1 | D |
| F3D-DBG-11 | Frame capture to PNG and a per-frame draw list dump | toDataURL | P0 | B |
| F3D-DBG-12 | Validation errors from the GPU layer, captured with the shader and resource name | (custom) | P0 | A |
| F3D-DBG-13 | Input and frame recording for replay (links to F3D-INP-10) | (custom) | P1 | D |
| F3D-DBG-14 | Memory report: asset registry, GPU buffers and textures, and the leak check on unmount | (custom) | P1 | D |
| F3D-DBG-15 | Overdraw, wireframe, and normals debug view modes | (custom) | P1 | C |
| F3D-DBG-16 | Privacy: asset URLs are logged without query strings; no pixel data is logged | (custom) | P0 | A |

### 4.17 Components and framework integration (`penoos-ui-3d-view`)

| ID | Feature | three.js | Priority | Stage |
|----|---------|----------|----------|-------|
| F3D-VIW-01 | `SceneView`: a canvas bound to a scene signal, a camera signal, and a size signal; fine-grained updates | (none) | P0 | A |
| F3D-VIW-02 | Resize observer, device pixel ratio with cap, and battery saver scale | (none) | P0 | A |
| F3D-VIW-03 | Visibility pause: rendering stops when the canvas is hidden or off screen | (none) | P0 | B |
| F3D-VIW-04 | `ModelViewer`: loads a glTF or OBJ with progress, requires a text alternative, offers reset, pause, and auto-rotate controls | model-viewer (Google) | P0 | B |
| F3D-VIW-05 | Loading, error, and empty states as slots, with the error message surfaced | (none) | P0 | B |
| F3D-VIW-06 | Picking events with node id, distance, point, and normal; hover and focus events | Raycaster | P0 | B |
| F3D-VIW-07 | Accessibility: outline of selectable nodes, keyboard operation, selection that does not rely on color, reduced motion stops auto-motion, flash check | (none; see [14](./14-model-3d-renderer.md) §10) | P0 | B |
| F3D-VIW-08 | `XrButton`: enters VR or AR, with the disabled reason when unsupported | VRButton, ARButton | P0 | D |
| F3D-VIW-09 | Theming through tokens: background, outline, and focus colors from [19](./19-theming-and-configuration.md) | (none) | P1 | C |
| F3D-VIW-10 | Server rendering of static thumbnails through the software rasterizer (OQ-RND-02) | (none) | P2 | D |

### 4.18 Platform API additions (`penoos-ui-web-api`)

| ID | Feature | Priority | Stage |
|----|---------|----------|-------|
| F3D-WAP-01 | Web Audio module: contexts, nodes, panners, buffers, gain, unlock state | P0 | C |
| F3D-WAP-02 | WebXR module: session, reference spaces, frames, layers, input sources, hit test | P0 | D |
| F3D-WAP-03 | Gamepad module: connection events and polling without busy loops | P1 | B |
| F3D-WAP-04 | Device orientation and motion with permission request | P1 | B |
| F3D-WAP-05 | Pointer lock and fullscreen modules | P1 | B |
| F3D-WAP-06 | WebCodecs video frame import for video textures | P1 | D |
| F3D-WAP-07 | Wake lock while a session plays | P2 | D |

## 5. Rendering, input, and platform design

### 5.1 Backend choice

| Target | Backend (1.x) | Notes |
|--------|---------------|-------|
| Web, WebGPU available | WebGPU | Preferred. Timestamp queries and compute when present. |
| Web, WebGPU missing | WebGL2 | Baseline (OQ-RND-03). No compute, no multiview unless the extension exists. |
| Desktop (GTK, desktop, macOS, Windows, Linux) | GPU via one device layer (Metal, Vulkan, DX12, GL) | Stage D (F3D-GFX-05). CPU software path for tests and thumbnails only. |
| Android and iOS | Deferred to the native host plan | Stage E, with XR. |
| SSR and tests | None (math, scene, and loader only) | Thumbnails use the software rasterizer (OQ-RND-02). |

Recommendation (OQ-3D-02): use `wgpu` as the single device layer. It provides WebGPU on the web, a WebGL2 fallback, and the native backends. This removes most of the backend effort in §8 (about 8 person-weeks). The cost is a larger wasm bundle and a dependency that must pass the policy in [ADR-003](./adr/ADR-003-dependency-policy.md). The bundle size is measured in the first spike, with a budget set before the choice is final.

### 5.2 Render graph

```mermaid
flowchart LR
    SH[Shadow passes] --> OP[Opaque pass]
    DEP[Depth prepass, optional] --> OP
    BG[Background] --> OP
    OP --> TR[Transparent pass, sorted or OIT]
    TR --> PP[Post chain: bloom, SSAO, TAA, DOF, LUT, tone map, AA]
    PP --> OV[Overlay: gizmos, helpers, debug]
    OV --> OUT[Present or readback]
```

Passes declare the resources they read and write. The graph allocates transient targets, reuses them across frames, and skips passes whose inputs did not change.

### 5.3 Input model

Every device sends events to `penoos-ui-3d-input`, and the input crate maps them to named actions. Controls and the picker read actions, not devices.

| Action | Mouse | Pen | Touch | Keyboard | Gamepad | XR controller | Device orientation |
|--------|-------|-----|-------|----------|---------|---------------|--------------------|
| Orbit or look | Left drag | Drag | One-finger drag | Arrow keys | Right stick | Thumbstick | Tilt |
| Pan | Right drag or Shift+left drag | Two-button drag | Two-finger drag | Shift+arrows | Left stick | Thumbstick with grip | n/a |
| Zoom | Wheel | Pen barrel gesture (P2) | Pinch | +, - | Triggers | Thumbstick up and down | n/a |
| Pick or select | Click | Tap | Tap | Enter on focused node | A button | Trigger | n/a |
| Move focus through nodes | n/a | n/a | n/a | Tab, Shift+Tab | D-pad | n/a | n/a |
| Frame selection | Double click | Double tap | Double tap | F | Y button | Grip plus trigger | n/a |
| Reset view | n/a | n/a | n/a | R | Start button | Menu button | n/a |
| Fly or walk | n/a | n/a | n/a | WASD | Left stick | Thumbstick | n/a |
| Release pointer lock | n/a | n/a | n/a | Escape | n/a | n/a | n/a |

Rules:

- Every action has a keyboard path (WCAG 2.1.1). Pointer-only actions are not allowed.
- Gesture thresholds (drag distance, long-press time) are configurable and respect the platform's reduced-motion and touch target settings.
- Input is recorded with timestamps when debug recording is on (F3D-INP-10). Recordings contain no personal data and are off by default.

### 5.4 Platform adapters

Each external API sits behind a port in `penoos-ui-platform`, with a fake for tests. The table lists what exists today.

| Capability | Port today | Needed |
|-----------|------------|--------|
| Pointer, keyboard, timers, clock | Yes (`Pointer`, `Keyboard`, `Timers`, `Clock` in `penoos-ui-platform`) | Reused by input |
| Audio | No | `penoos-ui-web-api` audio module and a native adapter |
| WebXR | No | `penoos-ui-web-api` XR module, native adapters later |
| Gamepad, orientation, pointer lock | No | `penoos-ui-web-api` modules |
| Canvas and WebGL2 | Partial (`penoos-ui-webgl-api`, CPU fallback contract) | Replaced or extended by the device layer (§5.1) |
| WebCodecs | No | Video texture adapter |

## 6. Pipelines

### 6.1 Frame pipeline

```mermaid
sequenceDiagram
    participant Dev as Devices
    participant In as penoos-ui-3d-input
    participant Ctl as penoos-ui-3d-controls
    participant Anm as penoos-ui-3d-animation
    participant Phy as penoos-ui-3d-physics
    participant Core as penoos-ui-3d-core
    participant Ppl as penoos-ui-3d-pipeline
    participant Gfx as penoos-ui-3d-gfx
    Dev->>In: events
    In->>Ctl: actions
    Ctl->>Core: camera pose
    Anm->>Core: sampled values
    Phy->>Core: body transforms (fixed steps, then interpolate)
    Core->>Ppl: dirty subtrees, world matrices
    Ppl->>Gfx: passes, draw calls
    Gfx-->>Ppl: readback (async, next frame)
```

The loop runs only when something changed: an input action, an active animation or simulation, a resize, or an XR frame. A static scene stops the loop (see [14](./14-model-3d-renderer.md) §9).

### 6.2 Asset pipeline

fetch (through the app's policy) → size check → decode in a worker → validate (indices, accessors, limits) → build geometry and BVH → upload through the device layer → register in the asset registry → emit a loaded event. Cancellation is allowed at every step before upload. A failed step reports the asset URL without query strings (F3D-DBG-16).

### 6.3 Audio pipeline

decode (platform or native) → buffer cache → source node → panner (positional) → bus gain → analyser (optional) → output. Output starts only after the gesture unlock (F3D-AUD-09).

### 6.4 XR pipeline

session request (user gesture) → reference space → per frame: view poses → camera arrays → multiview pass → submit layer → input sources → controls and actions. A lost session releases the frame loop and keeps the scene state.

## 7. Implementation stages

Stages match doc 14 §14. Roadmap phases are in [10](./10-roadmap.md) §Phase 12 to 14. The exit gate of each stage is a runnable example plus tests.

| Stage | Scope (feature IDs) | Roadmap phase | Exit gate |
|-------|---------------------|---------------|-----------|
| A. Foundation | Math (§4.1 A items), core scene, primitives, cameras, Basic, Standard, Phong, Lambert, lights (ambient, hemisphere, directional, point, spot), WebGL2 device, forward pass, orbit controls, pointer and keyboard input, action map, logging, stats overlay, `SceneView` | 12 | `examples/3d-basic` runs on WebGL2 with mouse, touch, and keyboard; golden image matches |
| B. Models and interaction | glTF, OBJ, STL, asset registry, limits, worker loading, BVH, picking, WebGPU device, device-lost recovery, shadows (directional and spot), textures and samplers, gestures, first-person, fly, pointer lock, `ModelViewer`, accessibility contract | 12 | Khronos reference models load and render on WebGL2 and WebGPU; keyboard and reduced-motion checks pass |
| C. Motion, physics, sound | Animation (tracks, mixer, skinning, morph, CCD IK, timeline), physics (rigid bodies, colliders, queries, events, fixed step, character controller), spatial audio, PMREM environment, bloom and outline, transform gizmo, scene JSON, debug draw, inspector | 13 | Physics determinism test passes; audio unlock test passes; `examples/3d-standard` runs (first part) |
| D. XR, scale, advanced rendering | WebXR VR and AR, hands, hit test, layers and multiview, instanced meshes, CSM, SSAO, TAA, DOF, LUT, Draco, KTX2, progressive loading, native desktop device, timestamps, trace export, memory report, `examples/3d-advanced` | 13 to 14 | XR emulator tests pass; 100k instanced meshes hold the frame budget (§10); native desktop passes conformance |
| E. Post-1.0 | Native OpenXR, ARKit, ARCore, FBX, Collada, USD, compute, SSR and planar reflections, depth sensing, native audio output, FABRIK | Post-1.0 | Research spike and ADR before each item |

Stage A needs no new platform API beyond the device layer, and it needs no decision beyond OQ-3D-02 and OQ-3D-08.

## 8. Effort and implementation estimate

### 8.1 Basis

- Calibration: the PDF subsystem (`penoos-ui-pdf-core`, `-render`, `-viewer`, `-services`) is about 31,000 lines across 23 patch releases (0.1.21 to 0.1.43), built with the same agent-plus-verification workflow. This 3D plan is roughly twice that size in lines.
- Estimates count tests and docs. They exclude review cycles that fall outside the team, and they assume one senior engineer who uses agents for bounded slices.
- Confidence: about ±40% on person-weeks, lower for XR and native GPU (Stage D and E).

### 8.2 Totals

| Group | Est. LOC | Est. person-weeks |
|-------|---------:|------------------:|
| Pure crates (math, core, geometry, material, light, camera, controls, input, animation, physics, audio, debug) | 33,000 | 40 |
| Loader | 5,500 | 6 |
| GPU and render (gfx, pipeline, xr) | 14,000 | 17 |
| View and platform API extension | 4,500 | 5.5 |
| Examples (basic 500, standard 1,500, advanced 2,500) | 4,500 | 6 |
| Conformance harness | 2,000 | 3 |
| **Total** | **≈ 63,500** | **≈ 78** |

Per-crate figures are in §3. Examples are counted separately in §9.

Wall-clock: about 78 person-weeks is roughly 18 months for one engineer. With two engineers working in parallel on separate crates (§3 lists disjoint file sets), the estimate is about 9 to 11 months, including integration.

### 8.3 Effect of the GPU decision

| Option | Device layer effort | Total |
|--------|--------------------:|------:|
| A. `wgpu` (recommended) | 6 person-weeks (gfx) | ≈ 78 person-weeks |
| B. Own WebGL2 and WebGPU bindings plus native backends | ≈ 14 person-weeks | ≈ 86 person-weeks |

### 8.4 Effect of the physics decision

Using `rapier3d` (OQ-3D-03) costs an adapter of about 3,000 lines. Writing a solver costs roughly 20 more person-weeks and is not recommended.

## 9. Example crates

Three example crates show basic, intermediate, and advanced use. Each lives in `examples/`, is a workspace member, and is built and tested in CI (see [29](./29-project-structure-plan.md) §2). Each has a `README.md`, and any unfinished scope goes in its `docs/known-limits.md`.

| Crate | Level | Features shown | Input | Target | Est. LOC |
|-------|-------|----------------|-------|--------|---------:|
| `examples/3d-basic` | Basic | Primitives, Standard material, ambient and directional light, orbit controls, click picking, stats overlay, reset and frame | Mouse, touch, keyboard | Web (WebGL2 and WebGPU), desktop | 500 |
| `examples/3d-standard` | Intermediate | glTF model with PBR and textures, shadows (spot and directional), environment map, animation clips with mixer, skinned character, physics stack with raycast drop, spatial sound, first-person mode, gamepad, inspector, debug overlay | Mouse, touch, keyboard, gamepad | Web, desktop | 1,500 |
| `examples/3d-advanced` | Advanced | 100k instanced meshes with culling, CSM, bloom, SSAO, TAA, Draco and KTX2 loading in a worker with progressive LODs, character controller with IK, WebXR VR and AR placement with hit test, trace export, input replay | All devices, XR controllers and hands | Web (WebXR and WebGPU), desktop | 2,500 |

Each example has a test that runs it headless and checks the frame budget and the first frame against a golden image (§11). The advanced example runs XR through the emulator in tests and on a real headset in manual QA.

## 10. Performance, energy, and safety budgets

| Budget | Target | Measured in |
|--------|--------|-------------|
| Frame time, 1 M triangles with shadows, mid-range laptop | 16.6 ms | `penoos-ui-bench` |
| Frame time, 300 k triangles, mid-range phone | 33 ms | `penoos-ui-bench` |
| Instanced 100 k meshes with culling (advanced example) | 16.6 ms | `examples/3d-advanced` test |
| Physics step, 1,000 dynamic bodies | 4 ms per fixed step | `penoos-ui-3d-physics` bench |
| glTF load, 10 MB binary, decoded in a worker | Main thread blocked under 5 ms per chunk | `penoos-ui-3d-loader` bench |
| Idle energy: no frames while the scene and the input are static | 0 frames per second | Frame counter test |
| GPU memory per app | Configurable; default 512 MB | `penoos-ui-3d-debug` memory report |

Rules: no allocation in the frame path after warm-up (pools for transforms, draw lists, and uniforms); no per-frame string work; logging in release is compile-time removed (F3D-DBG-04); the loop stops when idle.

## 11. Testing

| Layer | Test type | Source of truth |
|-------|-----------|-----------------|
| Math | Property tests (transforms, quaternion interpolation, ray and AABB intersection); fixtures generated once with three.js in Node and stored under `tests/fixtures/3d/math/` | three.js math results |
| Scene and geometry | Unit tests for dirty propagation, layers, normals, tangents, and primitive counts | Spec and hand-checked cases |
| Loader | Khronos sample models (license checked), malformed corpus, fuzz targets for glTF, OBJ, STL, and KTX2 | Khronos glTF-Sample-Assets |
| Materials and lights | Shader validation tests; golden images per backend at fixed poses with tolerance | Reference renders from three.js at the same pose |
| Animation | Sampled values at known times; mixer crossfade invariants | Spec |
| Physics | Determinism (same inputs, same state); energy and penetration bounds; query correctness | Rapier test scenes |
| Audio | Unlock state; panner parameters; the bus graph built in the test double | Port fake |
| Input | Recorded sequences per device; action map conflicts; keyboard-only path for every action | Input replays (F3D-INP-10) |
| XR | Emulator session tests; reference space and view pose tests; fallback when unsupported | WebXR emulator |
| Debug | Log levels by category; ring buffer size; release build has no debug code | Build check |
| Accessibility | Keyboard-only, reduced motion, text alternative, flash frequency | [15](./15-quality-security-accessibility.md), `penoos-ui-a11y-check` |
| Security | Limits enforced (size, vertices, textures, depth, URI policy); fuzzed inputs never panic | `penoos-ui-security-tests` |

Browser tests run with headless Chrome, as for the PDF services (`PATH="$HOME/.local/bin:$PATH" cargo test -p <crate> --target wasm32-unknown-unknown`).

## 12. Decisions and recommendations

These items are recorded in [20](./20-decisions-and-open-questions.md) §3 (Epic 9). Each has a recommended answer. Stage A can start after OQ-3D-02 and OQ-3D-08 are decided.

| ID | Question | Recommendation |
|----|----------|----------------|
| OQ-3D-02 | GPU device layer: `wgpu` or own WebGL2 and WebGPU bindings | `wgpu` (see §5.1), after a bundle-size spike. Record as ADR-005. |
| OQ-3D-03 | Physics engine | `rapier3d` behind `penoos-ui-3d-physics`, pinned, with a license check. |
| OQ-3D-04 | glTF parser | The `gltf` crate for parsing, with our own validation and limits. Our own parser was used for PDF because PDF needs byte-range loading, which glTF does not need. |
| OQ-3D-05 | Audio backend | Web Audio on web through `penoos-ui-web-api`; `cpal` for native output (stage E). |
| OQ-3D-06 | Native XR | Defer to stage E. OpenXR first (desktop and Android headsets), then ARKit and ARCore. |
| OQ-3D-07 | Text geometry font parser | Extract the TrueType and OpenType parser from `penoos-ui-pdf-core` into a shared `penoos-font` crate in the core layer, so PDF and 3D use one implementation. |
| OQ-3D-08 | Roadmap fit | Keep phases 12 to 14 as the framework of record and add a 3D track: each stage in §7 maps to one phase. The 6-week phase length in [10](./10-roadmap.md) does not fit the estimate in §8, so the phase lengths need to be revised. Confirm before stage B. |
| OQ-3D-09 | Logging | `tracing` as the event API in pure crates, with sinks in the debug crate, and no subscriber in library code. |
| OQ-3D-10 | "Speculation" in the feature request | Read as specular and reflection features: specular highlight models, physical specular, environment reflections (PMREM), planar and screen-space reflections. Confirm the reading with the user before stage C. |

## 13. Risks

| Risk | Likelihood | Impact | Mitigation |
|------|-----------|--------|------------|
| Bundle size from `wgpu` and `rapier3d` on the web | Medium | High | Measure in the first spike; set the budget before OQ-3D-02 closes; feature-gate the physics and XR crates |
| Device-specific WebGPU and WebGL2 differences | High | Medium | One conformance scene per backend; golden images in CI |
| XR hardware is needed for full tests | High | Medium | Emulator in CI; a manual QA checklist per device before a release |
| Physics determinism across platforms (floating point, threads) | Medium | Medium | Determinism mode (F3D-PHY-14); single-threaded physics on web |
| Scope creep toward three.js parity | High | High | This plan's P0, P1, P2 rule; features beyond P1 need a stage slot |
| Accessibility of 3D content | High | High | Accessibility contract in F3D-VIW-07 and §5.3; tests gate each stage |
| Memory leaks through GPU resources | Medium | High | Release on unmount (F3D-GFX-07); memory report (F3D-DBG-14) |
| Roadmap slip from the 1.x train | Medium | Medium | Stage gates (§7); P2 items move out of 1.x without changing the stages |

## 14. Known limits

Every feature not yet implemented is a known limit of its owning crate, with the same IDs as the catalog (§4). When a crate is created, its limits file lists them with priorities. Until then, the existing `penoos-ui-3d-core` limits file (KL-3D-01 to KL-3D-14) is the record for the 3D track. This plan is the source for those limits.

## 15. Change log for this document

- 0.1.0 (2026-12-02): first version. Feature catalog (§4), crate plan (§3), stages (§7), estimate (§8), decisions (§12).
