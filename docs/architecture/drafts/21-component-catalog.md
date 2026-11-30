# 21 — Component Catalog

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.2      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

This catalog lists the built-in components, in the spirit of the copy-in component catalog at rust-ui.com. Each entry has a title, a description, a preview image, the reactive hooks it uses, and the events it handles. Components are copied into the app and owned by it (the copy-in model in [07](./07-ui-components-and-styling.md)). Preview images are SVG mockups under [mockups/catalog](./mockups/catalog/). Decisions and open questions are in [20](./20-decisions-and-open-questions.md).

## 1. How to read the catalog

- **Hooks**: the reactive primitives a component uses. They map to React-style names as follows:

| React-style hook | Penoos UI primitive | Meaning | Source doc |
|------------------|---------------------|---------|------------|
| `useState` | `signal(value)` | Local reactive state; reads subscribe, writes notify | [05](./05-reactivity-router-state.md) |
| `useMemo` | `memo(closure)` | Derived value, recomputed only when inputs change | [05](./05-reactivity-router-state.md) |
| `useEffect` | `effect(closure)` | Side effect that re-runs when its signal reads change | [05](./05-reactivity-router-state.md) |
| Lifecycle (mount) | `on_mount(closure)` (proposed) | Runs once after the component is in the tree | [05](./05-reactivity-router-state.md) §10.2 |
| Lifecycle (unmount) | `on_cleanup(closure)` (proposed) | Runs when the owner scope is disposed; releases listeners, timers, object URLs | [05](./05-reactivity-router-state.md) §10.2 |
| Watch (explicit source) | `watch(source, handler, options)` | Observes one source and receives old and new values | [05](./05-reactivity-router-state.md) §10.3 |
| `useContext` | `use_context::<T>()` | Reads a value from an ancestor provider | [05](./05-reactivity-router-state.md) §2 |
| `useResource` (async) | `resource(source, fetcher)` | Async data with loading and error states | [05](./05-reactivity-router-state.md) |

- **Events**: the input and platform events a component handles. Symbols: ● handled by default, ○ handled when the feature is enabled, — not used.
- **Column meanings** for the event matrix (§3):

| Column | Source API | Notes |
|--------|------------|-------|
| Keyboard | `KeyboardEvent` | Focus order and shortcuts follow WCAG 2.2 ([15](./15-quality-security-accessibility.md) §2) |
| Mouse | `PointerEvent` (mouse type) | Hover, click, drag, wheel |
| Touch | `PointerEvent` (touch type), gestures | Tap, long press, swipe, pinch |
| Network | `online` and `offline` events, `fetch` status | Retry and offline state |
| Upload | `File` input, drag and drop, request progress | Progress and cancel |
| Download | `Blob`, object URL, anchor download | Progress where available |
| Stream | `ReadableStream`, `MediaStream` | Backpressure and cancel |
| File | File System Access API, native file dialogs | Read, write, and pick |
| Storage | `localStorage`, `sessionStorage`, IndexedDB, cookies | See [12](./12-web-apis-extended.md) §4 and §10 |
| Permission | Permissions API and native prompts | Asked when needed, not at start |
| Location | Geolocation API | Only with a user action or a stated need |

## 2. Catalog entries

### 2.1 Button

![Button preview](./mockups/catalog/button.svg)

- **Description**: a pressable control with variants (primary, secondary, ghost, danger), sizes, loading state, and an icon slot. Icon-only buttons require an accessible name.
- **Hooks**: `signal` for pressed and loading; `memo` for the computed variant class; `effect` for loading announcements to assistive tech; `on_cleanup` releases a pending action.

| Event | Use |
|-------|-----|
| Keyboard | Enter and Space activate; focus ring |
| Mouse | Click; hover state |
| Touch | Tap; no hover-only behaviour |
| Network | Disabled while an action is offline |

### 2.2 Text field

![Text field preview](./mockups/catalog/text-field.svg)

- It uses a form model with a label, description, help text, and errors. Help text is linked with `aria-describedby` ([07](./07-ui-components-and-styling.md) §9). Icons follow [07](./07-ui-components-and-styling.md) §10. The full component list with mockups is in the [UI components catalog](./25-ui-components-catalog.md).
- **Hooks**: `signal` for value and touched; `memo` for the error message; `resource` for async validation; `effect` for `aria-invalid` updates; `on_mount` to restore a draft.

| Event | Use |
|-------|-----|
| Keyboard | Typing, Tab order; Enter submits the form |
| Mouse | Focus and caret placement |
| Touch | Soft keyboard; input mode per field type |
| Network | Async validation requests (○) |
| Storage | Draft autosave (○) |

### 2.3 Dialog

![Dialog preview](./mockups/catalog/dialog.svg)

- **Description**: a modal dialog with a focus trap, a title, a body, and actions. Used for confirmations and forms. Pop-up behaviour is in [17](./17-component-behavior.md) §4.
- **Hooks**: `signal` for open; `effect` to lock page scroll while open; `on_mount` to move focus to the first control; `on_cleanup` to return focus to the trigger.

