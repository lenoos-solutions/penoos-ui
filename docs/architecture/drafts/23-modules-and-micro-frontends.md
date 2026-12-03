# 23 — Modules, Micro-Frontends, and Lazy Loading

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. Goals and non-goals

Goals:

- Split a large app into independently built and deployed modules (micro-frontends).
- Load code lazily, at build time (route chunks) or at run time (a module that is not in the shell build).
- Register and unregister routes, stores, directives, i18n catalogs, and ACL rules while the app runs ([05](./05-reactivity-router-state.md) §4.8).
- Keep one copy of the shared runtime, theme, locale, and access providers ([22](./22-providers-i18n-and-access.md)).
- Fail one module without taking down the shell.

Non-goals (1.0):

- Sharing reactive graphs between modules at the signal level. Modules talk through typed events and store contracts.
- Loading modules written in other frameworks. Other UI frameworks run inside an iframe or a custom element boundary (§4.3).
- Hot module swap of a module in production.

## 2. Terms

| Term | Meaning |
|------|---------|
| Shell | The app that owns the root router, the providers, and the module registry. |
| Module | A built unit with a manifest, one wasm entry, optional assets, and optional routes and stores. |
| Remote | A module loaded from a URL that is not part of the shell build. |
| Contract | The typed interface a module exports and a shell expects: routes, stores, events, and API version. |
| Slot region | A named place in the shell layout where a module can mount a view. |

## 3. Module unit and manifest

Every module ships a `penoos-module.json` next to its entry. The shell reads it before loading any code.

```text
{
  "name": "reports",
  "version": "2.3.1",
  "api": "^1.4",                       // the shell runtime API range this module needs
  "entry": "reports.<hash>.wasm",
  "integrity": "sha384-...",           // SRI for the entry and each asset
  "routes": ["/reports", "/reports/:id<u64>"],
  "stores": ["reports.filters", "reports.cache"],
  "permissions": ["network:api.example.com", "storage:indexeddb"],
  "provides": { "events": ["reports.exported"] },
  "consumes": { "events": ["auth.changed"], "stores": ["session"] },
  "signature": "ed25519:..."           // optional, see §8
}
```

- The manifest is the contract. Permissions follow the plugin model in [09](./09-extensibility-testing-docs.md) §1.3.
- `api` is a semver range against the shell runtime's public API ([09](./09-extensibility-testing-docs.md) §1.5). A module outside the range is refused with a stable diagnostic (`PENOOS-W010`).
- A module must not bundle its own copy of `penoos-core`, `penoos-ui-router`, `penoos-ui-i18n`, or the providers in [22](./22-providers-i18n-and-access.md). Those are singletons owned by the shell. The build fails if a module links one of them directly (see §6).

## 4. Composition

### 4.1 Route-level composition (default)

The shell owns the router. A module contributes a route subtree that renders into the shell outlet.

```text
// Shell registry, illustrative
app.modules().lazy("reports", "/modules/reports/", routes_from_manifest);
```

- The route `/reports` is declared in the manifest. Its component is loaded when the route is first entered.
- Navigation to a module route first loads the module, then runs the guards from [05](./05-reactivity-router-state.md) §4.3 and §4.7, then mounts.

### 4.2 Slot-region composition

A module mounts a view into a named region in the shell layout (for example `sidebar.widgets` or `dashboard.card`). The region uses the slot model in [05](./05-reactivity-router-state.md) §2.5.

- A region lists its accepted modules and the props they receive. Props are typed, one-way, as in §2.1 of [05](./05-reactivity-router-state.md).
- A module that is not in the region's list cannot mount there.

### 4.3 Element boundary (for other frameworks)

- A module can export a custom element (`penoos-element`) so a non-Penoos app can host it. The element has the same props and events as a component, expressed as attributes and DOM events.
- Use this for legacy or third-party UIs. It costs a separate DOM and style scope.

## 5. Lifecycle and registration

States of a remote module:

```mermaid
stateDiagram-v2
    [*] --> Unloaded
    Unloaded --> Fetching: route or event requests it
    Fetching --> Verifying: bytes received
    Verifying --> Initializing: integrity and signature ok
    Verifying --> Failed: mismatch or bad signature
    Initializing --> Ready: register() returns handle
    Initializing --> Failed: register() rolled back
    Ready --> Unloading: unregister()
    Unloading --> Unloaded: scopes disposed, stores dropped
    Failed --> Fetching: retry with backoff (max 3)
```

- **Fetching** uses the fetch module with a timeout and retry policy ([04](./04-platform-and-web-apis.md) §3.3).
- **Verifying** checks the SRI hash from the manifest and the optional signature (§8). Nothing runs before verification.
- **Initializing** calls the module's `init(app)`, which returns a `ModuleContribution` and calls `app.register(...)` ([05](./05-reactivity-router-state.md) §4.8).
- **Unloading** unregisters in reverse order. Persisted stores keep their data (see [05](./05-reactivity-router-state.md) §11.6).

Loading modes:

