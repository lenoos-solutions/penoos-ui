# penoos-ui-backend-gtk: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-GTK-01 | P0 | Capabilities | `supports` returns `true` for every capability, including Clipboard, which has no adapter. Callers that check it are told a feature works when it does not. | Report only the capabilities that have an adapter, and add the adapters under KL-GTK-03. |
| KL-GTK-02 | P1 | Widgets | With the `gtk4` feature, `run_window` shows the body text in one label. It does not map the native tree to GTK widgets. | Map `GtkRenderer` nodes to GTK widgets ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 8, step 1). |
| KL-GTK-03 | P1 | Platform adapters | Clipboard, file dialog, and notification adapters are not implemented. | Add the platform bindings behind the capability layer ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 8, step 3). |

Last reviewed: 2026-12-02.
