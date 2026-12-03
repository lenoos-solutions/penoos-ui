# Debugging guide

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.0      |
| Status       | Current    |
| Last updated | 2026-12-03 |

This guide explains how to debug the examples and the crates in VS Code: native binaries, unit and integration tests, attaching to a running process, and the todo app in the browser. For building and running the examples, see the [development guide](./development.md).

The launch and task files are in `.vscode/` and are committed, so every contributor gets the same configurations. The debugger sessions were not run by the authors in a VS Code window while this guide was written. The configurations were checked against `cargo` and the example scripts. If a launch fails, check the troubleshooting table in section 8 first.

## 1. Set up VS Code

1. Open the repository root, not a subfolder, so `${workspaceFolder}` resolves.
2. Install the recommended extensions when VS Code asks. They are listed in `.vscode/extensions.json`:
   - **rust-analyzer** (`rust-lang.rust-analyzer`) for editing and breakpoints in Rust code.
   - **CodeLLDB** (`vadimcn.vscode-lldb`) for native Rust binaries and tests.
3. The browser debugger, `pwa-chrome`, is part of VS Code's built-in JavaScript debugger. No extra extension is needed.
4. Open the Run and Debug view (Ctrl+Shift+D, or Cmd+Shift+D on macOS). The configurations below appear in the dropdown.

`.vscode/settings.json` sets `rust-analyzer.cargo.target` to `wasm32-unknown-unknown`. Analysis then uses the wasm `cfg` flags. Native-only code may look inactive. This is a team setting and is not changed by this guide.

## 2. Launch configurations

Start a configuration with F5, or pick it in the dropdown. The native configurations build the binary with cargo before they start, so you do not need to run the build yourself.

| Name in the dropdown | Starts | Use it for |
|----------------------|--------|------------|
| CLI: penoos doctor | `penoos doctor` | Stepping through the tool check |
| Registry: penoos-ui-registry index | `penoos-ui-registry index` | Registry index generation |
| Example: todo-ssr-hydrate server (native) | The todo server on 127.0.0.1:8080 | Server rendering, server functions, and the static file handler |
| Example: blog-ssg (writes target/blog-dist) | The blog SSG | Static generation |
| Example: pwa-offline server | The PWA server on 127.0.0.1:8090 | Service worker and the release endpoint |
| Example: desktop-hello (native mode) | The desktop example | It exits with status 2 today (KL-EX-DESK-01) |
| Example: native-gtk-hello | The GTK example | It exits with status 2 today (KL-EX-GTK-01) |
| Test: unit tests of a package (pick one) | `cargo test --no-run --lib` for the package you pick | Breakpoints in unit tests of any package |
| Test: integration test of a package (pick package and name) | The test file in `tests/` that you name | Breakpoints in integration tests |
| Attach: running native process (LLDB) | Attaches to a process you pick | A server you started yourself |
| Attach: Chrome on port 9222 (todo app) | Attaches to Chrome with remote debugging | Browser (wasm) debugging of the todo app |
| Launch Chrome: todo app (debug wasm) | Builds the debug bundle, starts the server, and opens Chrome | Browser debugging in one step |
| Attach: Chrome on port 9222 (component gallery) | Attaches to Chrome with remote debugging | Browser (wasm) debugging of the component gallery |
| Launch Chrome: component gallery (debug wasm) | Builds the gallery bundle, serves it on 127.0.0.1:8081, and opens Chrome | Browser debugging in one step |
| Test: component gallery (catalog and demo tests) | `cargo test -p penoos-ui-component-gallery` | Breakpoints in the catalog, search, and demo tests |

The package picker lists all 54 workspace packages, so every crate can be debugged. A package with no library target has no unit-test executable. Use the binary configurations or the integration tests for those crates.

## 3. Debug a native example

1. Open `examples/todo-ssr-hydrate/src/bin/server.rs` and set a breakpoint in the request handler.
2. Choose **Example: todo-ssr-hydrate server (native)** and press F5. The server starts on `127.0.0.1:8080`.
3. Open `http://127.0.0.1:8080/` in a browser. The breakpoint is hit on the first request.
4. Step with F10 (over) and F11 (into). Inspect variables in the Variables pane.

Set breakpoints in any crate the example uses. The debugger stops in the crate's Rust source, not in the generated code.

## 4. Debug tests

**Unit tests of any package.** Choose **Test: unit tests of a package (pick one)**, then pick the package. The configuration runs `cargo test --no-run --lib --package=<package>`, selects the single library test executable, and starts it under the debugger. Put a breakpoint in a `#[test]` function and press F5.

**Integration tests.** Choose **Test: integration test of a package (pick package and name)**, pick the package, then type the test file name without `.rs`. For example, package `penoos-ui-pdf-core` and name `document` debugs `crates/domain/penoos-ui-pdf-core/tests/document.rs`.

**Browser tests (wasm).** These configurations do not run wasm tests. The browser test runner starts headless Chrome for them, with `cargo test --target wasm32-unknown-unknown`. Debug those with Chrome DevTools, as described in section 6.

## 5. Attach to a running native process

Attaching is useful when a server runs in a terminal and you want to debug it without restarting.

1. Build the binary: `cargo build -p penoos-ui-todo-ssr-hydrate --bin server`.
2. Start it directly, not through `cargo run`. `cargo run` is a separate process, and you would attach to the wrong one:

   ```sh
   ./target/debug/server --addr 127.0.0.1:8080 --static examples/todo-ssr-hydrate/dist
   ```