| Mode | When | Used for |
|------|------|----------|
| Build-time chunk | Route `component = lazy(...)` in the shell build | Pages owned by the same team |
| Run-time remote | Manifest URL in the module index | Pages deployed on their own cadence |
| Eager | Listed in the shell config and loaded at start | Providers and always-on widgets |
| Prefetch | On link hover or viewport entry | Likely next routes |

## 6. Shared dependencies

| Shared singleton | Owned by | Module rule |
|------------------|----------|-------------|
| Reactive core and runtime ABI | Shell (`penoos-core`) | Modules link the shell's copy through the ABI version check; no private copy |
| Router | Shell | Modules register routes; they never create a router |
| Theme, locale, layout, and ACL providers | Shell ([22](./22-providers-i18n-and-access.md)) | Modules read providers through hooks; they never install one |
| Icon set and design tokens | Shell ([07](./07-ui-components-and-styling.md) §10, [19](./19-theming-and-configuration.md)) | Modules use the shell's tokens; module-local tokens are scoped under the module's name |

The build script for a module lists its dependencies and fails if a singleton is bundled. This is the same dependency-rule check used for the crate layers ([09](./09-extensibility-testing-docs.md) §2.3).

Version policy: the shell publishes a major runtime ABI number. A module built against a different major is refused. Minor changes are additive and accepted.

## 7. Failure and recovery

| Situation | Behavior |
|-----------|----------|
| Fetch timeout or 5xx | Retry with backoff, up to three times. Then the route shows the module error view with a retry button. |
| Integrity mismatch | Refuse to run. Log a security event (no payload). Do not retry the same URL. Fall back to the previous module version if the index lists one. |
| Init throws | Roll back `register`, dispose partial scopes, show the module error view. The shell keeps running. |
| Module crashes at run time | Error boundary per module ([05](./05-reactivity-router-state.md) §2.6). Other modules and the shell keep working. |
| Bad deploy | The module index points to the previous version. Rollback changes only the index, not the module files (see [24](./24-build-package-deploy-and-cicd.md) §6). |
| Offline and the module is not cached | The route shows the offline state from the PWA layer ([06](./06-rendering-modes-and-targets.md)). |

## 8. Security

- **Integrity**: SRI hashes in the manifest for the entry and every asset. The shell checks them before instantiation.
- **Signatures**: a module index can be signed. The shell trusts only the configured public keys. This is optional in 1.0 and required for remote modules from third parties.
- **Origins**: the shell has an allowlist of module origins. A module on another origin is refused, and the allowlist itself comes from the shell config, not from the module ([15](./15-quality-security-accessibility.md) §3.1 SSRF and redirect rules).
- **Permissions**: a module can use only the permissions in its manifest. A call to an unlisted API fails with a typed error.
- **CSP**: remote origins are added to `script-src` and `connect-src` from the allowlist only. No `unsafe-eval`.
- **Access control**: a module's routes carry `meta.access` like any other route ([22](./22-providers-i18n-and-access.md) §6.2). A module cannot grant itself permissions.

## 9. Versioning and compatibility

- Module versions use semver. The `api` range in the manifest is checked at load time.
- A breaking change to a module's routes or events is a major version. The shell can keep two versions in the index during a transition.
- The shell lists supported module APIs in its changelog. Removing an API is a major shell release.

## 10. Developer workflow

- `penoos module new <name>` creates a module crate with a manifest template.
- `penoos module dev` runs the module next to a shell in dev mode and reloads on change ([08](./08-tooling-cli-devtools.md) §2).
- `penoos module build` produces the module directory and the manifest with SRI hashes ([24](./24-build-package-deploy-and-cicd.md) §2.3).
- `penoos module verify <dir>` checks the manifest, the hashes, the API range, and the singleton rule.

## 11. Testing

- Contract tests: each module's manifest matches its exports (routes, stores, events).
- Load tests with simulated network: slow, failed, and corrupt bytes. See [09](./09-extensibility-testing-docs.md) §2.4.
- Registration tests: `register` then `unregister` returns the shell to its previous state.
- Isolation tests: a module that panics in `init` does not stop other modules or the shell.
- End-to-end: a shell loads two remote modules, navigates between them, unloads one, and checks that its routes are gone and its persisted store survives.

## 12. Open items

Register IDs: OQ-MOD-01 to OQ-MOD-03 in [20](./20-decisions-and-open-questions.md).

- Whether modules share one wasm instance and reactive arena with the shell, or run as separate instances with a message ABI. Default: separate instances, shared runtime through the ABI. OQ-MOD-01.
- Whether module manifests are signed in 1.0 for first-party modules, or only for third-party modules. Decision: sign all modules in 1.0, first-party included, so integrity (A08) covers every loaded module. OQ-MOD-02.
- Whether slot regions accept modules from a registry at run time, or only from the shell config. OQ-MOD-03.

## 13. Change log for this document

- 0.2.1 (2026-11-29): OQ-MOD-02 accepted: sign all modules in 1.0, first-party included (register 20 v0.10.0).
- 0.2.0 (2026-11-29): OQ-MOD-02 leaning recorded in §12: sign all modules in 1.0, first-party included (Leaning, not Accepted).
- 0.1.0 (2026-11-28): first draft. Module manifest, composition modes, lifecycle and states, shared singletons, failure and recovery, security, versioning, developer workflow, and tests.
