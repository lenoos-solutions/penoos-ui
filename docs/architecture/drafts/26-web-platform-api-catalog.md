# Web Platform API Catalog

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.2      |
| Status       | Draft      |
| Last updated | 2026-11-29 |

This document lists the browser and platform APIs that Penoos UI should expose, one row each, with the Penoos module that wraps it, a priority tier, and a support note. It extends [04](./04-platform-and-web-apis.md) (DOM, events, fetch, WebSocket, WebRTC, storage, JSON, validation) and [12](./12-web-apis-extended.md) (canvas, cookie, SVG, location, navigation, speech, local AI, storage). Those topics are not repeated here; the tables link to them.

## 1. Rules for every API

- **Typed wrapper.** Each API is a Rust type with a trait for the platform call and a fake for tests (R2 in [20](./20-decisions-and-open-questions.md)). Application code depends on the facade `penoos`, not on the module (D5 in [02](./02-architecture-overview.md) §5).
- **Feature-gated.** Each API is a Cargo feature. An app enables only what it uses (dependency policy, D3). Unused APIs add no code.
- **Feature detection first.** Each wrapper returns `Unsupported` instead of throwing when the browser lacks the API. The UI shows a fallback. Support is checked at runtime, not only by user agent.
- **Permission and gesture rules.** APIs that need a user gesture or a permission (camera, location, notifications, clipboard read, screen capture, payment, WebAuthn) are called only from a user action. The wrapper returns a typed denial, never a silent failure.
- **Security.** Each API lists its trust boundary in §4. Input from the platform (files, clipboard, messages, sensors) is treated as untrusted and validated ([04](./04-platform-and-web-apis.md) §3.8, [15](./15-quality-security-accessibility.md) §3).
- **Support status.** The status column is checked against the Baseline data in the `web-features` npm package, version 3.48.0, on 2026-11-29. A row that says "Not Baseline" is not Baseline in that data set. Re-check each row against the pinned package version before implementation (OQ-API-01).

Tiers: **P0** needed for the 1.0 web target; **P1** in the 1.x train; **P2** optional module; **Watch** proposed or limited, no commitment.

## 2. Browser APIs by domain

### 2.1 Input, pointers, and interaction

| API | Penoos module | Tier | Support note (assessed) | Notes |
|-----|---------------|------|-------------------------|-------|
| Pointer Events | `penoos-input` | P0 | Baseline | Mouse, pen, touch through one model. Basis for gestures (see [27](./27-ui-directives-and-composables.md)). |
| Touch Events | `penoos-input` | P1 | Not Baseline (web-features 3.48.0) | Used only where Pointer Events lack data (multi-touch detail). |
| Mouse position and buttons | `penoos-input` | P0 | Baseline | Client, page, and offset coordinates. Reads through pointer events. |
| Touch information (contact, force, tilt) | `penoos-input` | P1 | Partial | Force and tilt are device-dependent; the API returns `None` when absent. |
| Keyboard API (`navigator.keyboard`) | `penoos-input` | P1 | Chromium | Layout map and lock. Falls back to `KeyboardEvent.code`. |
| Command shortcuts (keyboard) | `penoos-input` | P0 | Penoos utility | Shortcut registry in §3. |
| Clickaway detector | `penoos-input` | P0 | Penoos utility | Pointer and focus outside a node. Needed by menus and popovers. |
| Selection API | `penoos-text` | P1 | Baseline | Read and set ranges. Needed by the rich editor ([28](./28-rich-editor-and-onscreen-keyboard.md)). |
| Clipboard API | `penoos-clipboard` | P0 | Newly available (2024-06); read needs permission | Copy and paste with a text fallback. See §3.3. |
| Drag and Drop API | `penoos-dnd` | P1 | Baseline | Basis for drop zones ([07](./07-ui-components-and-styling.md) §11). |

### 2.2 Media, graphics, and rendering

