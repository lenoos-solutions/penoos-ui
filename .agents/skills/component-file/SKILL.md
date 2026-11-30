---
name: component-file
description: Split and implement Penoos UI components with one component per clearly named Rust file.
---

# Component file

Read [AGENTS.md](../../../AGENTS.md) §3.2.1 and use `button.rs` as the implementation sample.

## Steps

1. Name the file from the public component name: `radio-group.rs`, `data-table.rs`, `command-palette.rs`.
2. Put only that component's props, variants, builder methods, render function, helpers and private types in the file.
3. Use `crate::util::*` for shared node/class/attribute helpers. Do not duplicate helpers in another component.
4. Keep public API re-exports in `src/lib.rs`. Remove old aggregate modules after every implementation is moved.
5. Add behavior tests in `tests/<component>.rs` or `tests/components.rs` and one CSS block with the component class.
6. Verify keyboard, focus, screen-reader names, live regions, dark mode and RTL behavior.
