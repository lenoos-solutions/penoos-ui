# 18 — Rendering and Displays

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

This document designs how Penoos UI draws pixels and how it uses displays. It covers the GPU and CPU rendering backends, WebGL and WebGPU on the web, parallelism and frame pacing that prevent jank, high-resolution and multi-monitor output, screen capture and sharing, shaders, and how a build chooses between a webview and a native renderer. The theme system that consumes these outputs is in [19](./19-theming-and-configuration.md). Decisions and open questions are listed in [20](./20-decisions-and-open-questions.md).

## 1. Goals and non-goals

| Goal | Measure | Priority |
|------|---------|----------|
| No dropped frames during normal UI updates | 99% of frames under the budget on a mid-range device (see §5) | P0 |
| Fluent motion (animations, scrolling, flip pages) | Input-to-paint latency under one frame plus compositor time | P0 |
| Sharp output on HiDPI and very large canvases | Output matches device pixels; large canvases rendered in tiles | P0 |
| Same scene on every backend | Golden-image tests within a tolerance per backend (§9) | P1 |
| Multi-monitor and window placement | Per-monitor DPI and refresh rate handled | P1 |
| Screen capture and sharing | Capture a window, screen, or region with user consent | P1 |
| Energy-aware rendering | Idle surfaces stop drawing; frame rate drops when hidden (R15 in [11](./11-recommendations-and-decisions.md)) | P0 |
| Non-goals | Game engine features such as physics, scripting, or a full editor | Out of scope |

## 2. Rendering backends

Penoos UI renders through one internal trait, `RenderBackend`. The UI layer produces a display list (rectangles, text runs, images, paths, clips, and shader quads). The backend turns that list into pixels. This keeps components independent of the graphics API.

| Backend | Used for | Source of pixels | Priority |
|---------|----------|------------------|----------|
| DOM and CSS | Web CSR and SSR output (default web path) | Browser compositor | P0 |
| Canvas 2D | Web canvas component and the PDF page surface fallback | Browser | P0 |
| WebGL2 | Web GPU-accelerated scenes and the 3D renderer fallback | Browser GPU | P0 |
| WebGPU | Web GPU path when available (preferred over WebGL2 for compute and new shaders) | Browser GPU | P1 |
| wgpu (Vulkan, Metal, DX12, GL) | Native GTK, desktop, Android, and iOS GPU rendering | Native GPU | P1 |
| CPU rasterizer | SSR thumbnails, headless tests, no-GPU devices, golden-image generation | CPU memory | P1 |

Notes:

- wgpu is the only GPU abstraction used for native targets. On the web, wgpu targets WebGPU and falls back to WebGL2, so one shader set and one render graph serve both.
- DOM output is the default for ordinary UI. Penoos UI does not draw text and controls through a GPU path unless a component asks for it. This keeps accessibility and text selection working (see [15](./15-quality-security-accessibility.md)).
- The CPU rasterizer is a required test oracle even when it is not a shipping path. Whether it ships in 1.0 is open question OQ-RND-02 in [20](./20-decisions-and-open-questions.md).

### 2.1 Backend selection

The backend is chosen in three steps:

1. **Build time**: Cargo features select which backends are compiled (`gpu-webgpu`, `gpu-webgl`, `gpu-wgpu`, `cpu-raster`). A feature that is not compiled cannot be selected at run time. This keeps binary size and dependency count low (D3 in [11](./11-recommendations-and-decisions.md)).
2. **Config time**: `penoos.toml` names a preferred order, for example `["webgpu", "webgl2", "cpu"]`. The default is set per target.
3. **Run time**: the runtime probes the device (adapter limits, context loss support, color space) and takes the first backend that passes. If a backend fails after start, the runtime tears it down, reports one diagnostic event, and re-creates the surface on the next backend. It does not crash.

## 3. Webview or native (selection rule)

The user chooses the host per application. The choice is made in configuration and can be overridden per build target.