| API | Penoos module | Tier | Support note (assessed) | Notes |
|-----|---------------|------|-------------------------|-------|
| Canvas 2D | `penoos-canvas` | P0 | Baseline | See [12](./12-web-apis-extended.md) §3. Thumbnail and render-to-canvas in §3.4. |
| WebGL 2 | `penoos-gpu` | P0 | Baseline | Backend in [18](./18-rendering-and-displays.md) §4. |
| WebGPU | `penoos-gpu` | P1 | Not Baseline (web-features 3.48.0) | Preferred when present. |
| Shaders (WGSL, GLSL) | `penoos-gpu` | P1 | Follows WebGPU and WebGL | See [18](./18-rendering-and-displays.md) §9. |
| SVG API | `penoos-svg` | P0 | Baseline | See [12](./12-web-apis-extended.md) §5. |
| CSS and style API (CSS Typed OM, `CSS.supports`, `@property`) | `penoos-style` | P1 | CSS Typed OM newly available (2026-11) | Typed reads and writes of custom properties. Used by tokens ([19](./19-theming-and-configuration.md)). |
| Color API (CSS Color 4 functions, `Color` object) | `penoos-color` | P1 | Partial | The name "Color API" is ambiguous. Penoos treats it as CSS Color 4 and `color-mix`, with a pure Rust color type (OQ-API-03). |
| Web Animations API | `penoos-animation` | P0 | Baseline | Animation and transition primitives ([27](./27-ui-directives-and-composables.md) §3). |
| Animation timing (`requestAnimationFrame`, `Animation` timeline) | `penoos-animation` | P0 | Baseline | Frame loop for `useAnimationFrame`. |
| Intersection Observer | `penoos-observe` | P0 | Baseline | Lazy load, infinite scroll, scroll-fire ([27](./27-ui-directives-and-composables.md) §2). |
| Resize Observer | `penoos-observe` | P0 | Baseline | Element size ([27](./27-ui-directives-and-composables.md) §3). |
| Fullscreen API | `penoos-display` | P1 | Not Baseline (web-features 3.48.0); check compat data before use | Presentation mode (OQ-CMP-01). |
| Document Picture-in-Picture | `penoos-display` | Watch | Chromium | Floating video or tool window. |
| Screen and Screen Orientation | `penoos-display` | P1 | Baseline | Size, DPR, orientation lock where allowed. Feeds [18](./18-rendering-and-displays.md) §7. |
| Screen Wake Lock | `penoos-display` | P1 | Newly available (2025-03) | Keeps the screen on during video or reading. Released on hide. |
| Screen Capture (`getDisplayMedia`) | `penoos-media` | P1 | Not Baseline (web-features 3.48.0) | Screen share ([18](./18-rendering-and-displays.md) §8). |
| Presentation API | `penoos-display` | Watch | Partial | Second-screen output. Not on iOS. |
| Remote Playback API | `penoos-media` | Watch | Partial | Cast to a device. Optional. |
| Ink API (`navigator.ink`) | `penoos-input` | Watch | Chromium, experimental | Low-latency pen. Pointer Events are the fallback. |
| Web Codecs | `penoos-media` | P1 | Not Baseline (web-features 3.48.0) | Frame decode for video and PDF thumbnails. |
| Printing (`print`, print CSS) | `penoos-print` | P1 | Baseline | Print styles and a print preview. |

### 2.3 Audio, speech, and sensors

| API | Penoos module | Tier | Support note (assessed) | Notes |
|-----|---------------|------|-------------------------|-------|
| Web Audio API | `penoos-audio` | P1 | Baseline | Graph for effects and analysis. |
| Audio element control (play, pause, load, volume, playback rate) | `penoos-audio` | P0 | Baseline | Audio controller in §3.5. Speed range depends on the browser. |
| Speech (TTS and ASR) | `penoos-speech` | P1 | TTS Baseline; ASR not Baseline (web-features 3.48.0) | See [12](./12-web-apis-extended.md) §8. |
| Sensor API (Generic Sensor, orientation, motion) | `penoos-sensor` | Watch | Partial; iOS needs permission | Motion for parallax ([27](./27-ui-directives-and-composables.md)). |
| Vibration API | `penoos-haptics` | P2 | Android only; no iOS | Haptic feedback is optional. |
| Geolocation API | `penoos-location` | P0 | Baseline | Wraps [12](./12-web-apis-extended.md) §6 with the §3.2 permission helper. |
| Battery, Network Information | `penoos-device` | Watch | Chromium only | Hints only; never a hard requirement. |

### 2.4 Network, data, and messaging

