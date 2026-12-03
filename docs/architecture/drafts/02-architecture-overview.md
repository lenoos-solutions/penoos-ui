# 02 — Architecture Overview

| Field        | Value      |
|--------------|------------|
| Version      | 0.4.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. Design principles

1. **Fine-grained reactivity.** Signals track their dependents. An update writes to the exact text node, attribute, or list item that depends on it. No component re-render is needed for local state.
2. **One component model, many renderers.** Components describe a view tree. A renderer (DOM, string for SSR, or native backend) turns that tree into output.
3. **Layers with one-way dependencies.** Lower layers never import higher layers. The reactive core knows nothing about the DOM.
4. **Opt-in everything.** Each capability is a crate or a feature flag. Projects can use the full stack or a subset.
5. **Explicit boundaries.** Platform access goes through traits. Tests can run with a fake platform. Native and web differ only in the backend.
6. **Zero-cost abstractions where it matters.** Macros expand to plain Rust. No runtime template parsing in release builds.

## 2. Layered architecture

```mermaid
flowchart TB
    subgraph App["Application"]
        A1[Pages and routes]
        A2[Components]
        A3[Server functions]
    end

    subgraph Kit["Component kit (copy-in + crate)"]
        K1[penoos-ui-components]
        K2[Tokens and themes]
    end

    subgraph Framework["Framework"]
        F1[penoos-ui-router]
        F2[penoos-ui-view / macros]
        F3[penoos-ui-ssr / penoos-ui-ssg]
        F4[penoos-ui-pwa]
        F5[penoos-ui-validate]
        F6[penoos-ui-state<br/>persist, journal, recovery]
    end

    subgraph Core["Core"]
        C1[penoos-ui-reactive<br/>signals, memos, effects, stores]
        C2[penoos-ui-runtime<br/>scheduler, owners, context, errors]
        C3[penoos-ui-platform<br/>traits: Renderer, Storage, Net, Clock]
    end

    subgraph Backends["Backends (one per target)"]
        B1[penoos-web<br/>DOM via web-sys]
        B2[penoos-ssr-render<br/>HTML string]
        B3[penoos-native-gtk]
        B4[penoos-native-desktop<br/>webview or native]
        B5[penoos-native-android<br/>JNI]
        B6[penoos-native-ios<br/>UIKit bridge]
    end

    subgraph Platform["Platform APIs (low-level, typed)"]
        P1[penoos-ui-web-api<br/>DOM, fetch, WebSocket, WebRTC, storage]
        P2[penoos-ui-json, penoos-ui-validate]
        P3[penoos-ui-web-ext<br/>canvas, svg, cookies, location, navigation, speech, storage-idb]
        P4[penoos-ui-ai-local<br/>local model runtime]
    end

    subgraph Domain["Domain modules (opt-in)"]
        D1[penoos-ui-pdf-*<br/>parse, render, annotate, sign, viewer]
        D2[penoos-ui-3d-*<br/>scene, loaders, gfx, view]
    end

    subgraph Quality["Quality (build and CI)"]
        Q1[penoos-ui-a11y-check]
        Q2[penoos-ui-security-tests]
        Q3[penoos-ui-bench and profiling]
    end

    App --> Kit
    App --> Framework
    App --> Domain
    Kit --> Framework
    Framework --> Core
    Framework --> Platform
    Domain --> Platform
    Domain --> Core
    Core --> C3
    B1 -.implements.-> C3
    B2 -.implements.-> C3
    B3 -.implements.-> C3
    B4 -.implements.-> C3
    B5 -.implements.-> C3
    B6 -.implements.-> C3
    B1 --> P1
    Platform --> Core
    Quality -.checks.-> Framework
    Quality -.checks.-> Domain
```

### 2.1 Layer responsibilities