| Host | What it is | Best for | Trade-off |
|------|------------|----------|-----------|
| Webview | The app renders with DOM and CSS inside the system webview (WebView2, WKWebView, WebKitGTK, Android WebView) | Forms, content, reuse of web code, quickest path to parity | Depends on each webview's features and performance |
| Native | The app renders with wgpu and native widgets or the Penoos paint path | Custom canvases, games-like UI, lowest latency, GTK-native look | Larger work per widget; more platform testing |
| Hybrid | Native shell with some views in a webview | Migration and mixed content | Two render paths to test |

Selection rule (for the decision register):

- The `[host]` table in `penoos.toml` sets `kind = "webview" | "native" | "hybrid"` (default `webview` for web-first projects, `native` for GTK-first projects).
- Components declare which hosts they support. A component that has no native implementation fails the build for `native` with a clear message, unless it is marked with a webview-only feature flag.
- The phasing follows D2 in [11](./11-recommendations-and-decisions.md): webview first (phase 8), then GTK native paint (phase 8 and 9), then Android and iOS.

## 4. Web rendering: WebGL and WebGPU

- **WebGL2** is the baseline for the web GPU path. It is supported widely and works in all the browsers the project targets.
- **WebGPU** is the preferred path when the browser exposes it. It gives compute shaders and cleaner validation. The runtime probes `navigator.gpu` and the adapter limits before it uses it.
- **Context loss** is handled on both paths. The renderer listens for `webglcontextlost` and `webglcontextrestored` (or the WebGPU device-lost promise). It releases handles, re-uploads resources from the asset registry, and redraws. Resources must be recreatable from the CPU side, so the asset registry keeps the source data for a short time.
- **OffscreenCanvas** lets rendering run in a worker, so the main thread only handles input and DOM updates. This is the main tool for preventing jank in heavy views such as the PDF page surface and the 3D viewer (see §6).
- **Canvas 2D** is used for simple drawing where GPU setup costs more than it saves. The runtime chooses it when the scene has fewer than a threshold of draw calls (tuned by benchmarks, §9).

## 5. Frame pacing and jank prevention

### 5.1 Budget

The target is 60 frames per second as the default, and 120 where the display reports it. At 60 fps, one frame has about 16.7 ms. The budget is split as follows:

| Stage | Budget at 60 fps | Notes |
|-------|------------------|-------|
| Input handling | 1 ms | Coalesced pointer and touch events |
| Reactive update (signals, effects) | 3 ms | Fine-grained updates only (D1 in [11](./11-recommendations-and-decisions.md)) |
| Layout and style (webview) or layout (native) | 4 ms | Avoid forced synchronous layout |
| Paint and composite | 6 ms | Display list build plus GPU submit |
| Slack | 2.7 ms | Browser and OS work |

### 5.2 Rules

- **Frame pacing with `requestAnimationFrame` or the display link** on native. Work is scheduled to the frame, not to timers.
- **Time slicing** for large updates. A list or table update that exceeds the budget is split across frames. The runtime exposes a `yield_frame()` helper.
- **Long-task guard**: any synchronous task over 50 ms is reported in the devtools timeline (see [08](./08-tooling-cli-devtools.md) §4) and fails the performance test in CI.
- **Coalesced input**: pointer move, wheel, and touch move are coalesced to one update per frame. Pointer down and up are not coalesced.
- **Interpolation**: animations are time based (monotonic clock), not frame count based, so slow frames do not slow motion.
- **Off-thread decode**: images, fonts, and PDF pages are decoded in workers (see §6).
- **Hidden surfaces stop**: when a window or tab is hidden, rendering stops and timers pause. This is the main energy rule (R15).

### 5.3 Fluent rendering

"Fluent" means the user sees smooth motion, not a fast frame rate alone. The runtime uses these measures:

- Keep the previous frame on screen until the next one is ready (double buffering on the GPU, no flashing blank surfaces).
- Use the compositor for transforms and opacity (`transform`, `opacity` on the web). Do not animate layout properties.
- Prefer one composited layer for each animated element. The layer count is limited by a budget checked in tests.
- For flip-book pages (see [13](./13-pdf-subsystem.md) §4), the page curl is rendered on the GPU from two cached page bitmaps, so it does not re-rasterize the PDF page for each frame.

