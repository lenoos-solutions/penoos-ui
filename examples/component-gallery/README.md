# penoos-ui-component-gallery

A client-side (CSR) catalog of every Penoos UI component. Search by name or category, and see each component's live variants with links to its documentation and source.

| Feature | Status |
|---------|--------|
| Catalog of 57 components, sorted by title | Done |
| Search by words across title, summary, id, and category | Done |
| Category filter | Done |
| Live variant demos for each component | Done (see [known limits](docs/known-limits.md)) |
| Links to the component docs and source | Done |
| Host tests of the catalog and demos | Done |
| Headless Chrome test of search and filter | Done |

## Run it

```sh
./examples/component-gallery/build.sh          # release bundle
./examples/component-gallery/build.sh --debug  # bundle with DWARF for the browser debugger
python3 -m http.server --directory examples/component-gallery/dist 8081
```

Open `http://127.0.0.1:8081/`. In VS Code, use **Launch Chrome: component gallery (debug wasm)**.

## Test

```sh
cargo test -p penoos-ui-component-gallery                                                  # catalog, search, demos
PATH="$HOME/.local/bin:$PATH" cargo test -p penoos-ui-component-gallery --target wasm32-unknown-unknown   # headless Chrome
```

## Layout

| Path | Contents |
|------|----------|
| `src/catalog.rs` | One entry per component: id (the doc file stem), title, category, summary, and source path |
| `src/search.rs` | Filter by words and category, sorted by title |
| `src/demos/` | Live variants, one module per category |
| `src/page.rs` | The page: search field, category select, count, and cards (wasm only) |
| `tests/catalog.rs` | Host tests: every catalog entry has a doc and a source, and demos render |
| `tests/browser.rs` | Headless Chrome: search and category change the count |
| `static/` | `index.html`, the init script, and the gallery stylesheet |

The catalog ids match the files in [`crates/ui/penoos-ui-components/docs/components/`](../../crates/ui/penoos-ui-components/docs/components/). The host test fails when a component doc has no catalog entry.

## Limits

See [docs/known-limits.md](docs/known-limits.md).
