# penoos-ui-devserver: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-DEV-02 | P0 | Channel | There is no WebSocket channel for view patches. Reloads use server-sent events on `/__penoos/events`, which carry only a reload signal. FR-17 asks for hot reload over WebSocket. | Add the WebSocket channel with a per-session token ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) §2 and the security notes; [roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 3). |
| KL-DEV-03 | P1 | Watcher | The watcher polls the watched folders every 500 ms and compares modification times and sizes. Polling costs CPU on large trees, and AGENTS §6 asks for event-driven updates. | Use native file events, such as the `notify` crate. Add it with a `cargo deny` check and a reason in the commit ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) §2). |
| KL-DEV-04 | P1 | Access | The event stream has no per-session token. The server answers only requests whose `Host` names the loopback address, which blocks cross-site reads and DNS rebinding, but another local process can read reload events. | Print a token when the dev server starts and require it on `/__penoos/events` ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) security notes). |
| KL-DEV-05 | P2 | Errors | A failed build prints its error in the terminal and does not reach the browser. | Send build errors on the event stream and show them in the error overlay (KL-HMR-03). |

Last reviewed: 2026-12-04.
