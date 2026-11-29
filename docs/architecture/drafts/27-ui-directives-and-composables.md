# UI Directives and Composables

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.1      |
| Status       | Draft      |
| Last updated | 2026-11-29 |

This document defines the gesture directives, the behavior directives, and the composables (hooks) that Penoos UI provides. It is modeled on the Quasar directive and composable set, mapped to Penoos vocabulary. The mapping rules are in [05](./05-reactivity-router-state.md) §9.3 (custom directives, `use:name` on Rust, `v-*` on the Vue-style surface) and §10.1 (hooks).

> **Source check.** Names were checked on 2026-11-29 against the published `quasar` npm package, version 2.36.0 (the `src/directives/` and `src/composables/` folders). Quasar has no `useMediaQuery` and no `useMorph`. Morph is the `v-morph` directive. Penoos names that Quasar does not provide are marked as Penoos composables in the tables below. The version pin is recorded at the start of Phase 5 (OQ-UIX-01).

## 1. Model

- A **directive** attaches behavior to an existing element without changing its component. It is a Rust `Directive` trait with `mount`, `update`, and `unmount`, and a Vue-style `v-name` alias in the template ([05](./05-reactivity-router-state.md) §9.3).
- A **composable** is a function that creates signals and effects, and returns them. It runs in an owner scope, so it is disposed with the component ([05](./05-reactivity-router-state.md) §1.4 and §10.1).
- Both are built on the platform layer in [26](./26-web-platform-api-catalog.md). Neither reaches into the DOM directly. They go through the typed wrappers and fakes.
- Both have an accessibility contract. A gesture never becomes the only way to act (WCAG 2.5.1, pointer gestures, and 2.5.7, dragging movements). Each has a keyboard or button equivalent.

## 2. Gesture and interaction directives

| Directive (Quasar) | Penoos name | Purpose | Built on | Accessibility rule |
|--------------------|-------------|---------|----------|--------------------|
| `v-ripple` | `use:ripple` | Press feedback on clickable elements | Pointer Events, Web Animations | Off when `prefers-reduced-motion` is set. No effect on focus state. |
| `v-touch-pan` | `use:touch-pan` | Continuous drag with start, move, and end deltas | Pointer Events, `touch-action` | Has a keyboard equivalent (arrow keys step). |
| `v-touch-swipe` | `use:touch-swipe` | Discrete swipe in one of four directions above a threshold | Pointer Events | Visible previous and next controls are required. |
| `v-touch-hold` | `use:touch-hold` | Fires after a press held for a set time | Pointer Events, timers | Opens a menu or runs a secondary action; the same action is on a button or key. |
| `v-touch-repeat` | `use:touch-repeat` | Repeats an action while pressed | Pointer Events, timers | Keyboard repeat through the key's auto-repeat. Stops on release. |
| `v-scroll-fire` | `use:scroll-fire` | Fires when the element scrolls past a threshold | Scroll listeners, passive | Does not hide content. Fires once per crossing unless configured. |

Rules that apply to all gesture directives:

- Listeners are passive where possible, and `touch-action` is set from the directive options so scrolling is not blocked by accident.
- Thresholds, delays, and distances are configurable and have defaults that meet the 44 by 44 CSS px target size ([25](./25-ui-components-catalog.md) cross-cutting rules).
- Every directive cancels on `pointercancel` and on the element losing focus.
- Gesture state is per element. No global gesture state leaks between components.

## 3. Behavior directives (non-gesture)

| Directive | Penoos name | Purpose | Built on |
|-----------|-------------|---------|----------|
| Clickaway | `use:clickaway` | Calls a handler on a pointer or focus outside the element | Pointer Events, focus events ([26](./26-web-platform-api-catalog.md) §3.1) |
| Morph | `use:morph` (Quasar `v-morph`) | Animates an element between two states or positions | Web Animations, FLIP technique |
| Intersection trigger | `use:in-view` | Runs a handler when visible, for lazy loading | Intersection Observer |
| Focus trap | `use:focus-trap` | Keeps focus inside dialogs and sheets | Dialog element, focus rules ([17](./17-component-behavior.md)) |