## 6. Parallelism

| Work | Where it runs | Mechanism |
|------|---------------|-----------|
| UI updates and layout (web) | Main thread | Signals and DOM patches |
| PDF page parsing and rasterizing | Web Worker or native thread pool | Worker pool with a job queue; tiles are cancelled when the page leaves the viewport |
| 3D scene update (culling, skinning) | Worker or native thread pool | Data-parallel jobs; skinning on the GPU when available |
| Image and font decode | Worker or native thread pool | Decode once, cache the bitmap |
| Shader compile | Worker where the API allows; otherwise at build time | Precompiled shaders in the build output |
| Capture and encode (screen share) | Platform thread or worker | Capture API callback, then encode off the UI thread |

Web threads need `SharedArrayBuffer`. That requires cross-origin isolation (COOP and COEP headers). The dev server sets these headers. Production deployments must set them too. Where a host cannot set them, the runtime uses single-threaded workers with message passing. This is a documented limit, not a silent failure.

Native work uses a thread pool with a fixed size (the default is the number of physical cores minus one). The UI thread never waits on a worker. Results arrive as messages and are applied on the next frame.

Open question OQ-RND-04 (in [20](./20-decisions-and-open-questions.md)) covers whether the web build defaults to threads or to single-threaded workers.

## 7. High resolution and multi-display output

### 7.1 Resolution

- The backing store size is `css_size × device_pixel_ratio`. The runtime reads `devicePixelRatio` on the web, and the scale factor from the window or monitor natively. It re-reads these values on the `resize` and `resolutionchange` events.
- The maximum surface size is the smaller of the device's maximum texture size and a configured cap (default 8192 px per side). Larger content is drawn in tiles, and the tile size is set per backend.
- Large documents and images use mipmaps and tiled loading (see [13](./13-pdf-subsystem.md) §10 and [14](./14-model-3d-renderer.md)).
- Energy rule: a configured "power saver" mode caps the render scale (for example to 1.0 on battery). The cap is part of the render settings and is visible to the user.

### 7.2 Multiple monitors

| Platform | API | Notes |
|----------|-----|-------|
| Web | Window Management API (`getScreenDetails()`) | Requires the `window-management` permission; the app must ask (permission handling follows [12](./12-web-apis-extended.md) §1). Falls back to a single screen when denied |
| GTK and desktop | Monitor enumeration in the windowing layer (winit or GTK) | Per-monitor scale and refresh rate; windows can move between monitors |
| Android | `DisplayManager` and presentation API | Secondary displays used as presentation surfaces only |
| iOS | `UIScene` and external screen support | Secondary screen as external presentation |

Rules:

- A window reports its current monitor and scale. The runtime re-creates the surface when the scale changes.
- Presentation mode (see [17](./17-component-behavior.md) §2 and §9) can target a second screen. The target is chosen by the user, not automatically.

## 8. Screen capture and sharing

| Platform | API | Permission and consent |
|----------|-----|------------------------|
| Web | `getDisplayMedia()` for a screen, window, or tab; capture to `MediaStream` | The browser asks the user; the app cannot skip the picker |
| Desktop Linux | xdg-desktop-portal ScreenCast (PipeWire) | Portal dialog |
| Desktop macOS | ScreenCaptureKit | System permission |
| Desktop Windows | Windows.Graphics.Capture | System prompt |
| Android | MediaProjection | User consent dialog each session |
| iOS | ReplayKit (in-app and broadcast) | Explicit user start; broadcast needs an extension |

Rules:

- Capture always needs an explicit user action and a visible indicator while sharing. The runtime exposes a `ScreenShare` component that shows the indicator and a stop control.
- Captured frames are not stored unless the app asks for storage. Recording is a separate permission (see [12](./12-web-apis-extended.md)).
- The capture pipeline uses the GPU where the platform supports it (for example, a shared texture on native), and falls back to a CPU copy otherwise.
- Captured content is treated as sensitive input for logging: the runtime never logs frame content.

## 9. Shaders

