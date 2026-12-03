# penoos-ui-components

Accessible UI components for Penoos UI, with a token-based stylesheet. Each component has one
source file under `src/` and one page under [docs/components](docs/components/README.md).

## Example

```rust
use penoos_ui_components::tooltip;
use penoos_ui_view::{create_text, Slot};

let trigger = Slot::new(|r| create_text(r, "Undo"));
let hint = tooltip(r, "Undo the last change", &trigger);
```

## Known limits

Open limits, their priorities, and the decided out-of-scope items are listed in
[docs/known-limits.md](docs/known-limits.md), as [AGENTS.md §3.5](../../../AGENTS.md) requires.
