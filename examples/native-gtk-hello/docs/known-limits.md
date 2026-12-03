# native-gtk-hello: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-EX-GTK-01 | P1 | Features | The example has no `gtk4` feature, so `cargo run -p penoos-ui-native-gtk-hello --features gtk4` fails with "does not contain this feature". Without GTK 4 the binary prints "GTK 4 support is disabled" and exits with status 2. The window cannot be opened from this example. | Add `gtk4 = ["penoos-ui-backend-gtk/gtk4"]` to this example's `Cargo.toml`, then document the GTK 4 system packages in the [development guide](../../../docs/guides/development.md). Depends on KL-GTK-02 for real widgets. |

Last reviewed: 2026-12-03.