| Event | Use |
|-------|-----|
| Keyboard | Escape closes; Tab stays inside the dialog |
| Mouse | Backdrop click closes (configurable) |
| Touch | Swipe down to dismiss on small screens (○) |

### 2.4 Popover

![Popover preview](./mockups/catalog/popover.svg)

- **Description**: a non-modal panel anchored to a trigger. Used for menus, help text, and extra options.
- **Hooks**: `signal` for open; `memo` for the anchored position; `effect` for outside-click handling; `on_cleanup` removes the listeners.

| Event | Use |
|-------|-----|
| Keyboard | Enter opens; arrow keys move; Escape closes |
| Mouse | Click trigger; click outside closes |
| Touch | Tap trigger; tap outside closes |

### 2.5 Tabs

![Tabs preview](./mockups/catalog/tabs.svg)

- **Description**: a set of tabs with one visible panel. Tabs are keyboard operable and the selected tab is reflected in the route when `sync_route` is set.
- **Hooks**: `signal` for the selected tab; `memo` for the panel list; `effect` to sync with the route ([05](./05-reactivity-router-state.md)).

| Event | Use |
|-------|-----|
| Keyboard | Arrow keys, Home, End |
| Mouse | Click |
| Touch | Tap; horizontal swipe on narrow screens (○) |

### 2.6 Carousel

![Carousel preview](./mockups/catalog/carousel.svg)

- **Description**: a sequence of slides with controls, dots, and a pause control. Auto-advance is off by default (open question in [17](./17-component-behavior.md) §9).
- **Hooks**: `signal` for the current index and paused; `memo` for the slide count; `effect` for the timer (only when auto-advance is on and not reduced-motion); `on_cleanup` clears the timer.

| Event | Use |
|-------|-----|
| Keyboard | Left and right arrows; Space pauses |
| Mouse | Click controls; wheel scrolls with a threshold (○) |
| Touch | Swipe; tap controls |

### 2.7 Canvas

![Canvas preview](./mockups/catalog/canvas.svg)

- **Description**: a drawing surface with a Canvas 2D or GPU backend (see [18](./18-rendering-and-displays.md) §2). Every drawing action has a keyboard equivalent. The application role is opt-in (open question in [17](./17-component-behavior.md) §9).
- **Hooks**: `signal` for tool and selection; `memo` for the display list; `effect` to redraw on change and on resize; `on_mount` creates the context; `on_cleanup` releases GPU resources and context.

| Event | Use |
|-------|-----|
| Keyboard | Tool shortcuts; arrow keys move the selection |
| Mouse | Draw, drag, wheel zoom |
| Touch | Pointer draw; pinch zoom |
| Upload | Import an image (○) |
| Download | Export PNG or SVG |
| Stream | Live frame stream into the surface (○) |
| File | Open and save (○) |
| Storage | Autosave the document (○) |

### 2.8 Screen share

![Screen share preview](./mockups/catalog/screen-share.svg)

- **Description**: starts a screen, window, or tab capture through the system picker. Shows a visible indicator and a stop control while capture runs (see [18](./18-rendering-and-displays.md) §8).
- **Hooks**: `signal` for the active stream; `resource` for the picker result; `effect` to show the indicator; `on_cleanup` stops all tracks.

| Event | Use |
|-------|-----|
| Keyboard | Stop control; Escape does not stop capture silently |
| Mouse | Start and stop |
| Touch | Start and stop (where the platform supports capture) |
| Stream | Captured `MediaStream` |
| Network | Send to peers over WebRTC (○) |
| Permission | Capture consent per session |

### 2.9 PDF viewer

![PDF viewer modes](./mockups/pdf-viewer-modes.svg)

- **Description**: renders PDF pages with layers, annotations, search, reading modes, and forms. Full feature list in [13](./13-pdf-subsystem.md).
- **Hooks**: `signal` for page, zoom, and mode; `resource` for document load and progress; `memo` for the visible page set; `effect` for tile rendering in the viewport; `on_cleanup` releases the document and caches.

| Event | Use |
|-------|-----|
| Keyboard | Page keys, zoom, search (Ctrl+F or equivalent) |
| Mouse | Wheel, drag to pan, select text, click links |
| Touch | Pinch zoom, swipe pages, tap links |
| Network | Range requests for large files |
| Upload | Open a local file (○) |
| Download | Save or export the document |
| Stream | Progressive load of pages |
| File | Open and save |
| Storage | Remember last page and zoom (○) |

### 2.10 Flip book

![Flip book preview](./mockups/pdf-flip-book.svg)

- **Description**: a realistic page-turn view with shadow and curl for book, single, and dual page layouts. Reduced-motion mode uses a simple fade. Behaviour is in [17](./17-component-behavior.md) §2.
- **Hooks**: `signal` for the current spread and turn progress; `memo` for the page pair; `effect` for the turn animation (frame-paced, see [18](./18-rendering-and-displays.md) §5); `on_cleanup` cancels a running turn.