| API | Penoos module | Tier | Support note (assessed) | Notes |
|-----|---------------|------|-------------------------|-------|
| Fetch API | `penoos-net` | P0 | Baseline | See [04](./04-platform-and-web-apis.md) §3.3. |
| XMLHttpRequest | `penoos-net` | P2 | Baseline, legacy | Only for upload progress where Fetch streams are not available. |
| WebSocket API | `penoos-net` | P0 | Baseline | See [04](./04-platform-and-web-apis.md) §3.4. `useWebSocket` in [27](./27-ui-directives-and-composables.md) §4. |
| Server-Sent Events (`EventSource`) | `penoos-net` | P1 | Baseline | `useEventSource` in [27](./27-ui-directives-and-composables.md) §4. |
| WebRTC | `penoos-rtc` | P1 | Baseline | See [04](./04-platform-and-web-apis.md) §3.5. |
| Streams API (readable, writable, transform) | `penoos-stream` | P0 | Baseline | Upload and download progress, large file reads ([12](./12-web-apis-extended.md)). |
| Compression Streams API | `penoos-stream` | P1 | Baseline | gzip and deflate in the browser. Rust `flate2` on native. |
| Channel Messaging API (`MessageChannel`) | `penoos-worker` | P1 | Baseline | Typed ports between windows and workers. |
| Broadcast Channel API | `penoos-worker` | P1 | Baseline | `useBroadcastChannel` in [27](./27-ui-directives-and-composables.md) §4. |
| Web Workers | `penoos-worker` | P1 | Baseline | `useWebWorker` in [27](./27-ui-directives-and-composables.md) §4. Parallelism in [18](./18-rendering-and-displays.md) §6. |
| Service Worker API | `penoos-ui-pwa` | P0 | Baseline | Offline and cache for PWA ([10](./10-roadmap.md) M5). |
| Push API and Notifications API | `penoos-ui-pwa` | P1 | Baseline; iOS needs an installed web app | Permission first; the app gives the reason before asking. |
| Background Sync and Background Fetch | `penoos-ui-pwa` | P2 | Chromium only | No "Background Task API" name is used. Background work is a scheduler with a `setTimeout` fallback, and Background Sync is P2 (OQ-API-04). |
| Page Visibility API | `penoos-lifecycle` | P0 | Baseline | Pauses rendering and media when hidden ([18](./18-rendering-and-displays.md) §5.2). |
| Window focus and blur, `document.hasFocus` | `penoos-lifecycle` | P0 | Baseline | Window active or inactive state. |
| Network status (`online`, `offline`) | `penoos-net` | P0 | Baseline | Offline state, not connection quality. |
| URL API and URLSearchParams | `penoos-ui-router` | P0 | Baseline | Router parsing and query state ([05](./05-reactivity-router-state.md) §4). |
| Navigation API | `penoos-ui-router` | P1 | Newly available (2026-01) | See [12](./12-web-apis-extended.md) §7. |
| Object URLs (`URL.createObjectURL`) | `penoos-file` | P0 | Baseline | Revoked on unmount. `useObjectUrl` in [27](./27-ui-directives-and-composables.md) §4. |

### 2.5 Storage, files, and identity

| API | Penoos module | Tier | Support note (assessed) | Notes |
|-----|---------------|------|-------------------------|-------|
| Web Storage (local, session) | `penoos-storage` | P0 | Baseline | See [12](./12-web-apis-extended.md) §10. |
| IndexedDB | `penoos-storage` | P0 | Baseline | See [12](./12-web-apis-extended.md) §10. |
| Cookie API (`cookieStore`, `document.cookie`) | `penoos-storage` | P0 | `document.cookie` Baseline; `cookieStore` not Baseline (web-features 3.48.0) | See [12](./12-web-apis-extended.md) §4. Cookies carry no secrets in plain form. |
| Storage Access API | `penoos-storage` | P1 | Baseline for `hasStorageAccess` | Third-party frames (embedded PDF and 3D viewers). |
| Storage quota and persistence (`navigator.storage`) | `penoos-storage` | P1 | Baseline | Request persistence only with a reason. |
| File API (`File`, `Blob`, `FileReader`) | `penoos-file` | P0 | Baseline | Size and type checks before reading. |
| File and Directory Entries API | `penoos-file` | P1 | Baseline for drop, legacy | Drop of folders. |
| File System Access API | `penoos-file` | P1 | Not Baseline (web-features 3.48.0) | Open and save with a picker. Fallback to `<input type="file">`. |
| Origin Private File System | `penoos-file` | P2 | Baseline | Large app files. |
| WebAuthn (Web Authentication API) | `penoos-auth` | P1 | Baseline | Passkeys. The server verifies. The client never stores credentials. |
| Payment Request API | `penoos-payment` | P2 | Not Baseline (web-features 3.48.0) | Only with a server-side payment provider. No card data touches Penoos code. |
| Contact Picker API | `penoos-device` | Watch | Chromium on Android | Optional; the fallback is a form. |
| Permissions API | `penoos-permission` | P0 | Baseline | See §3.2. |

