# desktop-hello: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-EX-DESK-01 | P1 | Features | The example forwards no features. Native mode prints "GTK 4 support is disabled" and exits with status 2. The `webview` argument prints "needs the webview feature" and exits with status 2, because no `webview` feature exists in the chain. | Forward a `gtk4` and a `webview` feature from this example to the backend, after KL-DESK-01 wires `wry` and KL-GTK-02 maps widgets. Then document the run commands in the [development guide](../../../docs/guides/development.md). |

Last reviewed: 2026-12-03.
