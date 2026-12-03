# penoos-ui-cli: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-CLI-01 | P0 | Dev loop | `penoos dev` is not implemented. It needs the dev server, file watcher, and hot reload ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) command table, P0). | Add the command on `penoos-ui-devserver` and `penoos-ui-hot-reload` (KL-DEV-01, KL-HMR-01). |
| KL-CLI-02 | P1 | Serve | `serve` only validates the dist folder and prints the address. It does not serve files, and it has no watch integration. | Add live static serving and watch integration ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 1). |
| KL-CLI-03 | P1 | Update | `penoos update` with a diff is not implemented. `add` and `list` exist. | Add `update`, using the registry checksums to refuse overwriting an edit ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 2). |
| KL-CLI-04 | P1 | Quality | `penoos fmt` and `penoos lint` are not implemented. | Add both, with the rule set in [doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) §3.1 ([roadmap](../../../../docs/architecture/drafts/10-roadmap.md) Phase 6, step 8). |
| KL-CLI-05 | P1 | Native | `penoos native` is not implemented: build, run, and package helpers for GTK, Android, iOS, and desktop. | Add the command ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) command table, P1). |
| KL-CLI-06 | P1 | PWA | `penoos pwa generate` is not implemented. The build does not generate the manifest or service worker either. | Add the command, and run it from `build` ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) command table, P1). |
| KL-CLI-07 | P1 | Plugins | `penoos plugin list`, `install`, and `run` are not implemented. | Add the commands on the plugin host ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) and [doc 09](../../../../docs/architecture/drafts/09-extensibility-testing-docs.md), P1). |
| KL-CLI-08 | P2 | Bench | `penoos bench` is not implemented. | Add the command for the framework benchmark suite ([doc 08](../../../../docs/architecture/drafts/08-tooling-cli-devtools.md) command table, P2). |
| KL-CLI-09 | P1 | Setup | `scripts/install-dev-tools.sh` installs `wasm-bindgen-cli` without a version, so it can differ from the `wasm-bindgen` crate pinned in `Cargo.lock` (0.2.130). A mismatch breaks `examples/todo-ssr-hydrate/build.sh`. | Read the version from `Cargo.lock` and install that exact version with `--locked` ([development guide](../../../../docs/guides/development.md) §9). |
| KL-CLI-10 | P1 | Setup | The install script needs bash and a `cc` compiler, so it does not run on native Windows. The manual Windows steps in the [README](../../../../README.md#windows) were not run on Windows. | Write a PowerShell installer that checks MSVC, or verify the manual steps on Windows and record the result ([development guide](../../../../docs/guides/development.md)). |

Last reviewed: 2026-12-02.
