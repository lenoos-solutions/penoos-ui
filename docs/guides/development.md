# Development guide

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.0      |
| Status       | Current    |
| Last updated | 2026-12-03 |

This guide covers building, running, watching, and hydrating the examples, and what works today. Installing the tools is in the [README](../../README.md#getting-started). Debugging in VS Code is in the [debugging guide](./debugging.md).

The commands were run on macOS (Apple silicon) with Rust 1.100, Node.js 24, and wasm-bindgen-cli 0.2.130. Linux and Windows steps are in the README and were not run while this guide was written.

## 1. Check the setup

```sh
cargo run -q -p penoos-ui-cli --bin penoos -- doctor
```

`doctor` checks rustc, cargo, the wasm32 target, wasm-bindgen, Chrome, and Node. A missing Chrome is a warning and only blocks the browser tests. The exit status is 0 when the required tools are present. Run `scripts/install-dev-tools.sh --check` for the full list without installing anything.

## 2. Build

| Task | Command | Output |
|------|---------|--------|
| Whole workspace, debug | `cargo build --workspace` | `target/debug/` |
| Whole workspace, release | `cargo build --workspace --release` | `target/release/` |
| Same, through the CLI | `cargo run -q -p penoos-ui-cli --bin penoos -- build` | `target/debug/` |
| Browser bundle, release (todo app) | `./examples/todo-ssr-hydrate/build.sh` | `examples/todo-ssr-hydrate/dist/` |
| Browser bundle, debug with symbols | `./examples/todo-ssr-hydrate/build.sh --debug` | `examples/todo-ssr-hydrate/dist/` |

The release bundle is about 224 KB without debug information (`strip = true`). The debug bundle is about 15 MB with DWARF, which the browser debugger needs. Use `--debug` only when you debug in the browser.

`penoos build --ssg` does not generate SSG output yet. It prints a note and runs the workspace build. The blog example writes its static site (see section 4).

## 3. Test

```sh
cargo test --workspace --lib --bins --tests --examples   # native tests, no browser
cargo run -q -p penoos-ui-cli --bin penoos -- test          # runs cargo test --workspace
PATH="$HOME/.local/bin:$PATH" cargo test -p penoos-ui-counter-csr --target wasm32-unknown-unknown   # browser test
```

The browser command runs in headless Chrome through chromedriver. Put chromedriver on `PATH`, and make sure its major version matches Chrome. Any crate with browser tests uses the same command with its own package name.

Before you push, run the gates in [AGENTS.md §4](../../AGENTS.md): fmt, clippy with `-D warnings`, tests, build, rustdoc with `-D warnings`, and `cargo deny check`. The pre-commit and pre-push hooks run most of them once `scripts/install-hooks.sh` has been run.

## 4. Run the examples

| Example | Command | What you see |
|---------|---------|--------------|
| Todo, server-rendered and hydrated | See section 5 | A todo list in the browser, hydrated without a second fetch |
| Blog, static site (SSG) | `cargo run -q -p penoos-ui-blog-ssg --bin blog-ssg -- target/blog-dist` | Writes 6 files: `index.html`, `about/`, `posts/`, `404.html`, `sitemap.xml` |
| PWA, offline | `cargo run -q -p penoos-ui-pwa-offline --bin pwa-offline -- --addr 127.0.0.1:8090` | Prints `listening on http://127.0.0.1:8090`. The page, `sw.js`, and the manifest load. Build output goes to `dist` by default. |
| Module swap spike | `node examples/module-swap-spike/swap-test.mjs` | Prints "all checks passed". It needs Node.js and the wasm32 target. |
| Component gallery, client-side | `./examples/component-gallery/build.sh && python3 -m http.server --directory examples/component-gallery/dist 8081` | A searchable catalog of all components, with live variants and links to their docs and sources at `http://127.0.0.1:8081/` |
| Counter, client-side | `cargo test -p penoos-ui-counter-csr --target wasm32-unknown-unknown` | A browser test. It has no page to open (see KL-EX-CSR-01). |
| Responsive dashboard | `cargo test -p penoos-ui-responsive-dashboard` | Host tests only (KL-DASH-02). |
| Platform sample | `cargo test -p penoos-ui-platform-sample` | Host tests with platform fakes. |
| Desktop hello | `cargo run -p penoos-ui-desktop-hello` | Exits with status 2 and a message. No window opens yet (KL-EX-DESK-01). |
| GTK hello | `cargo run -p penoos-ui-native-gtk-hello` | Exits with status 2 and a message. No window opens yet (KL-EX-GTK-01). |

The desktop and GTK examples are scaffolding. They are listed so you know the status. Their limits are in each example's `docs/known-limits.md`.

## 5. Server rendering and hydration (todo app)

Hydration means the server sends HTML, and the browser attaches the same view to it without rebuilding it. The state comes from the page, not from a second request.

Step by step:

1. Build the browser bundle:

   ```sh
   ./examples/todo-ssr-hydrate/build.sh
   ```

2. Start the server. It renders the page and serves the bundle from `dist/`:

   ```sh
   cargo run -p penoos-ui-todo-ssr-hydrate --bin server -- --addr 127.0.0.1:8080 --static examples/todo-ssr-hydrate/dist
   ```

   Wait for `listening on http://127.0.0.1:8080`. Stop it with Ctrl+C.

3. Open `http://127.0.0.1:8080/` in a browser. Or check it from a terminal:

   ```sh
   curl -s http://127.0.0.1:8080/ | grep -o 'id="penoos-data"'   # the loader data is in the page
   curl -s -o /dev/null -w "%{http_code}\n" http://127.0.0.1:8080/init.js   # 200
   ```

What happens:

- The server writes the page HTML and a `<script type="application/json" id="penoos-data">` element with the loader data.
- `init.js` loads `pkg/penoos_ui_todo_ssr_hydrate.js` and the wasm module.
- The client reads the data from the page and hydrates the view. It does not fetch the list again.
- Add a todo: the form calls the `add_todo` server function. The list updates in place.

The server refuses paths outside `dist/`. A request such as `/../Cargo.toml` returns 404.

The browser test that checks hydration, no refetch, XSS, CSRF, and static files is in `examples/todo-ssr-hydrate/e2e/`. Run it with `cd examples/todo-ssr-hydrate/e2e && npm install && npm test`. It needs Chrome, and `CHROME_PATH` if Chrome is not at `/usr/bin/google-chrome`.

## 6. Build and watch

Today the loop is manual. Each step is a command you run again:

```sh
./examples/todo-ssr-hydrate/build.sh          # after a change in the client code
cargo run -p penoos-ui-todo-ssr-hydrate --bin server -- --static examples/todo-ssr-hydrate/dist   # after a change in the server code; stop the old one first
```

`penoos serve --dir <dist>` only checks that the folder exists and prints the address. It does not serve files, watch them, or push changes to the browser (KL-CLI-02). To serve a bundle, use `python3 -m http.server --directory <dist> <port>`, as the gallery and the **gallery: serve (background)** task do.

`penoos dev` serves a dist folder, watches the source tree, runs a build command after each change, and reloads the open pages. Section 7 describes it.

You can use a third-party file watcher in the meantime, such as `cargo-watch`. This is not part of the project, and this guide has not verified it in this repository:

```sh
cargo install --locked cargo-watch
cargo watch -w crates -w examples -x "build -p penoos-ui-todo-ssr-hydrate --lib --target wasm32-unknown-unknown"
```

## 7. Hot reload

`penoos dev` runs the loop for you: it serves the bundle, watches the sources, runs a build command after each change, and reloads every open page when the build succeeds.

```sh
./examples/component-gallery/build.sh --debug            # first build, so dist/ exists
cargo run -q -p penoos-ui-cli --bin penoos -- dev \
  --dir examples/component-gallery/dist \
  --watch examples/component-gallery \
  --build "examples/component-gallery/build.sh --debug"
```

Open `http://127.0.0.1:8080/`. The options are:

| Option | Default | Meaning |
|--------|---------|---------|
| `--dir` | `dist` | The folder to serve. It must exist. |
| `--addr` | `127.0.0.1:8080` | The address to listen on. The server answers only local requests. |
| `--watch` | `.` | The folder to watch. `target`, `dist`, `node_modules`, and hidden folders are skipped. |
| `--build` | none | A shell command run after each change. A reload happens only when it succeeds. |

The page reloads from the start. Its state is not kept until view hot patches exist (KL-HMR-01). Stop the command with Ctrl+C.

What is missing, with the limit that tracks it:

- View hot patches and the client runtime that applies them (KL-HMR-01, P0). Changes reload the whole page.
- CSS swap without a reload and the error overlay (KL-HMR-02, KL-HMR-03). A failed build prints its error in the terminal and does not reload the page.
- The WebSocket patch channel (KL-DEV-02). Reloads use server-sent events.
- Native event-based watching (KL-DEV-03). The watcher polls.
- `examples/module-swap-spike` shows that a wasm logic module can be replaced at runtime while its state survives. It is a spike and not part of the framework. Run it with `node examples/module-swap-spike/swap-test.mjs`.

The roadmap for these items is in [doc 08](../architecture/drafts/08-tooling-cli-devtools.md) and [doc 10](../architecture/drafts/10-roadmap.md), Phase 6.

## 8. Logging

There is no logging framework yet. The examples print to standard output and to standard error with `println!` and `eprintln!`. The 3D plan proposes structured logging by category, with `tracing` in the pure crates (F3D-DBG-01 and OQ-3D-09 in [doc 30](../architecture/drafts/30-3d-feature-plan.md)). Until a framework logger exists, use `eprintln!` and remove it before you commit.

## 9. Troubleshooting

| Symptom | Cause and fix |
|---------|---------------|
| `wasm-bindgen` fails with a version error | The CLI and the `wasm-bindgen` crate must match. Every `Cargo.toml` pins `=0.2.130`, so run `cargo install --locked wasm-bindgen-cli --version 0.2.130`. The install script does not pin the version yet (KL-CLI-09). |
| `Address already in use` | Another process has the port. Use `--addr 127.0.0.1:8081` or stop the old server. |
| Browser tests fail to start chromedriver | The chromedriver major version differs from Chrome. Install the matching one and put it on `PATH`. |
| Browser test cannot find Chrome | Set `CHROME_PATH` to the Chrome binary. |
| macOS blocks chromedriver on first run | Allow it in System Settings, or remove the quarantine flag with `xattr -d com.apple.quarantine <path-to-chromedriver>`. |
| `build.sh` fails on Windows PowerShell | Run it from Git Bash, or use WSL2. The script is written for bash. |
| rust-analyzer shows native code as inactive | The workspace sets `rust-analyzer.cargo.target` to `wasm32-unknown-unknown` in `.vscode/settings.json`. Native code is analyzed with the wasm cfgs. Change the target for native work, or switch it back for wasm work. |
| The release wasm has no symbols | Expected. The release profile strips the binary. Use `build.sh --debug` to debug it. |