| Layer        | Responsibility                                                                 | Depends on              |
|--------------|--------------------------------------------------------------------------------|-------------------------|
| Core         | Reactive graph, scheduling, ownership and cleanup, context, error propagation | Nothing (std only)      |
| Platform traits | Abstract capabilities the renderer and app need (DOM-like tree, events, timers, storage, network) | Core |
| Backends     | Concrete implementation of platform traits per target                          | Platform traits, native SDK bindings |
| Platform APIs | Typed, low-level access to browser APIs and JSON/validation utilities         | `wasm-bindgen`, `web-sys` (web only) |
| Extended platform APIs | Canvas, SVG, cookies, location, navigation, speech, IndexedDB, and local AI behind feature flags (see [12](./12-web-apis-extended.md)) | Platform APIs, optional runtimes |
| Domain modules | PDF subsystem ([13](./13-pdf-subsystem.md)) and 3D renderer ([14](./14-model-3d-renderer.md)), each usable alone | Platform APIs, Core |
| Framework    | View macro, router, SSR/SSG, PWA, validation integration                       | Core, Platform APIs     |
| Component kit | Ready-made UI components built on the framework (behavior in [17](./17-component-behavior.md)) | Framework               |
| Quality      | Accessibility checks, security tests, benchmarks, and profiling, run in CI and in dev mode | Any layer (test-time) |
| Application  | User code                                                                       | Everything above        |

Domain modules and the extended platform APIs are opt-in. A project that uses only the reactive core and the router does not compile them (see [03](./03-workspace-and-scaffold.md) §3).

## 3. Core model

### 3.1 Reactive graph

- **Signal**: a readable and writable value. Reads inside an effect or memo register a dependency.
- **Memo**: a cached derived value. Recomputes only when its sources change, and only if the value actually changed.
- **Effect**: a side effect that runs after its dependencies change. Effects are batched per microtask (web) or per frame (native).
- **Resource**: an async value tied to a signal of inputs, with loading and error states.
- **Store**: a nested object whose fields are individually tracked.

### 3.2 Ownership and cleanup

Every reactive node is owned by a scope (`Owner`). When a scope is disposed, its effects, memos, and listeners are dropped. Components create a scope on mount. Router transitions dispose the scope of the outgoing route. This prevents leaks and makes cleanup deterministic.

### 3.3 Views

A view is a tree of nodes produced by the `view!` macro. The macro creates the static structure once, and binds reactive parts (text, attributes, conditional and keyed list blocks) to signals. There is no re-render of the whole tree on update.

```text
view! {
    <button class:active={is_active.get()} on:click={move || count.update(|c| *c += 1)}>
        "Clicks: " {count.get()}
    </button>
}
```

Only the text node for `count` and the `active` class are updated when the signal changes.

Implementation notes (Phase 3 step 1, `penoos-ui-macros` and `penoos-ui-view`):

- Attribute values are a string literal, a bare identifier or path, or a braced expression `{expr}`. A bare expression such as `is_active` followed by `>` is ambiguous to the parser, so the braces are required for reactive values.
- Bindings read signals through `get()`. Signals do not implement `Display`, so `{count}` is not valid. Write `{count.get()}`.
- `on:` handlers take no arguments (`FnMut()`). This is decided for the portable `Renderer` trait, so every backend accepts the same handler type. Event payloads, when added, go through a web-only API in `penoos-ui-backend-web`. The shared handler signature does not change.
- Void elements must be self-closed (`<input />`), JSX style.

### 3.4 Components

A component is a function that receives typed props and returns a view. Props are plain Rust structs generated by a derive or attribute macro. Children and slots are typed values, not magic strings.

## 4. Rendering pipeline

```mermaid
flowchart LR
    V[view! tree] --> IR[Static template plus<br/>dynamic bindings]
    IR --> R{Renderer}
    R -->|CSR| D[DOM nodes via web-sys]
    R -->|SSR| S[HTML string + hydration data]
    R -->|SSG| G[Static HTML files]
    R -->|Native| N[Native widgets via backend]
    S --> H[Browser loads wasm]
    H --> HY[Hydrate: attach bindings<br/>to existing DOM]
```

- The **template** is the static part of a view. It is created once per component definition.
- **Bindings** connect dynamic parts to reactive nodes. They are the only runtime cost on updates.
- **Hydration** reuses server-rendered DOM and attaches bindings without recreating nodes.

## 5. Dependency rules

| Rule | Statement                                                                                  |
|------|--------------------------------------------------------------------------------------------|
| D1   | `penoos-ui-reactive` depends on no other Penoos crate and no third-party crate.               |
| D2   | `penoos-ui-platform` (traits) depends only on core.                                           |
| D3   | Backends depend on platform traits and their own SDK bindings. No backend depends on another backend. |
| D4   | Framework crates never depend on a specific backend. They are generic over the platform traits. |
| D5   | Application code depends on the framework facade crate (`penoos`), not on internal crates. |
| D6   | Component kit depends on the framework, never on backends directly.                         |
| D7   | Cycles are forbidden. Enforced by `cargo deny` and a workspace lint script in CI.          |