Morph is an animation directive. It uses the FLIP technique (measure first, invert, play) so it runs on transform and opacity only. It is skipped under reduced motion, which then applies the end state at once.

## 4. Composables

Composables are grouped by what they wrap. Each returns signals and an `on_cleanup` handle, and each is disposed with its owner.

### 4.1 Timing and scheduling

| Composable | Penoos name | Returns | Built on | Notes |
|------------|-------------|---------|----------|-------|
| `useDebounce` | `use_debounce` | Debounced signal and `flush` | Timeout | Used by search and validation ([07](./07-ui-components-and-styling.md) §9.3). |
| `useThrottle` | `use_throttle` | Throttled signal | Timeout, frame clock | Frame-rate throttle for pointer data. |
| `useTimeout` | `use_timeout` | `start`, `stop`, `pending` | `setTimeout` | Cleared on unmount. |
| `useInterval` | `use_interval` | `start`, `stop`, `pending` | `setInterval` | Pauses while the page is hidden ([26](./26-web-platform-api-catalog.md) §3.7). |
| `useTick` | `use_tick` | A signal that increments on each tick | Frame clock or interval | For time-based views. Fixed rate, not per frame. |
| `useAnimationFrame` | `use_animation_frame` | Frame callback with timestamp | `requestAnimationFrame` | Stops when hidden. Frame budget in [18](./18-rendering-and-displays.md) §5. |
| `useIdle` | `use_idle` | Idle state and `last_active` | Activity events, Idle Detection where present | Falls back to activity events ([26](./26-web-platform-api-catalog.md) §2.7). |

### 4.2 Events and input

