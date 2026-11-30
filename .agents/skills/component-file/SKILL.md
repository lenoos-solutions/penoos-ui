---
name: component-file
description: Split and implement Penoos UI components with one component per clearly named Rust file.
---

# Component file

Read [AGENTS.md](../../../AGENTS.md) §3.2.1 and use `button.rs` as the implementation sample.

## Steps

1. Name the file from the public component name: `radio-group.rs`, `data-table.rs`, `command-palette.rs`. A file serves exactly one component. Never put a second component in it, and never name a file after a group (`display.rs`, `extended.rs`, `catalog*.rs`).
2. Put only that component's props, variants, builder methods, render function, helpers and private types in the file. Keep the file small enough to read in one screen of props and one of behavior.
3. Use `crate::util::*` for shared node/class/attribute helpers. Do not duplicate helpers in another component.
4. Keep public API re-exports in `src/lib.rs`. Remove old aggregate modules after every implementation is moved.
5. Document the component in `docs/components/<component>.md` with a title, description, behavior, props table, variants, and an example. Mirror `badge` or `data-grid` on the Leptos catalogue for structure.
6. Add behavior tests in a `#[cfg(test)] mod tests` beside the code. Test each prop, variant, reactive update, keyboard path, and disabled or loading state. Do not test constants or re-exports.
7. Verify keyboard, focus, screen-reader names, live regions, dark mode and RTL behavior.
8. Follow KISS, DRY, SOLID and YAGNI (AGENTS.md §3.0). Comment only code that needs clarification.
