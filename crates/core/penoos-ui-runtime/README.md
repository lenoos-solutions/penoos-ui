# penoos-ui-runtime

Minimal runtime for Penoos UI: a single-threaded executor and an error boundary. It has no third-party dependencies and no `unsafe` code.

- Architecture: [docs/architecture/drafts/05-reactivity-router-state.md](../../../docs/architecture/drafts/05-reactivity-router-state.md) §2.6, [04-platform-and-web-apis.md](../../../docs/architecture/drafts/04-platform-and-web-apis.md) §5 (async on a minimal executor), and [10-roadmap.md](../../../docs/architecture/drafts/10-roadmap.md) Phase 1.
- Dependencies: none (ADR-003).
- Scheduling of effects is not here. `penoos-ui-reactive` flushes effects after batches. This crate runs async tasks.

## Quick example

```rust
use penoos_ui_runtime::{block_on, guard, Executor};

let mut executor = Executor::new();
executor.spawn(async { println!("ready") });
executor.run_until_idle();

let total = block_on(async { 2 + 2 });
let checked = guard(|| if total > 0 { Ok(total) } else { Err("empty") });
```

## Behaviour

| Item | Semantics |
|------|-----------|
| `Executor::spawn` | Adds a `!Send` future. It is ready on the next `run_until_idle`. |
| `Executor::run_until_idle` | Polls ready tasks until none is ready. Returns the number of polls. Tasks that return `Pending` wait for their waker. |
| `Executor::pending_tasks` | Count of tasks that have not finished. |
| `block_on` | Blocks the current thread until one future completes. Parks between polls. It does not drive spawned tasks. |
| `guard` | Runs a closure and returns `Failed(E)` for an `Err`, or `Panicked(message)` for a panic. Requires an unwinding target. |

## Threading

The executor and its futures are single-threaded. The waker queue is `Send + Sync`, so a waker can fire from another thread. The task itself is polled only by the thread that owns the `Executor`.

## Testing

```sh
cargo test -p penoos-ui-runtime --lib --bins --tests --examples
cargo test -p penoos-ui-runtime --doc
```