| Event | Use |
|-------|-----|
| Keyboard | Arrow keys turn pages; Home and End |
| Mouse | Drag a corner to turn; click edge |
| Touch | Swipe and drag corner |
| Network | Page loads for the next spread |
| Storage | Remember spread (○) |

### 2.11 3D model viewer

![3D model viewer](./mockups/model-viewer.svg)

- **Description**: displays glTF models with orbit, fly, and first-person cameras, picking, and animation playback. Behaviour is in [17](./17-component-behavior.md) §7 and the engine is in [14](./14-model-3d-renderer.md).
- **Hooks**: `signal` for camera, selection, and playing; `memo` for the scene outline; `resource` for the model load; `effect` for the render loop; `on_cleanup` releases GPU buffers.

| Event | Use |
|-------|-----|
| Keyboard | Arrow keys orbit; plus and minus zoom; Enter selects |
| Mouse | Orbit, pan, zoom with wheel, pick |
| Touch | One-finger orbit, two-finger pan and pinch |
| Network | Download the model (progress) |
| Upload | Drop a `.glb` or `.gltf` file |
| Download | Export a screenshot |
| Stream | Progressive model load (○) |
| File | Open a model file |
| Storage | Cache the model (○) |
| Permission | Device orientation for the camera (○, asked on use) |

## 3. Event matrix

| Component | Keyboard | Mouse | Touch | Network | Upload | Download | Stream | File | Storage | Permission | Location |
|-----------|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|
| Button | ● | ● | ● | ○ | — | — | — | — | — | — | — |
| Text field | ● | ● | ● | ○ | — | — | — | — | ○ | — | — |
| Dialog | ● | ● | ○ | — | — | — | — | — | — | — | — |
| Popover | ● | ● | ● | — | — | — | — | — | — | — | — |
| Tabs | ● | ● | ○ | — | — | — | — | — | — | — | — |
| Carousel | ● | ● | ● | — | — | — | — | — | — | — | — |
| Canvas | ● | ● | ● | — | ○ | ● | ○ | ○ | ○ | — | — |
| Screen share | ● | ● | ○ | ○ | — | — | ● | — | — | ● | — |
| PDF viewer | ● | ● | ● | ● | ○ | ● | ● | ● | ○ | — | — |
| Flip book | ● | ● | ● | ○ | — | — | — | — | ○ | — | — |
| 3D model viewer | ● | ● | ● | ● | ○ | ○ | ○ | ● | ○ | ○ | — |

Location is not used by any built-in component in 1.0. An app that needs a map or a location picker builds it from the Location API in [12](./12-web-apis-extended.md) §6, and the permission is asked on use.

## 4. Example

The example below shows a button with reactive state, a memo, an effect, and cleanup. It is a sketch for review, not final syntax. The macro shape is in [08](./08-tooling-cli-devtools.md) §3.

```rust
#[component]
pub fn SaveButton(on_save: Callback<()>) -> impl View {
    let busy = signal(false);                       // useState
    let label = memo(move || if busy.get() { "Saving…" } else { "Save" }); // useMemo

    effect(move || {                                // useEffect
        announce_status(busy.get());
    });

    on_mount(|| tracing::debug!("save button mounted")); // lifecycle
    on_cleanup(move || busy.set(false));                 // lifecycle

    view! {
        <Button variant=Primary disabled=busy on:click=move |_| on_save.run(())>
            {label}
        </Button>
    }
}
```

## 5. Catalog rules

- Every entry has a title, description, preview, hooks list, and event list. A component that lacks any of these fails the documentation check in CI (see [09](./09-extensibility-testing-docs.md)).
- Previews are SVG mockups in this draft. Final previews are generated from running examples, so they stay true to the rendered output. Open question OQ-CAT-02 in [20](./20-decisions-and-open-questions.md) covers the generation tool.
- Each component has accessibility tests for its keyboard and focus behaviour (see [15](./15-quality-security-accessibility.md) §2).
- A component may only use events in its matrix row. Adding an event requires updating this document (MINOR version).

## 6. Open questions

Each question is tracked in [20](./20-decisions-and-open-questions.md):

- OQ-CAT-01: Whether the catalog also ships a live playground (WASM preview) in 1.0 or only static docs.
- OQ-CAT-02: Whether preview images are generated from examples (screenshot pipeline) or maintained by hand.
- OQ-CAT-03: Whether `Location` gets a built-in map picker component in 1.x.

## 7. Change log for this document

- 0.2.1 (2026-11-28): links to the form model and the UI components catalog added to the Input entry. Version corrected for the catalog cross-reference.
- 0.1.0 (2026-11-28): first catalog with 11 components, hook mapping, event matrix, and SVG previews.
- 0.2.0 (2026-11-28): hook mapping gains `watch`. Lifecycle rows now cite the hooks and lifecycle section of 05 (§10.2) and use the `on_mount` name.
- 0.1.1 (2026-11-28): hook mapping lifecycle and context rows now cite the reactive core in 05 instead of 02, which has no lifecycle content. `on_mount` is marked as proposed.
