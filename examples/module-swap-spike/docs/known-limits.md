# module-swap-spike: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-SWAP-01 | P1 | Safety | The spike uses raw pointers, so the crate opts out of the workspace `unsafe_code = "forbid"` rule. This is acceptable only at the FFI boundary. | Replace the raw pointers with a safe wrapper that the CLI generates, before any real module uses the swap. |
| KL-SWAP-02 | P1 | State | Changing a state layout needs a migration step, which the spike does not cover. | Add a state migration step to the swap ([roadmap](../../../docs/architecture/drafts/10-roadmap.md) Phase 2, step 6). |
| KL-SWAP-03 | P1 | Hot reload | The spike swaps a plain wasm instance only. The real hot reload path needs the wasm-bindgen build pipeline and a fallback to a full reload when a swap is not possible. | Build the pipeline and the full-reload fallback ([roadmap](../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 4). |

Last reviewed: 2026-12-02.