| Composable | Penoos name | Returns | Built on | Notes |
|------------|-------------|---------|----------|-------|
| `useEventListener` | `use_event_listener` | Handle to remove the listener | `addEventListener` | Removed on unmount. Passive by default for scroll and touch. |
| `useKeyboardShortcut` | `use_keyboard_shortcut` | Registration handle | Command registry ([26](./26-web-platform-api-catalog.md) §3.8) | Single-key bindings off by default. |
| `useScroll` | `use_scroll` | `x`, `y`, `progress`, `direction` | Scroll events, passive | Frame-throttled. |
| `useElementSize` | `use_element_size` | `width`, `height` | Resize Observer | Reports CSS px and device px. |
| `useMediaQuery` | `use_media_query` | Boolean signal | `matchMedia` | Penoos composable, not in Quasar (Quasar's equivalent is `$q.screen`). Drives the `responsive` component (see [25](./25-ui-components-catalog.md) Responsive). |
| `useMutation` | `use_mutation` | Observed nodes and records | Mutation Observer | Use sparingly; prefer signals ([05](./05-reactivity-router-state.md) §1). |
| `useDropZone` | `use_drop_zone` | `is_over`, handlers | Drag and Drop, File API | File type and size checks run before the callback ([07](./07-ui-components-and-styling.md) §11.2). |

### 4.3 Files, media, and transport

| Composable | Penoos name | Returns | Built on | Notes |
|------------|-------------|---------|----------|-------|
| `useObjectUrl` | `use_object_url` | URL signal, revoked on cleanup | Object URLs ([26](./26-web-platform-api-catalog.md) §2.5) | Ownership is explicit; no leaked URLs. |
| `useFilePicker` | `use_file_picker` | `open()`, selected files | File API, file input or File System Access | Opens only from a gesture. Limits by type and size. |
| `useBroadcastChannel` | `use_broadcast_channel` | `post`, `messages` | Broadcast Channel | Messages are typed and validated. |
| `useEventSource` | `use_event_source` | `status`, `messages` | `EventSource` | Reconnects with backoff. |
| `useWebSocket` | `use_web_socket` | `status`, `send`, `messages` | WebSocket ([04](./04-platform-and-web-apis.md) §3.4) | Reconnects with backoff. Messages validated against a schema. |
| `useWebWorker` | `use_web_worker` | `run(task)`, `status` | Web Workers | Task type is typed on both sides. Timeout per task. |

### 4.4 Rendering and state

| Composable | Penoos name | Returns | Built on | Notes |
|------------|-------------|---------|----------|-------|
| `useRenderCache` | `use_render_cache` | Cached value for a key, with invalidation | Keyed memo ([05](./05-reactivity-router-state.md) §1.1) | Keys include the theme and locale version. Bounded size. |
| `useMeta` | `use_meta` | Setter for title, description, canonical, Open Graph, and robots | Head management in SSR and CSR ([06](./06-rendering-modes-and-targets.md)) | Server output is escaped ([15](./15-quality-security-accessibility.md) §3). |

## 5. Penoos-only additions

The list in the request is extended with three names that other sections depend on:

- `use_undo_history` wraps the command history in [26](./26-web-platform-api-catalog.md) §3.9.
- `use_clipboard` wraps the clipboard helper in [26](./26-web-platform-api-catalog.md) §3.3.
- `use_permission` wraps the permission helper in [26](./26-web-platform-api-catalog.md) §3.2.

## 6. Testing

- **Unit tests** for each composable with fake timers and fake platform traits ([26](./26-web-platform-api-catalog.md) §3, R2 in [20](./20-decisions-and-open-questions.md)).
- **Gesture tests** with synthetic pointer sequences: thresholds, cancel, multi-pointer, and reduced motion.
- **Accessibility tests**: every gesture has a keyboard or button path (automated check where the element is known, manual for the rest; [15](./15-quality-security-accessibility.md) §2.3).
- **Cleanup tests**: no listener, timer, observer, or object URL survives unmount. Measured with leak counters in the test runtime.
- **Performance tests**: scroll and pointer composables stay within the frame budget ([18](./18-rendering-and-displays.md) §5.1).

## 7. Open questions

All five questions were accepted on 2026-11-29 (register [20](./20-decisions-and-open-questions.md), v0.8.0). The Default column is the decision. The Quasar reference is the published `quasar` npm package, version 2.36.0, which was read on 2026-11-29. The pin is recorded at the start of Phase 5 (OQ-UIX-01).

| ID | Question | Default or leaning | Decide by |
|----|----------|--------------------|-----------|
| OQ-UIX-01 | Which Quasar release is the reference for names and options? | Quasar 2.36.0 for the name check; pin the release at the start of Phase 5 | Phase 5 |
| OQ-UIX-02 | Do gesture thresholds and defaults come from the design tokens, or from each directive? | Each directive, with defaults from tokens | Phase 5 |
| OQ-UIX-03 | Is `use:morph` in core, or a separate animation crate? | Separate animation-only crate with no runtime dependency on core | Phase 5 |
| OQ-UIX-04 | Does `useWebSocket` reconnect by default, or only when the app opts in? | Opt-in with a default backoff | Phase 4 |
| OQ-UIX-05 | Is the scroll-fire directive safe to use for infinite scroll, or is Intersection Observer the only supported path? | Intersection Observer is the path; scroll-fire is for thresholds | Phase 5 |

## 8. Change log for this document

- 0.2.1 (2026-11-29): Names checked against the published `quasar` npm package, version 2.36.0. Morph is the `v-morph` directive, so the Penoos name is `use:morph` with the Quasar name noted. `useMediaQuery` is marked as a Penoos composable, because Quasar has no such composable (Quasar's equivalent is `$q.screen`). All *(verify)* markers are removed. OQ-UIX-01 now names the reference version. Register 20 is v0.8.1.
- 0.2.0 (2026-11-29): OQ-UIX-01 to OQ-UIX-05 accepted. `use:morph` is a separate animation-only crate with no runtime dependency on core (OQ-UIX-03). The Quasar version pin is recorded at the start of Phase 5 (OQ-UIX-01). Register 20 is v0.8.0. `use:morph` is a separate animation-only crate with no runtime dependency on core (OQ-UIX-03). The Quasar version pin is recorded at the start of Phase 5 (OQ-UIX-01). Register 20 is v0.8.0.
- 0.1.0 (2026-11-29): first list of gesture and behavior directives and composables, with Penoos mapping, accessibility rules, and OQ-UIX-01 to OQ-UIX-05.
