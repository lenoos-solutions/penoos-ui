# 06 — Rendering Modes and Targets

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.5      |
| Status       | Draft      |
| Last updated | 2026-11-29 |

## 1. Rendering modes overview

| Mode  | When HTML is produced           | Wasm on client | Typical use                          | Priority |
|-------|---------------------------------|----------------|--------------------------------------|----------|
| CSR   | Browser, at runtime             | Yes            | Dashboards, internal tools, SPAs      | P0       |
| SSR   | Server, per request             | Yes (hydrate)  | SEO-sensitive apps, personalized pages | P0      |
| SSG   | Build time, to static files     | Optional       | Docs, blogs, marketing sites          | P0       |
| Hydration | Attaches bindings to SSR/SSG HTML | Yes         | Combined with SSR or SSG              | P0       |
| PWA   | Any web mode plus service worker | Yes           | Installable, offline apps             | P1       |
| Native | Platform UI toolkit             | No (native)    | Android, iOS, GTK, desktop apps       | P1       |

A single project may mix modes per route, for example SSG for marketing pages, SSR for the account area, and CSR for an editor. Mode is declared per route with `render = ssg | ssr | csr`, and defaults to the project setting.

## 2. CSR (client-side rendering)

- The server returns a shell `index.html` with the wasm loader and a mount point.
- The client creates the view tree and binds reactive nodes.
- Build output: `dist/` with the `.wasm`, JS glue, CSS, and hashed assets.
- SPA fallback: the server or static host returns `index.html` for unknown paths (documented per host: Netlify, Vercel, nginx, Caddy, GitHub Pages with 404 fallback).

## 3. SSR (server-side rendering)

### 3.1 Request flow

```mermaid
sequenceDiagram
    participant B as Browser
    participant S as Penoos server
    participant A as App code
    B->>S: GET /users/42
    S->>A: match route, run loaders
    A-->>S: data for route
    S->>S: render view to HTML (escaped)
    S->>S: serialize loader data into <script type="application/json">
    S-->>B: HTML (streamed when enabled)
    B->>B: load wasm, hydrate existing DOM
    Note over B: No refetch of loader data on first load
```

### 3.2 Requirements

- Escaping is on by default. Raw HTML needs an explicit `Html::trusted` wrapper.
- Streaming: the shell is sent first, and suspended regions (resources) stream in as they resolve. Non-streaming mode is available for crawlers and simple hosts.
- Serialized data uses a safe encoding (escapes `</script>` and U+2028/2029).
- Hydration markers are minimal and documented. A mismatch between server and client output is detected in dev mode and reported with the DOM path.
- Server adapters: a thin adapter per HTTP framework (for example `axum`, `hyper`, or a built-in minimal server for development). The core does not depend on any adapter.

### 3.2.1 Implementation status (Phase 4 step 3)

`penoos-ui-ssr` (`crates/framework/penoos-ui-ssr`) implements:

- `SsrRenderer`, a `penoos_ui_view::Renderer` over an in-memory tree, so `view!` code renders on the server unchanged. `render_to_string` builds in its own scope, writes the HTML, drops queued `on_mount` hooks (they are for the browser), and disposes the scope, also when the build panics.
- Escaping by context (text, double-quoted attributes). Names are validated: a bad tag becomes `div`, and a bad attribute name is dropped. `on*` attributes are refused, URL attributes with `javascript:`, `vbscript:`, or non-image `data:` are refused (whitespace and control characters inside the scheme are ignored, as browsers do), and CSS values cannot carry `;`, braces, comments, `expression(`, or `javascript:`. `script` and `style` text that could close the element is dropped. Every refusal is listed in `Rendered::warnings`. This covers OWASP A03 for the server path.
- Hydration markers: an empty text node (a block's position) is `<!---->`, and adjacent text nodes are separated by `<!--s-->`.
- `Document` writes the page: doctype, language, title, stylesheets, the app element (`id="app"`), loader data in `<script type="application/json" id="penoos-data">`, and module scripts, with an optional CSP nonce. Data JSON escapes `<`, `>`, `&`, U+2028 and U+2029, and still parses to the same value. `Document::parts` returns the shell and the tail apart, so a server can stream between them.
- Tests: 28 (exact HTML snapshots, hostile input, panic safety, a 20,000-deep tree, and a routed page through `Outlet`).

Not yet: async loaders and suspended regions, a server adapter, and hydration (§3.3).

### 3.3 Hydration

- Hydration walks the existing DOM in the same order the server produced it, and attaches bindings.
- Mismatch policy: in dev, error with a diff. In production, fall back to a client render of the affected subtree and log a warning.
- Event listeners attach after hydration. Before that, interactive elements show a readable server state.

### 3.3.1 Implementation status (Phase 4 step 4)

`penoos_ui_backend_web::hydrate` (`hydrate.rs`) implements hydration by comparison and swap:

1. The client renders the same `View` to HTML with `penoos-ui-ssr` and parses it into a detached element.
2. It compares that tree to the server DOM node by node (type, name, sorted attributes, text and comment data). The first difference is reported as a DOM path with both sides, for example `div#app > BUTTON:nth-child(1)`.
3. On a match, the interactive view is built with `WebRenderer` and replaces the server nodes. The trees are equal, so nothing changes on screen, and `on_mount` hooks run after the swap.
4. On a mismatch, `Mode::Dev` returns the `Mismatch` and leaves the page untouched. `Mode::Production` renders the client view anyway and logs a warning, which is the policy above.

One `View` definition (`fn build<R: Renderer>(&self, r)`) serves the server and the browser. `read_data(key)` returns the loader data the server embedded. The swap rebuilds the nodes rather than adopting them, because a view may create nodes in any order (a block's marker is created before its items but sits after them). Adopting server nodes in place is a later optimization for large pages. Browser tests (Chrome) cover a match, a dev mismatch, a production fallback, an extra server node, and reading embedded data.

## 4. SSG (static site generation)

- `penoos build --ssg` enumerates routes from the router's `Static` mode or a `paths()` function per dynamic route.
- Each route is rendered to `dist/<path>/index.html`. Data loaders run at build time.
- Incremental regeneration is a P2 feature. 1.0 supports full rebuilds.
- Hydration is optional per route. A route with `hydrate = false` ships no wasm.
- Asset hashing and sitemap generation are provided by the build pipeline (plugin for sitemap).

### 4.1 Implementation status (Phase 7 steps 1 and 2)

`penoos-ui-ssg` (`crates/framework/penoos-ui-ssg`) implements the pre-render. `Site::new(&table, base_url)` lists the static routes of the route table (`RouteTable::routes` marks a pattern static when it has no parameter, glob, or rest) and the parameter sets given with `paths(name, pages)` for dynamic routes. `build(render, not_found)` renders each page, wraps it in a `Document`, and returns the files: `<path>/index.html` per page, `404.html`, and `sitemap.xml`.

- `Page::hydrate()` loads the client script on that page, and a page without it ships no script, so a site where no page hydrates has no wasm. A page can also leave the sitemap.
- Output paths are checked twice (when the page is mapped and again in `write_to`): a decoded segment that is empty, starts with `.`, or contains a path separator, a colon, or a control character is refused, so a parameter value cannot write outside the output folder. Two pages that map to one file are an error.
- The sitemap is XML-escaped and URLs are built with the route table's percent-encoding.
- `hashed_name` makes cache-busting names (`app.<hash>.js`) with FNV-1a, which is not a security hash.

`examples/blog-ssg` is the example, and its test is the gate for "ships zero wasm". Not yet: reading dynamic paths from a data source other than a list, incremental regeneration (P2), and wiring `penoos build --ssg` into the CLI.

## 5. PWA

| Part              | Design                                                                                        |
|-------------------|-----------------------------------------------------------------------------------------------|
| Manifest          | Generated from `penoos.toml` (`name`, `icons`, `display`, `theme_color`, `start_url`).         |
| Service worker    | Generated, with a precache list from the build output and a runtime cache strategy per route.  |
| Strategies        | `cache-first` for assets, `network-first` for data, `stale-while-revalidate` for pages, configurable per route. |
| Updates           | New worker waits; the app shows a "new version" signal. User decides when to reload.           |
| Offline data      | Storage APIs (IndexedDB) through `penoos-ui-web-api`. Sync is application-defined.                 |
| Install           | `beforeinstallprompt` captured as a signal and exposed through a hook.                        |
| Push and background sync | P2. Require a server endpoint and permission UX.                                       |

The service worker is generated code. It is versioned with the build hash and tested with a headless browser for offline navigation (§5.1).

### 5.1 Implementation status (Phase 7 steps 3 to 5)

`penoos-ui-pwa` (`crates/framework/penoos-ui-pwa`) generates the PWA files from typed values:

- **Manifest**: `Manifest::to_json` lists every problem at once (name length, hex colors, relative `start_url` and `scope`, icon paths, sizes and media types, and the 192 and 512 pixel icons an installable app needs).
- **Service worker**: `ServiceWorker::to_js` writes `sw.js`. The precache is atomic (one failed file fails the install). A new worker waits and the page asks it to take over with `SKIP_WAITING`. Old Penoos caches are deleted on activation, and other apps' caches are left alone. Navigations go network first, then the cached page, then the app shell, then the offline page. Strategies per path (`cache-first`, `network-first`, `stale-while-revalidate`, `network-only`) match by prefix, suffix, or exact path. Only same-origin `GET` requests are handled, `/_fn/` is never cached, only complete same-origin responses without `no-store` or `private` are stored, and the runtime cache is capped. The cache names carry a hash of the file list and revisions, so any change makes a new worker. Every value goes through the JSON encoder, and a test runs the generated file to prove a hostile value stays inside its string.
- **Page script**: `register_js` writes the registration script. It sets `data-update="ready"` on `<body>` when a new version waits, offers `penoosApplyUpdate()` (the page reloads when the new worker takes over), captures `beforeinstallprompt` as `data-installable="true"` with `penoosInstall()`, and sets `data-offline-ready="true"` once the worker is active. It needs no wasm, so it also works on pages that do not hydrate. The install prompt is exposed as page attributes and functions, not yet as a Rust hook.
- **Tests**: 12 service worker scenarios run the generated file in Node against a model of the worker environment (install, update, activation, offline navigation, each strategy, what is never cached, the cache cap). `examples/pwa-offline` has a Chrome test (`e2e/offline.spec.mjs`, `playwright-core`) with 7 steps: registration, precache contents, offline pages, the fallback for an unvisited page, back online, an update that waits and then takes over, and clean-up of the old cache.

Not yet: push and background sync (P2), a Rust-side `use_install_prompt` hook and update signal, generation from `penoos.toml`, and `penoos pwa generate` in the CLI.

## 6. Native targets

### 6.1 Common model

Native apps use the same components, signals, router (memory mode), and styling tokens. Each backend translates the view tree into native widgets. A **capability layer** exposes platform features (clipboard, notifications, file picker, safe area, haptics, biometrics) through traits with a permission model.

```mermaid
flowchart LR
    App[Penoos app code] --> Core[Reactive core and router]
    Core --> Tree[View tree]
    Tree --> BG{Backend}
    BG --> GTK[GTK 4 widgets]
    BG --> DSK[Desktop window<br/>webview or native]
    BG --> AND[Android views<br/>via JNI]
    BG --> IOS[UIKit views<br/>via Objective-C bridge]
    Caps[Capability traits] -.-> BG
```

### 6.2 Per-target notes

| Target       | Toolchain and packaging                         | Rendering approach (see D2)                  | Notes |
|--------------|--------------------------------------------------|----------------------------------------------|-------|
| GTK          | Rust with GTK 4 system libraries; Flatpak or distro packages | Native GTK widgets                          | Linux first. Good accessibility through AT-SPI. |
| Desktop      | Rust binaries for Windows, macOS, and Linux     | System webview (phase 1), then native or GPU renderer (phase 3) | Webview gives fastest coverage. |
| Android      | `cargo-ndk` or Gradle-integrated build, `.aab` output | Android views via JNI (phase 3), or webview (phase 1) | API level 26+. Needs an Activity host shell. |
| iOS          | Xcode project generated by the CLI, static library from Rust | UIKit via Objective-C bridge (phase 3), or WKWebView (phase 1) | iOS 15+. App Store review rules apply to webview-only apps. |

### 6.3 Platform rules

- Each native target defines its lifecycle mapping: foreground, background, suspend, and resume are signals in the runtime.
- Native shells are generated by the CLI from templates (`templates/native-*`). Users customize them, and the CLI never overwrites edited files without a prompt.
- Native builds run in CI on matching hosts. Linux CI covers GTK and desktop. Android requires an SDK image. iOS requires macOS runners.

## 7. Responsive design and form factors

- **Breakpoints** are tokens (`xs`, `sm`, `md`, `lg`, `xl`, `2xl`), defined once and used by CSS and by Rust code (`use_breakpoint()`).
- **Form factor signal**: `use_form_factor()` returns `Mobile`, `Tablet`, or `Desktop` from viewport, pointer type, and platform. Native targets report the device class directly.
- **Layout primitives**: `Stack`, `Grid`, `Split`, `Adaptive` (renders different children per breakpoint). These are part of the component kit.
- **Input**: touch targets have a minimum size token (44 px default). Pointer, touch, and keyboard events are normalized but still exposed separately when needed.
- **Safe areas**: exposed through `env(safe-area-inset-*)` on web and through the platform capability on native.
- **Orientation and resize**: layout reacts through signals and `ResizeObserver`, not through window-size polling.

## 8. Performance budgets by target

| Target        | Budget                                                                 |
|---------------|------------------------------------------------------------------------|
| Web CSR       | Hello app wasm under 60 KB gzipped. First contentful paint under 1.5 s on a simulated mid-range phone over 4G. |
| Web SSR       | Time to first byte driven by server; hydration under 100 ms for a typical page. |
| SSG           | Zero wasm for pages marked `hydrate = false`.                          |
| Native        | Cold start under 1 s on reference hardware for the hello app; 60 fps for the list benchmark. |

## 9. Testing per target

| Target        | Test method                                                              |
|---------------|--------------------------------------------------------------------------|
| CSR           | `wasm-bindgen-test` and Playwright end-to-end.                           |
| SSR           | Snapshot tests of HTML output; hydration tests with a DOM simulator.     |
| SSG           | Build the example and compare the file tree and link check.              |
| PWA           | Lighthouse-style checks in CI, offline navigation test.                  |
| Native        | Backend contract tests against the platform trait; screenshot tests on reference emulators or hosts. |

## 10. Open items

Register IDs: D2 (native strategy) and OQ-SSR-01 in [20](./20-decisions-and-open-questions.md).

- Choice of native rendering strategy (D2 in [11-recommendations-and-decisions.md](./11-recommendations-and-decisions.md)).
- Whether SSG incremental regeneration is part of 1.0 (currently P2).