### 2.6 Accessibility, UI, and content

| API | Penoos module | Tier | Support note (assessed) | Notes |
|-----|---------------|------|-------------------------|-------|
| Accessibility (ARIA reflection, `ariaX` properties) | `penoos-a11y` | P0 | Baseline | There is no separate accessibility API in the browser. Penoos sets ARIA through typed attributes ([15](./15-quality-security-accessibility.md) §2). |
| Popover API | `penoos-overlay` | P0 | Newly available (2025-01) | Top layer for popover and popup proxy ([25](./25-ui-components-catalog.md) Popover, Popup Proxy). |
| Dialog element | `penoos-overlay` | P0 | Baseline | Modal focus trap. |
| CSS Anchor Positioning | `penoos-overlay` | P1 | Not Baseline (web-features 3.48.0) | Positions popovers. JS fallback. |
| Selection, Range | `penoos-text` | P1 | Baseline | See above. |
| Clipboard, Clipboard Items | `penoos-clipboard` | P0 | Newly available (2024-06) | See §3.3. |
| Intl API | `penoos-ui-i18n` | P0 | Baseline | See [22](./22-providers-i18n-and-access.md) §4. |
| Temporal (proposal) | `penoos-ui-i18n` | Watch | Proposal; Penoos uses `jiff` (feature `time-jiff`) and bundles no polyfill | See [07](./07-ui-components-and-styling.md) §12.4 and OQ-TIME-01. |
| Cookie consent and privacy signals (Global Privacy Control) | `penoos-privacy` | P1 | Header-based | Honour GPC on the server and client. |

### 2.7 Other platform APIs

| API | Penoos module | Tier | Support note (assessed) | Notes |
|-----|---------------|------|-------------------------|-------|
| Compression API (`CompressionStream`) | `penoos-stream` | P1 | See §2.4 | Same module as Compression Streams. |
| Console API | `penoos-devtools` | P0 | Baseline | Structured logging through the logger trait; no PII in logs ([15](./15-quality-security-accessibility.md) §3). |
| Observable API (proposal) | `penoos-ui-reactive` | Watch | Proposal | Mapped to signals through an adapter. Not a dependency. |
| Idle detection API | `penoos-lifecycle` | Watch | Chromium, permission | `useIdle` in [27](./27-ui-directives-and-composables.md) §4 falls back to activity events. |
| Scheduler and `scheduler.postTask` | `penoos-worker` | P1 | Chromium, Firefox partial | Priority tasks. Falls back to `setTimeout`. |
| Barcode and QR (Shape Detection API for reading) | `penoos-codes` | P1 | Chromium on Android only | Reading uses the API when present, otherwise a Rust decoder in a worker. Generating QR is pure Rust (OQ-API-05). |
| Cache API | `penoos-ui-pwa` | P0 | Baseline | Service worker cache, used by [10](./10-roadmap.md) M5. |

Some rows share one module and one wrapper (for example, the two compression rows). The module owns that wrapper.

## 3. Penoos utilities built on these APIs

These are not browser APIs. They are Penoos utilities, listed because the user asked for them. Each sits on the APIs above.

### 3.1 Clickaway detector

- **Purpose.** Calls a handler when a pointer or focus event lands outside a node. Used by menus, popovers, and combobox.
- **Built on.** Pointer Events on `document` in the capture phase, `focusin` and `focusout`.
- **Rules.** Ignores events from the node and its portal children. Removes listeners when the owner unmounts. Honours `Escape` through the same path.

### 3.2 Permission helper

