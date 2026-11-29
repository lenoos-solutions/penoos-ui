# penoos-reactive

Fine-grained reactive core for Penoos UI. It provides signals, memos, effects, batching, ownership scopes, and Pinia-style stores.

- Architecture: [docs/architecture/drafts/05-reactivity-router-state.md](../../../docs/architecture/drafts/05-reactivity-router-state.md) §1, §3.1 and [ADR-001](../../../docs/architecture/drafts/adr/ADR-001-reactive-model.md).
- Dependencies: none (ADR-003).
- Threading: the runtime is thread-local. Handles are `!Send` and `!Sync`.

## Quick example

```rust
use penoos_reactive::{define_store, effect, Memo, Signal};

let count = Signal::new(1);
let doubled = Memo::new(move || count.get() * 2);
effect(move || println!("doubled = {}", doubled.get()));
count.set(5); // prints "doubled = 10"

#[derive(Clone, PartialEq)]
struct Cart { items: Vec<u32> }

let cart = define_store("cart", || Cart { items: Vec::new() });
let total = cart.getter(|c| c.items.iter().sum::<u32>());
let add = cart.action("cart/add", |c: &mut Cart, n: u32| c.items.push(n));
add.call(4); // total.get() == 4
```

## Behaviour

| Concept | Semantics |
|---|---|
| `Signal` | Writable value. `get` and `with` track reads. `set` and `update` notify subscribers. |
| `Memo` | Lazy derived value. It recomputes only after a source changes and is read. It notifies subscribers only when the value differs (`PartialEq`). |
| `effect` | Runs once immediately, then again when a dependency changes. Dependencies are rebuilt on each run. |
| `watch` | Calls `callback(new, old)` on change. `old` is `None` only for the `immediate` call (`WatchOptions { immediate: true }`). Without it, the first run only records the value. `flush: WatchFlush::Post` (default) runs after the batch or write. `WatchFlush::Sync` runs during the write, even inside a `batch`. |
| `batch` | Defers effect runs until the closure returns. |
| `untrack` | Runs a closure without subscribing to its reads. |
| `Scope` | Owns the nodes created inside `run`. `dispose` stops their effects and frees their storage. |
| `provide` / `use_context` | Typed context on the owner tree. A descendant gets the nearest provider of its type. Misuse returns `ReactiveError` (`NoOwner`, `Disposed`, `ContextNotFound`). |
| `Store` | `define_store(id, init)`. State lives in a signal. `getter` is a memo, `action` runs in one batch, `patch` is a multi-field transaction, `reset` restores `init`, and `subscribe` observes changes. |

Errors are panics with clear messages: reading a disposed value, a memo that reads itself, and effects that write their own dependencies in an endless loop (capped at 100,000 runs per flush). Owner and context misuse returns `ReactiveError` values instead.

Not yet implemented: the module registry (doc 05 §3.2, Phase 4).

## Testing and benchmarks

```sh
cargo test -p penoos-reactive --lib --bins --tests --examples
cargo test -p penoos-reactive --doc
cargo bench -p penoos-reactive
```

Baseline (`cargo bench`, release profile, one run on the development machine, Linux x86_64). Treat these as a regression reference, not a target:

| Scenario | Time |
|---|---|
| Write one signal, 1000 effects | ~740 µs per write |
| Write source, memo chain depth 100 | ~12 µs per write |
| Batch 10 writes, 100 effects | ~18 µs per batch |
