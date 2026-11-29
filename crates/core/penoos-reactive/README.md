# penoos-reactive

Fine-grained reactive core for Penoos UI. It provides signals, memos, effects, batching, and ownership scopes.

- Architecture: [docs/architecture/drafts/05-reactivity-router-state.md](../../../docs/architecture/drafts/05-reactivity-router-state.md) §1 and [ADR-001](../../../docs/architecture/drafts/adr/ADR-001-reactive-model.md).
- Dependencies: none (ADR-003).
- Threading: the runtime is thread-local. Handles are `!Send` and `!Sync`.

## Quick example

```rust
use penoos_reactive::{effect, Memo, Signal};

let count = Signal::new(1);
let doubled = Memo::new(move || count.get() * 2);
effect(move || println!("doubled = {}", doubled.get()));
count.set(5); // prints "doubled = 10"
```

## Behaviour

| Concept | Semantics |
|---|---|
| `Signal` | Writable value. `get` and `with` track reads. `set` and `update` notify subscribers. |
| `Memo` | Lazy derived value. It recomputes only after a source changes and is read. It notifies subscribers only when the value differs (`PartialEq`). |
| `effect` | Runs once immediately, then again when a dependency changes. Dependencies are rebuilt on each run. |
| `watch` | Calls `callback(new, old)` on change. The first run only records the value. |
| `batch` | Defers effect runs until the closure returns. |
| `untrack` | Runs a closure without subscribing to its reads. |
| `Scope` | Owns the nodes created inside `run`. `dispose` stops their effects and frees their storage. |

Errors are panics with clear messages: reading a disposed value, a memo that reads itself, and effects that write their own dependencies in an endless loop (capped at 100,000 runs per flush).

## Testing

```sh
cargo test -p penoos-reactive
cargo test -p penoos-reactive --doc
```