## 6. Renderer abstraction

The platform trait set is the contract between core and backends. Sketch:

```text
trait Renderer {
    type Node;
    fn create_element(&mut self, tag: &str) -> Self::Node;
    fn create_text(&mut self, text: &str) -> Self::Node;
    fn insert(&mut self, parent: &Self::Node, child: &Self::Node, anchor: Option<&Self::Node>);
    fn remove(&mut self, node: &Self::Node);
    fn set_attribute(&mut self, node: &Self::Node, name: &str, value: &str);
    fn set_text(&mut self, node: &Self::Node, text: &str);
    fn listen(&mut self, node: &Self::Node, event: &str, handler: Box<dyn FnMut(Event)>) -> ListenerId;
    fn unlisten(&mut self, id: ListenerId);
}
```

Other traits: `Clock` (timers, frames), `Storage`, `Network` (fetch, WebSocket), `Platform` (capabilities such as clipboard, notifications, and safe areas). The web backend implements all of them; the SSR backend implements a subset and rejects effects that need a browser.

Native backends implement the same `Renderer` for their widget toolkit. Where a native toolkit has no equivalent of a DOM concept, the backend maps it to the closest widget and documents the difference.

## 7. Extension points

| Extension point      | Mechanism                                                              |
|----------------------|------------------------------------------------------------------------|
| Components           | Copy-in source (kit) or crate dependency.                              |
| Renderers            | Implement platform traits in a new crate.                              |
| Macros               | Procedural macros in plugin crates, registered through the plugin API. |
| CLI commands         | `penoos-ui-plugin-*` binaries discovered by name, or registered in config. |
| Build steps          | Hooks in the build pipeline (before/after compile, after SSG).         |
| Middleware           | Request and response middleware for SSR and server functions.          |
| Storage backends     | Trait implementations for custom persistence.                          |
| Validation rules     | Trait `Rule` with registration.                                        |
| Accessibility rules  | Trait `A11yRule` run by the dev-mode checker and the test suite (see [15](./15-quality-security-accessibility.md)). |
| Sensors and AI models | Trait `Capability` for camera, location, and model runtimes, with consent hooks. |
| Domain loaders       | Trait `Loader` for PDF, font, image, and 3D formats (see [13](./13-pdf-subsystem.md), [14](./14-model-3d-renderer.md)). |

Details are in [09-extensibility-testing-docs.md](./09-extensibility-testing-docs.md).

## 8. Cross-cutting concerns

- **Errors**: typed error enums per crate, with a shared `penoos::Error` at the facade. Panics are reserved for programmer errors. Error boundaries catch component panics on web.
- **Logging and tracing**: a `log`-like facade implemented in core with no dependency. Optional `tracing` integration behind a feature.
- **Configuration**: one file (`penoos.toml`) for project settings. Environment overrides use `PENOOS_` prefix.
- **Security**: escaping in SSR by default, CSRF guidance for server functions, no `eval`, CSP-compatible output.
- **Internationalization**: text is passed through a `t!` macro hook. Direction (LTR/RTL) is a context value. See [07-ui-components-and-styling.md](./07-ui-components-and-styling.md).
- **Accessibility**: WCAG 2.2 AA is checked in three places: at build time (lint for missing labels and alt text), in dev mode (live checker overlay), and in CI (automated and manual gates). See [15](./15-quality-security-accessibility.md).
- **Performance and energy**: budgets are recorded per release. Background work stops when the page or app is hidden. Animations respect reduced motion (see [15](./15-quality-security-accessibility.md) §4 and §5).
- **Safety**: sensors, AI models, and media require explicit consent. Failures fail closed and are logged without personal data.

## 9. Key trade-offs (summary)

| Topic               | Choice                                    | Trade-off                                                                      |
|---------------------|-------------------------------------------|--------------------------------------------------------------------------------|
| Reactivity          | Fine-grained signals                      | Less familiar to React developers; much cheaper updates. Recorded as D1 in 11. |
| Native rendering    | Backend per target, webview first         | Platform widgets differ; webview first gives fastest coverage. Recorded as D2. |
| Dependencies        | Minimal core, opt-in integrations         | More feature flags to maintain. Recorded as D3.                                 |
| Styling             | Tokens plus Tailwind or plain CSS         | Two paths to test. Recorded as D4.                                              |