3. Choose **Attach: running native process (LLDB)**, then pick the `server` process in the list.
4. Set breakpoints and continue. On macOS, the system may ask you to allow developer tools access. Allow it, then attach again.

## 6. Debug the todo app in the browser (wasm)

The browser code is compiled to wasm. The release bundle has no symbols, so debug the browser with the debug bundle.

**Option A: one step.** Choose **Launch Chrome: todo app (debug wasm)** and press F5. VS Code runs the task **todo: build and serve (debug)**, which builds the debug bundle and starts the server. Then it opens Chrome at `http://127.0.0.1:8080/`. When you stop the session, the server task may keep running. Stop it from Terminal > Terminate Task if port 8080 is still in use.

**Option B: attach to Chrome you started.** Start Chrome with remote debugging on port 9222. Use a separate profile so that your normal profile is not affected:

| OS | Command |
|----|---------|
| macOS | `"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --remote-debugging-port=9222 --user-data-dir=/tmp/penoos-chrome` |
| Linux | `google-chrome --remote-debugging-port=9222 --user-data-dir=/tmp/penoos-chrome` |
| Windows | `"C:\Program Files\Google\Chrome\Application\chrome.exe" --remote-debugging-port=9222 --user-data-dir=%TEMP%\penoos-chrome` |

Then open `http://127.0.0.1:8080/` in that Chrome, start the server yourself (or run the **todo: serve (background)** task after **todo: build wasm (debug)**), and choose **Attach: Chrome on port 9222 (todo app)**.

**Breakpoints in Rust.** Chrome shows the Rust source of a wasm module only when the DWARF extension is installed. Install the Chrome extension named "C/C++ DevTools Support (DWARF)" from the Chrome Web Store. Then open the Sources panel in DevTools, and the Rust files appear under the wasm module. The extension's name can change, so search the Web Store if you do not find it.

**Breakpoints in JavaScript.** Set them in `examples/todo-ssr-hydrate/dist/init.js` or `dist/pkg/penoos_ui_todo_ssr_hydrate.js`. These work with any bundle.

## 7. Tasks

Run tasks with Terminal > Run Task. The build tasks are the same commands as in the [development guide](./development.md).

| Task | Runs | Notes |
|------|------|-------|
| workspace: build | `cargo build --workspace` | Default build task (Ctrl+Shift+B) |
| workspace: test | `cargo test --workspace --lib --bins --tests --examples` | Problems appear in the Problems pane |
| workspace: clippy | Clippy with `-D warnings` on the same targets | The same gate as AGENTS §4 |
| todo: build wasm (release) | `examples/todo-ssr-hydrate/build.sh` | Stripped bundle, no symbols |
| todo: build wasm (debug) | `examples/todo-ssr-hydrate/build.sh --debug` | Bundle with DWARF for the browser debugger |
| todo: serve (background) | The todo server on 127.0.0.1:8080 | Runs in the background. VS Code waits for `listening on` before it reports the task as started. |
| todo: build and serve (debug) | The debug build, then the background server | The pre-launch task for Option A |
| gallery: build wasm (debug) | `examples/component-gallery/build.sh --debug` | Debug bundle with DWARF |
| gallery: serve (background) | `python3 -m http.server` on 127.0.0.1:8081 for `dist/` | Runs in the background. VS Code waits for `Serving HTTP` before it reports the task as started. |
| gallery: build and serve (debug) | The debug build, then the background server | The pre-launch task for the gallery launch configuration |

The wasm tasks run `build.sh` through bash. On Windows the task uses `bash.exe`, so install Git for Windows, or use WSL2 and open VS Code in WSL.

## 8. Troubleshooting

| Symptom | Cause and fix |
|---------|---------------|
| The launch fails with "cannot find executable" | Build the package once with `cargo build -p <package>`, then start the launch again. Check that the package has a library or binary target. |
| Breakpoints show as unbound in Rust code | Rebuild in debug (`cargo build`). Release builds are optimized, and some lines may be removed. |
| Breakpoints in the browser are not hit | The bundle is a release build. Run `build.sh --debug`, then reload the page. |
| Chrome attach fails | Chrome was not started with `--remote-debugging-port=9222`, or another process uses that port. Close all Chrome windows, then start it with the flag. |
| The launch fails with "address already in use" | An old server still runs. Stop it from the terminal or the task list, then start again. |
| Attach cannot find the process | Attach to the binary started from `./target/debug/`, not to `cargo run`. |
| Linux refuses to attach (ptrace) | The kernel's `ptrace_scope` setting blocks attaching to a process you did not start. Start the process from the debugger instead of attaching. |
| `pwa-chrome` is not available | Update VS Code. The JavaScript debugger is built into VS Code, so an old version may not have it. |

## 9. Notes

- **Release binaries have no symbols.** The workspace release profile sets `strip = true`. Build in debug for any debugging session.
- **Debug bundles are large.** The debug wasm is about 15 MB with DWARF, and the release bundle is about 224 KB. Use the debug bundle only for debugging, and the release bundle for performance measurements.
- **Logging is `println!` and `eprintln!`.** No logging framework exists yet. Remove temporary prints before you commit (see [development guide §8](./development.md)).
- **Wasm tests are not debugged by these configurations.** Use Chrome DevTools for them. The browser test output names the assertion that failed.
- **Limits.** The `penoos dev` command, file watching, and hot reload are not implemented. See the [development guide §6 and §7](./development.md) for the current manual loop and KL-CLI-01 and KL-HMR-01 for the plan.