- **Purpose.** One typed call for each permission: `request(Permission::Location)` returns `Granted`, `Denied`, `Prompt`, or `Unsupported`.
- **Built on.** Permissions API for the state, then the feature API for the prompt.
- **Rules.** Checks the state first. The prompt is only shown after a user gesture and an app explanation. A denied state is returned, not retried.

### 3.3 Clipboard and copy-paste

- **Purpose.** Copy text, rich content, and files, and read them back.
- **Built on.** Clipboard API. Falls back to `execCommand` only where the API is missing, and marks it deprecated.
- **Rules.** Read needs a gesture and permission. Pasted HTML is sanitized before use ([28](./28-rich-editor-and-onscreen-keyboard.md) §3).

### 3.4 Render to canvas and render as thumbnail

- **Purpose.** Draw a component, a page, or a model to a canvas, and produce a small image for lists and previews.
- **Built on.** Canvas 2D or WebGL readback, `OffscreenCanvas` in a worker, `createImageBitmap`, and `toBlob`.
- **Rules.** Thumbnails are cached by content hash. Rendering runs off the main thread when it can. Output size is capped to protect memory ([18](./18-rendering-and-displays.md) §6).

### 3.5 Audio controller

- **Purpose.** One controller for play, pause, load, seek, volume, mute, and playback rate, with events for state.
- **Built on.** `HTMLMediaElement` (`play`, `pause`, `load`, `volume`, `playbackRate`) and Web Audio for gain and analysis.
- **Rules.** Playback rate is clamped to the range the browser reports. Autoplay waits for a gesture. Media with audio is paused when the window is hidden.

### 3.6 Pointer, touch, and mouse position

- **Purpose.** Read the current pointer, touch contacts, and window-relative and element-relative positions.
- **Built on.** Pointer Events, `getBoundingClientRect`, and the touch details in §2.1.
- **Rules.** Positions use the same coordinate space as the element. Values are throttled to frame rate.

### 3.7 Window focus and visibility

- **Purpose.** Tells the app when the window is active or inactive and when the page is hidden.
- **Built on.** Focus and blur events, `document.hasFocus`, and Page Visibility.
- **Rules.** Used to pause animation, media, and polling. It does not gate data correctness.

### 3.8 Command shortcuts and keyboard registry

- **Purpose.** Registers commands with key bindings, per scope (global, component, editor), with conflict checks and a user-visible list.
- **Built on.** `keydown` events and the Keyboard API where present.
- **Rules.** Bindings are configurable. Single-key shortcuts are off by default (WCAG 2.1.4, character key shortcuts). Every shortcut has a menu or button equivalent.

### 3.9 Undo, redo, and command history

- **Purpose.** A command log with undo, redo, and a history view. Used by the rich editor, the data grid, the drawing canvas, and the form builder.
- **Built on.** A Rust trait `Command` with `apply` and `revert`, a bounded stack, and merge rules for repeated edits.
- **Rules.** Each command is serializable for crash recovery ([05](./05-reactivity-router-state.md) §11.4). The history limit is configurable and defaults to 200 entries. Commands never store secrets.

### 3.10 Other Penoos utilities

| Utility | Purpose | Built on |
|---------|---------|----------|
| Geolocation helper | One-shot and watch location with accuracy and timeout | Geolocation API |
| Visibility and focus state | Pause work when hidden | Page Visibility, focus events |
| File picker and drop helper | Typed file selection with type and size limits | File API, input element |
| Object URL manager | Creates and revokes object URLs with ownership | Object URLs |
| Broadcast and channel bridge | Typed messages between tabs and workers | Broadcast Channel, MessageChannel |

## 4. Security notes per API group

| Group | Trust boundary | Control |
|-------|----------------|---------|
| Clipboard, drag and drop, file picker | User-supplied content | Size and type checks; sanitize HTML ([28](./28-rich-editor-and-onscreen-keyboard.md)). |
| Geolocation, camera, microphone, screen capture | Personal data | Permission first; state shown in the UI; no storage without consent. |
| WebAuthn, Payment Request | Credentials and payment | Server verifies; the client never stores secrets. |
| Cookies, storage, IndexedDB | Persisted data | Plain storage holds no secrets (OQ-CORE-04). |
| WebSocket, EventSource, WebRTC, Broadcast | Remote and cross-tab messages | Origin checks, schema validation, rate limits ([15](./15-quality-security-accessibility.md) §3). |
| Service Worker, Push, Cache | Offline content | Scope limited; no third-party script caching; versioned cache keys. |
| Web Workers, Compression, Codecs | Untrusted input parsed in a worker | Parsers with size caps; timeouts ([15](./15-quality-security-accessibility.md) §3.1). |
| Console and devtools | Logs | No PII in logs. |