- **Canonical language**: WGSL for WebGPU and wgpu. GLSL ES 3.00 for WebGL2 is generated from WGSL through `naga` (open question OQ-RND-05 covers whether the translation is built in or uses an external tool).
- **Validation**: shaders are validated at build time. Invalid shaders fail `penoos build`. This avoids runtime shader compile errors on user devices.
- **Precompilation**: shader modules are compiled at build time where the target allows (native pipelines, SPIR-V and MSL outputs). The web compiles at load time.
- **Uniforms and bindings**: a typed bind group layout generated from the shader reflection data. Mismatches are compile errors in Rust.
- **Safety**: user-supplied shaders run only in the GPU sandbox that the browser or OS provides. They have no file or network access. Shader code from untrusted content is rejected by default, and the app must opt in to custom shaders (see [15](./15-quality-security-accessibility.md) §3).
- **Themes**: theme tokens can feed shader uniforms (for example, a dark-mode background color). This is covered in [19](./19-theming-and-configuration.md).

## 10. Performance and testing

| Test | What it checks | Where |
|------|----------------|-------|
| Frame budget test | 95th percentile frame time under the budget for the reference scenes | CI on reference devices and a headless GPU |
| Golden image test | Each backend matches the CPU rasterizer within a per-backend tolerance | CI |
| Context loss test | Renderer recovers after a forced context loss | CI (web) and desktop harness |
| Multi-display test | Window moves between two monitors, scale change applied | Desktop harness |
| Capture test | Capture API returns frames, stop works, indicator is shown | Browser test and desktop harness |
| Energy test | Idle app with hidden windows draws zero frames | CI |

Benchmarks are kept in the repository and run in CI. A regression above 5% in a reference scene fails the build.

## 11. Dependencies

| Dependency | Use | Policy |
|------------|-----|--------|
| wgpu | Native GPU backend | Optional, behind `gpu-wgpu` |
| naga | Shader translation and validation | Build time only; not shipped in the app |
| web-sys and js-sys | WebGL2 and WebGPU bindings | Required for web builds |
| tiny-skia (or similar) | CPU rasterizer | Optional, behind `cpu-raster`; choice open (OQ-RND-02) |
| winit | Windowing and monitor enumeration on native | Optional, behind the native host |

Every dependency is behind a feature flag. The minimum web build uses only `web-sys` and `js-sys`.

## 12. Phasing

| Stage | Scope | Roadmap phase |
|-------|-------|---------------|
| A | DOM and Canvas 2D backends, frame pacing, HiDPI | 3–4 |
| B | WebGL2 backend, context loss, OffscreenCanvas | 8 (with 3D core) |
| C | WebGPU backend, wgpu native backend, multi-monitor | 8–9 |
| D | Screen capture and sharing, shader validation pipeline | 9–10 |
| E | CPU rasterizer as shipping path, tiled huge canvases | 11 and later (1.x) |

See [10](./10-roadmap.md) for the phase definitions and the new phase 15 that covers the rendering test suite.

## 13. Open questions

Each question is tracked in [20](./20-decisions-and-open-questions.md):

- OQ-RND-01: Whether `webview` or `native` is the default host for a new project. Decision: `webview` for web-first projects (Accepted).
- OQ-RND-02: Whether the CPU rasterizer ships in 1.0 or in 1.x.
- OQ-RND-03: Whether to require WebGPU for new 3D features or to keep WebGL2 as the baseline for all of 1.0.
- OQ-RND-04: Whether the web build defaults to threads (requires COOP and COEP) or to single-threaded workers.
- OQ-RND-05: Whether WGSL to GLSL translation is built in (naga) or uses an external tool.
- OQ-RND-06: Whether screen capture on iOS ships in 1.0 (ReplayKit broadcast needs an extension target).

## 14. Change log for this document

- 0.1.1 (2026-11-29): OQ-RND-01 accepted: `webview` is the default host for web-first projects (register 20 v0.10.0).
- 0.1.0 (2026-11-28): first draft covering rendering backends, host selection, frame pacing, parallelism, high resolution, multi-display output, screen capture, and shaders.
