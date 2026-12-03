# todo-ssr-hydrate

Phase 4 exit-gate example: a todo app that the server renders, the browser hydrates, and a server
function updates.

| Part | Where | What it shows |
|------|-------|---------------|
| View | `src/lib.rs` | One `app<R: Renderer>` function for the server and the browser. Two-way `model:value`, `<For>`, `on:submit.prevent`. |
| Server | `src/server.rs`, `src/bin/server.rs` | `render_to_string` + `Document`, loader data embedded in the page, `add_todo` and `list_todos` server functions, a strict CSP, safe static files. |
| Browser | `src/client.rs` | `read_data`, `hydrate` (production mode), `call` through `FetchNetwork`. |
| Tests | `tests/server.rs`, `e2e/todo.spec.mjs` | In-process server tests, and a Chrome test of hydration, no refetch, XSS, CSRF, and static files. |

## Run it

```sh
./build.sh                                   # wasm bundle into dist/
cargo run -p penoos-ui-todo-ssr-hydrate --bin server -- --static dist
# open the printed URL
```

## Test it

```sh
cargo test -p penoos-ui-todo-ssr-hydrate        # server tests, no browser
./build.sh && cd e2e && npm install && npm test   # Chrome test; set CHROME_PATH if needed
```

The e2e test needs Chrome or Chromium and `playwright-core` (installed by `npm install` in `e2e/`).
It is not part of the Rust workspace gate, because it needs a browser binary and a wasm build.