## 5. Phasing

- **Phase 2 (platform APIs and web target)**: Pointer, mouse, Clipboard, Fetch, WebSocket, Streams, Storage and IndexedDB, Cookie, Permissions, File, Object URLs, Visibility, Intl, Popover and Dialog, Resize and Intersection observers, Service Worker and Cache, Console. These are P0.
- **Phase 11 (1.x, PDF and extended web APIs)**: Canvas readback, SVG, Geolocation helper, Navigation, Audio controller, thumbnails.
- **Phase 14 (1.x, local AI, speech, native)**: Speech, Web Audio, Sensor, Screen Wake Lock.
- **Phase 16b (new, see [10](./10-roadmap.md))**: the remaining P1 and P2 rows, Push, WebAuthn, Payment, Background Sync, File System Access, Scheduler.
- **Watch** rows are tracked in the matrix ([16](./16-feature-support-matrix.md)) and are not scheduled.

## 6. Open questions

All eight questions were accepted on 2026-11-29 (register [20](./20-decisions-and-open-questions.md), v0.8.0). The Default column is the decision.

| ID | Question | Default or leaning | Decide by |
|----|----------|--------------------|-----------|
| OQ-API-01 | Which support source decides each row's tier and minimum browser versions? | The `web-features` npm package (Baseline data), pinned per build and checked in CI through a generated table. Version 3.48.0 was used for the v0.2.1 check. | Phase 2 |
| OQ-API-02 | Is the Payment Request API in core, or a separate `penoos-payment` crate with a server-side adapter only? | Separate crate, P2 | Phase 16 |
| OQ-API-03 | Which "Color API" does Penoos target: CSS Color 4 only, or the browser's color picker too? | CSS Color 4 and a pure Rust color type | Phase 5 |
| OQ-API-04 | What does the "Background Task API" mean: Background Sync, Background Fetch, idle callbacks, or a task scheduler? | Scheduler with fallback to `setTimeout`; background sync is P2 | Phase 7 |
| OQ-API-05 | Does QR and barcode generation ship in core, or as an opt-in crate? | Opt-in crate; reading uses Shape Detection when present | Phase 16 |
| OQ-API-06 | Which permission prompts need an in-app explanation screen by default? | Location, notifications, camera, microphone, screen capture | Phase 10 |
| OQ-API-07 | Does the File System Access API replace the file input where available, or stay opt-in? | Opt-in; the file input stays the default | Phase 16 |
| OQ-API-08 | Are Watch rows (Ink, Presentation, Document PiP, Sensor, Contact Picker) promoted only after two browsers ship them? | Yes | Phase 16 |

## 7. Change log for this document

- 0.2.2 (2026-11-29): Temporal row updated for OQ-TIME-01 (`jiff` behind `time-jiff`, no bundled polyfill). Register 20 is v0.11.0.
- 0.2.1 (2026-11-29): Support notes checked against the `web-features` npm package, version 3.48.0. Corrected 16 rows that were marked Baseline but are not, or were marked with the wrong date or status (Touch Events, Clipboard, WebGPU, Fullscreen, Screen Wake Lock, Screen Capture, Web Codecs, Speech ASR, Navigation, cookieStore, File System Access, Payment Request, Popover, CSS Anchor Positioning, CSS Typed OM). OQ-API-01 now names the source. Register 20 is v0.8.1.
- 0.2.0 (2026-11-29): OQ-API-01 to OQ-API-08 accepted. The "Background Task API" name is dropped in favor of a scheduler with a `setTimeout` fallback (OQ-API-04). Register 20 is v0.8.0.
- 0.1.0 (2026-11-29): first catalog of browser and Penoos utility APIs. Added the rules, the Penoos utilities, security notes, phasing, and OQ-API-01 to OQ-API-08.
