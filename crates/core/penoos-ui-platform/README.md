# penoos-ui-platform

Platform port traits for Penoos UI: `Clock`, `KeyValueStore`, and `Network`. Framework code depends only on these traits. Each backend implements them with its own SDK, and tests use the in-memory fakes in `penoos_ui_platform::fake`.

- Architecture: [docs/architecture/drafts/02-architecture-overview.md](../../../docs/architecture/drafts/02-architecture-overview.md) (rules D2–D4) and [10-roadmap.md](../../../docs/architecture/drafts/10-roadmap.md) Phase 2, step 1.
- Dependencies: `std` only (ADR-003). The fakes are single-threaded, matching the web target.

## Quick example

```rust
use penoos_ui_platform::fake::{FakeClock, MemoryStore};
use penoos_ui_platform::{Clock, KeyValueStore};

let clock = FakeClock::new(1_000.0);
clock.advance(250.0);
assert_eq!(clock.now_ms(), 1_250.0);

let store = MemoryStore::new();
store.set("theme", "dark")?;
assert_eq!(store.get("theme").as_deref(), Some("dark"));
```

## Behaviour

| Port | Semantics |
|------|-----------|
| `Clock` | Monotonic milliseconds. `elapsed_since` saturates at zero. `FakeClock` moves only when told to and ignores negative advances. |
| `KeyValueStore` | Synchronous string store. `keys` is sorted. Removing a missing key is not an error. `StorageError` covers quota and unavailability. |
| `Network` | Boxed future, object-safe without an async runtime. HTTP error statuses are `Ok(Response)`. Only transport failures are `NetError`. `FakeNetwork` replays queued results and records each request. |
