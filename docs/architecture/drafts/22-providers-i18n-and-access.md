# 22 — Providers, Localization, and Access Control

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.3      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

This document designs four app-wide providers that share one contract: theme, layout, locale (i18n), and access (ACL). It also defines the `can` directive, the Penoos form of Vue's `v-can`, and the rule engine behind it. Its sync and async rules check resource authorization at three levels: route, feature, and action. Reactivity, context, and directives come from [05](./05-reactivity-router-state.md). Theme tokens are in [19](./19-theming-and-configuration.md). Decisions and open questions are in [20](./20-decisions-and-open-questions.md).

Vue reference for the `v-can` pattern: [Reusable Vue directives: v-can](https://codeburst.io/reusable-vue-directives-v-can-753bf54e563f).

## 1. Goals and non-goals

Goals:

- One provider contract for theme, layout, locale, and access.
- Localization with typed message keys, plural and select rules, locale fallback, and reactive locale switching.
- Authorization at route, feature, and action level, with one rule engine.
- A `can` directive that reads like `v-can:delete="post"`.
- ACL rules that are sync by default and async when a check needs data.
- Server functions re-check the same rules. UI checks are for user experience only (OWASP A01 in [15](./15-quality-security-accessibility.md)).

Non-goals:

- Login, sessions, identity providers, and password storage are out of scope (see [01](./01-vision-and-scope.md) §1). The app supplies a `Subject` signal, and Penoos reads it.

## 2. Provider model

Each provider:

- Is installed once at the app root. A subtree can install its own provider to override the parent (for example, a dark card inside a light page).
- Exposes a reactive handle through a `use_*` hook. Lookup uses context (05 §2.6).
- Has a `Fake` implementation for tests.

| Provider         | Hook                       | State it holds                              | Defined in |
|------------------|----------------------------|---------------------------------------------|------------|
| `ThemeProvider`  | `use_theme()`              | Mode, resolved mode, active theme           | §3, [19](./19-theming-and-configuration.md) §5 |
| `LocaleProvider` | `use_i18n()`               | Locale, direction, loaded catalogs          | §4 |
| `LayoutProvider` | `use_layout()`             | Shell name, form factor, sidebar state      | §5 |
| `AclProvider`    | `use_can()`, `use_feature()` | Subject signal, rule set, decision cache  | §6 |

```text
app.provide(LocaleProvider::new(["en", "fa", "de"]).default("en"));
app.provide(AclProvider::new(rules).subject(session_signal));

ThemeProvider(mode: Light) {
    Card {
        ThemeProvider(mode: Dark) {       // nearest provider wins
            Panel { ... }
        }
    }
}
```

## 3. Theme provider

The token model, theme definitions, and runtime switching are in [19](./19-theming-and-configuration.md) §3 to §5. This section defines the handle that components use:

```text
struct ThemeHandle {
    mode: Signal<Mode>,          // Light | Dark | System, as set by the app or user
    resolved: Signal<Mode>,      // effective mode after System is resolved
    theme: Signal<Theme>,
    set_mode: fn(Mode),
}
```

- `resolved` follows the OS color scheme through a media-query signal. It does not poll.
- A scoped provider sets the mode for its subtree only. On the web, tokens cascade through custom-property scope. On native, the token table is scoped the same way (see [18](./18-rendering-and-displays.md)).
- Reduced motion and contrast preferences are signals in the same provider (19 §8).
- The chosen mode is persisted under the key `penoos.theme.mode` through the durable state rules in [05](./05-reactivity-router-state.md) §11.

### 3.1 Implementation status (Phase 5 steps 8 and 9)

`ThemeProvider` in `penoos-ui-providers` is the handle (`use_theme`): mode, system preference, resolved theme, and `bind` for `data-theme` and `color-scheme`. `follow_system` keeps the system preference in step with `prefers-color-scheme` through a `MediaSource`. The responsive primitive is in the same crate: `use_media_query` (a signal per query, removed with its scope), `LayoutProvider::follow_media` (form factor from 600 px and 840 px, the `breakpoint.medium` and `breakpoint.expanded` tokens), `Responsive` (one value per form factor, mobile first), and `layout_switch` (one view per form factor, and only the current one is built). `WebMedia` in `penoos-ui-backend-web` wraps `matchMedia`, and `FakeMedia` is the test double. Persisting the user's choice needs the storage layer and is not done.

## 4. Localization (i18n)

### 4.1 Catalogs and keys

Messages live in one file per namespace, per locale. A namespace usually matches a route or a feature.

```toml
# locales/en/posts.toml
"posts.delete.confirm" = "Delete {title}?"
"posts.count" = "{count, plural, one {# post} other {# posts}}"
```

- Message syntax is a subset of ICU MessageFormat: placeholders, `plural`, and `select`.
- Rich text uses typed tags (for example `<b>`) that map to components. Raw HTML is never used in messages (see §9.1 of [05](./05-reactivity-router-state.md)).
- Keys are typed. The build generates a `Key` enum from the default locale, so an unknown key is a compile error. This is the same approach as typed routes in [05](./05-reactivity-router-state.md) §4.5.

```text
let i18n = use_i18n();
view! { <p>{ t!(posts.count, count = posts.len()) }</p> }
```

### 4.2 Locale resolution and fallback

Resolution order, first match wins:

1. Explicit user setting (persisted, see §3).
2. Locale segment in the URL, when the app uses one (`/:locale/...`, typed param per [05](./05-reactivity-router-state.md) §4.5).
3. Cookie (read during SSR).
4. `Accept-Language` header (server only).
5. `navigator.languages` (client only).
6. Default locale.

Fallback follows the locale tag chain. For example, `fa-IR` falls back to `fa`, then to the default. A missing key:

- In dev, logs a warning with the key and locale.
- In production, returns the fallback text and logs once per key. Raw keys are never shown to users.

### 4.3 Reactivity

- `locale` is a signal. Changing it updates only the `t!` bindings that read it (fine-grained updates, §9.1 of [05](./05-reactivity-router-state.md)). The tree is not remounted.
- Catalogs load lazily per namespace and locale. A route's namespace loads with its lazy chunk (05 §4.5). While it loads, the outlet shows the Loading state.

### 4.4 Formatting

- Numbers, dates, currency, lists, and relative time use `Intl` on the web. Calendars, Temporal-style date handling, and the RTL rules are in [07](./07-ui-components-and-styling.md) §12.
- Native and SSR targets without `Intl` use an opt-in ICU4X formatter (OQ-I18N-01). This follows the dependency policy D3 in [11](./11-recommendations-and-decisions.md).
- Plural categories come from CLDR. Arabic has six plural categories, so tests cover all six.

### 4.5 Direction

Locale metadata marks right-to-left languages (for example `ar`, `fa`, `he`, `ur`). `LocaleProvider` sets the direction signal, which feeds the `Direction` context in [07](./07-ui-components-and-styling.md) §5. Styles use logical properties.

### 4.6 SSR and hydration

The server resolves the locale for each request and renders with it. The client receives the same locale in the serialized state. A locale mismatch between server and client is a hydration mismatch, handled by the policy in [06](./06-rendering-modes-and-targets.md).

### 4.7 Build checks

`penoos i18n check` (see [08](./08-tooling-cli-devtools.md)) fails CI when:

- A key is missing from the default locale.
- Placeholder names differ between locales.
- A plural category is not valid for the locale.

It also reports unused keys and the untranslated count per locale.

### 4.8 Implementation status (Phase 5 step 7)

`penoos-ui-i18n` (`crates/framework/penoos-ui-i18n`) implements:

- **Messages**: the ICU subset in §4.1: `{name}`, `plural` (with `=N`, `offset:N`, and `#`), `select`, typed tags (`<b>..</b>`, `<br/>`), and `'` quoting. `other` is required. Limits: 4096 bytes and 8 levels. `format` gives plain text, and `format_rich` keeps tags as structure. An argument is always text, never markup.
- **Plurals**: CLDR categories for English-like languages, French, Portuguese, Persian, Arabic (all six), Russian, Ukrainian, Polish, Hebrew, and the languages with only `other`. Tests cover all six Arabic categories. Fractional counts are `other` until the number formatter exists.
- **Catalogs** from TOML (flat quoted keys or tables), with keys validated. `typed_keys` writes a constant per key. The compile-time `Key` enum from §4.1 is a build step that the CLI will run, so for now code uses `t!(i18n, "key", arg = value)` with plain keys, and `penoos i18n check` finds typos.
- **Resolution**: `resolve` follows §4.2 (user, URL, cookie, `Accept-Language`, `navigator.languages`, default). Tags are normalized, `Accept-Language` is ordered by `q` and bounded, and only a locale from the supported list can win, so untrusted text never becomes the locale.
- **Provider**: `LocaleProvider` holds the locale and the direction as signals. `t` follows the fallback chain (`fa-IR`, `fa`, default), and updates when the locale changes or a catalog is added. A missing key is reported once per locale and key. Production shows nothing and development shows `[missing: key]`, so a raw key never reaches a user. Namespaces are separate catalogs searched in order.
- **Checks**: `check` (the engine of `penoos i18n check`) reports missing keys, extra keys, placeholder mismatches, and plural categories that do not belong to the language as failures, and missing categories and unused keys as warnings, with an untranslated count per locale.

Not yet: `Intl` number, date, and relative-time formatting, the ICU4X formatter (OQ-I18N-01), lazy catalog loading with a route chunk, the CLI command, and the Jalali calendar.

## 5. Layout provider

- A **layout** is a named shell, such as `app`, `auth`, `blank`, `print`, or an app-defined name. Each shell declares named slots: `header`, `sidebar`, `main`, and `footer` (see [05](./05-reactivity-router-state.md) §2.5). The default shell includes a skip link (WCAG 2.4.1 in [15](./15-quality-security-accessibility.md)).
- A route picks its shell with `meta.layout` (05 §4.5). A nested route renders its shell inside the parent's `main` slot. A route with no layout renders bare.
- `LayoutProvider` holds the current shell name, the form factor (from the `Adaptive` rules in [07](./07-ui-components-and-styling.md) §7), and the sidebar open state.
- The `app` shell shows the sidebar as a drawer on compact form factors and as a persistent column on wider ones. The route is the same, only the presentation changes.

```text
app.layout("app", AppShell::new().slots(["header", "sidebar", "main", "footer"]));

struct LayoutHandle {
    shell: Signal<&'static str>,
    form_factor: Signal<FormFactor>,
    sidebar_open: Signal<bool>,
    toggle_sidebar: fn(),
}
```

The sidebar state is session-scoped by default. An app can opt into persistence (OQ-LAYOUT-01).

## 6. Authorization

### 6.1 Concepts

| Term | Meaning | Example |
|------|---------|---------|
| Subject | Who is asking. Supplied by the app as `Signal<Option<Subject>>`, with `id`, `roles`, `permissions`, and typed `attributes`. | `Subject { id: 7, roles: ["editor"] }` |
| Action | A namespaced verb. | `post.delete` |
| Resource | A typed value that implements a `Resource` trait with `kind()` and `id()`. | `Post { id, owner, team }` |
| Feature | A named capability, checked as an action in the `feature.` namespace. | `feature.billing.export` |
| Decision | `Allow`, `Deny`, or `Undecided` for sync rules. `Pending` is added for async checks. | |

### 6.2 Three levels, one engine

| Level | Declared | Checked | Denied behavior |
|-------|----------|---------|-----------------|
| Route | `meta.access = Access::action("admin.read")` | Router guard before entering (05 §4.3) | Redirects to `meta.access.fallback` (default `/403`) |
| Feature | `Gate(feature = "billing.export") { ... }` with a `fallback` slot | Component render | Renders the `fallback` slot instead |
| Action | `can:delete={post}` directive | Directive mount and update | Element is removed, disabled, or hidden (§6.3) |

Route and feature checks have no resource; they check the action alone. The same `acl.check(action, resource)` call serves all three levels.

### 6.3 The `can` directive (Vue `v-can`)

Vue's `v-can` binds an action to a resource on one element. Penoos keeps the same shape:

| Vue | Penoos template |
|-----|-----------------|
| `v-can:delete="post"` | `can:delete={post}` |
| `v-can:edit="post"` | `can:edit={post}` |

The `v-` prefix is not used, because Penoos templates use prefixes such as `on:`, `bind:`, and `use:` (see §9.1 of [05](./05-reactivity-router-state.md)).

`can` is a built-in directive. It uses the `Directive` trait from §9.3 of [05](./05-reactivity-router-state.md):

```text
struct Can;
impl Directive for Can {
    type Value = Resource;                        // the bound resource, e.g. a Post
    fn mounted(&self, el: ElementRef, res: Self::Value, cx: &DirectiveCtx) {
        let action = cx.arg();                    // "delete"
        let decision = cx.acl().check_reactive(action, res);
        cx.apply(el, decision, cx.modifiers());   // remove (default), disable, or hide
    }
    // updated re-checks when the resource or subject signal changes.
}
```

```text
<button can:delete={post}>Delete</button>           // removed when denied
<button can:delete.disable={post}>Delete</button>   // disabled when denied
```

- **Default**: when denied, the element is removed.
- **`.disable`**: sets `disabled` and `aria-disabled="true"`. The element stays in the focus order.
- **`.hide`**: hides the element with the `show` semantics from [05](./05-reactivity-router-state.md) §9.2.
- **Pending**: while an async check runs, the element is disabled with `aria-busy="true"`. It then becomes enabled or is removed. It is never enabled before the decision. Pending behavior is OQ-ACL-01.
- **No rule**: a dev warning names the action. The result is `Deny`.
- **Reactivity**: role or resource changes update the element without a remount.

The directive is a UX control. It does not replace the server check in §6.6.

### 6.4 Sync and async rules

- **Sync rule**: a pure function `Fn(&Subject, &R) -> Decision`. It does no I/O and runs in the render path. Results are cached per (action, resource id, subject version).
- **Async rule**: `async fn(&Subject, &R) -> Decision`. It runs only when no sync rule has decided.

Registration:

```text
acl! {
    "post.edit"   => |s: &Subject, p: &Post| allow_if(s.id == p.owner || s.has_role("editor")),
    "post.delete" => |s: &Subject, p: &Post| if s.has_role("admin") { Allow } else { Undecided },
}

acl_async! {
    "post.delete" => async |s: &Subject, p: &Post|
        membership::is_moderator(s.id, p.team).await.into(),
}
```

Evaluation order for one action:

1. Run every sync rule for the action. Sync rules are cheap, so all of them run, which lets a `Deny` override an `Allow`.
2. Any `Deny` results in `Deny`. Otherwise any `Allow` results in `Allow`.
3. If all sync rules are `Undecided`, run the async rules for the action.
4. If nothing decides, the result is `Deny` (deny by default, OWASP A01).

Async behavior:

- **Cache**: results are cached with a TTL (default 60 seconds), keyed by (action, resource id, subject version).
- **Invalidation**: a subject change bumps the subject version and clears entries for older versions. `invalidate(action, resource)` clears one entry.
- **Races**: each check has a generation number. A result from an older generation or subject version is dropped.
- **Errors and timeouts**: an error or a timeout (default 5 seconds) results in `Deny` and emits an `AclError` event. Read-only checks may retry twice under the fetch retry policy in [04](./04-platform-and-web-apis.md) §3.3.
- **Cancellation**: an in-flight check is tied to its owner scope (05 §1.4) and is cancelled when that scope is disposed.

### 6.5 Feature and route checks

Route and feature checks use the same engine with no resource:

- `meta.access = Access::action("admin.read")` runs in the router guard.
- `Gate(feature = "billing.export")` runs `use_feature` at render time.

Both are reactive, so a subject change updates a mounted `Gate` without a remount.

### 6.6 Server enforcement

- Sync rules are compiled into a shared crate used by both the client and the server build. They have no I/O.
- Async rules call server-side data sources. They run only on the server for server functions (see §5 of [05](./05-reactivity-router-state.md)).
- A server function calls `acl.require("post.delete", &post)` before it mutates data. A denial returns `Forbidden` (HTTP 403).
- The client never sends its decision to the server. The server recomputes it.
- A server function with no rule for its action is refused (deny by default).

Whether the client and server should share the same compiled rules is OQ-ACL-02.

### 6.7 Failure modes

| Situation | Behavior |
|-----------|----------|
| No `AclProvider` installed | `can` denies. Dev logs an error. Production logs one entry. |
| No subject (signed out) | Every action denies unless a rule explicitly allows anonymous access. |
| Role changed while the page is open | The subject version changes. `can` and `Gate` update, and cached results for the old version are dropped. |

### 6.8 Privacy and devtools

- Decision traces (rule id, decision, reason) are shown in the devtools ([08](./08-tooling-cli-devtools.md)) in dev builds only.
- Production does not log subject ids or decisions by default, because subject ids are personal data.

### 6.9 Test plan

Route guard example with `acl_guard` and the `can:` directive: see [05](./05-reactivity-router-state.md) §4.7. Test scenarios for the guards are in [09](./09-extensibility-testing-docs.md) §2.5.

- Rule order: `Deny` overrides `Allow`, no rule results in `Deny`, and an all-`Undecided` sync result falls through to async.
- Async race: a result that arrives after a subject change is dropped.
- Directive: removed, disabled, and pending states. Role change updates without a remount.
- Route guard: a denied route redirects, and in-app navigation keeps state.
- Server parity: a shared fixture set gives the same decision on the client and on the server.
- Server function with no rule is refused.

## 7. Phasing

Phase numbers are proposals and are tracked in [10](./10-roadmap.md).

| Stage | Scope | Roadmap phase |
|-------|-------|---------------|
| A | Provider contract, `LayoutProvider` with shells and route `meta.layout`, sync ACL engine, `can` directive, route and feature checks | 4 |
| B | Async ACL rules with cache and races, server enforcement, `Gate` in the UI kit | 4 |
| C | `LocaleProvider`, typed catalogs, `t!`, direction, `Intl` formatting on web, `ThemeProvider` handle | 5 |
| D | `penoos i18n check` in the CLI | 6 |
| E | ICU4X formatting on native and SSR (opt-in) | 8–9 |

### 7.1 Implementation status (Phase 4)

Stage A is done, and stage B is done apart from timeouts and `Gate`.

- **Contract** (`penoos-ui-providers`): `Provider`, `install`, `nearest`. Nearest provider wins, and a subtree override leaves the parent alone. `ThemeProvider` (light, dark, system, resolved mode, `bind` to `data-theme` and `color-scheme`) and `LayoutProvider` (shell, form factor by width, drawer or persistent sidebar, `follow_router` for `meta.layout`) both have a `fake()`. The `Fake` rule holds for access (`Policy` and `Acl` need no outside input) and stores (`Stores::new`).
- **Engine** (`penoos-ui-acl`): `Policy` is thread-safe and has no I/O. All rules run, `Deny` overrides `Allow`, no rule or all `Undecided` is a denial, and a panicking rule is a denial. `Policy::require` returns `Denied`, which a server function turns into a 403 through `From<Denied> for ServerFnError`. An action with no rule is refused (tested in `penoos-ui-server-fn`).
- **Reactive layer** (`penoos-ui-acl`, feature `ui`): `Acl` holds the subject as a signal and a version. Sync rules decide first. Async rules (typed by resource, or subject only) run when no sync rule decided, with a cache (TTL, default 60 s) keyed by action, resource kind and id. A subject change clears the cache and forgets checks in flight, so a late answer is dropped, and `invalidate` does the same for one entry. A check is `Allow`, `Deny` or `Pending`.
- **`can` directive**: `can:verb={resource}` checks `kind.verb` (for example `delete` on a post checks `post.delete`). `.hide` is the default and `.disable` keeps the element. Denied elements get `hidden` or `disabled` with `aria-disabled`, and pending ones also get `aria-busy`. Nothing is enabled before the decision. Deviation from §6.3: the element is not removed from the tree, because a detached node would lose its listeners and place. Use `<Show>` to remove.
- **Route check**: `access_guard(acl, action, fallback)` redirects when denied and cancels the navigation while pending.
- **Not yet**: async timeouts (they need a timer port; a rule that never ends stays `Pending`), `Gate` (needs the UI kit, Phase 5), decision traces in devtools, and the locale provider (Phase 5).

## 8. Open questions

Each question is tracked in [20](./20-decisions-and-open-questions.md):

- OQ-I18N-01: Which formatter provides numbers, dates, and plural rules on native and SSR, where `Intl` may be missing? Decision: ICU4X behind the opt-in feature `i18n-icu`; `Intl` on the web.
- OQ-I18N-02: Is the Persian (Jalali) calendar part of core or an app-supplied formatter? Decision: a bundled Jalali calendar plug-in in 1.0, with Gregorian built in.
- OQ-LAYOUT-01: Should the sidebar open state persist across sessions? Decision: session-scoped by default, and the app opts into persistence.
- OQ-ACL-01: What is the UI for a pending async check? Decision: disabled with `aria-busy`, and the app can choose to hide it.
- OQ-ACL-02: Do the client and server use the same compiled sync rules, or are server checks generated? Decision: the same code in a shared crate, with async rules on the server only.

## 9. Change log for this document

- 0.2.3 (2026-11-29): implementation status for localization (§4.8) and the theme handle and responsive primitive (§3.1).
- 0.2.2 (2026-11-29): implementation status (§7.1) for stages A and B.
- 0.2.1 (2026-11-29): OQ-I18N-01, OQ-I18N-02, OQ-LAYOUT-01, OQ-ACL-01, and OQ-ACL-02 accepted. Their defaults in §8 are decisions (register 20 v0.10.0).
- 0.2.0 (2026-11-29): OQ-I18N-02 leaning changed to a bundled Jalali calendar plug-in in 1.0. This removes the mismatch with the Persian date picker in [25](./25-ui-components-catalog.md) and the matrix in [16](./16-feature-support-matrix.md). Leaning, not Accepted.
- 0.1.2 (2026-11-28): cross-links to the route guard example (05 §4.7) and the guard E2E scenarios (09 §2.5) in §6.9.
- 0.1.0 (2026-11-28): first draft covering the provider model, theme handle, localization (catalogs, fallback, formatting, direction, SSR, and checks), layout provider, and authorization (route, feature, and action levels, the `can` directive, sync and async rules, server enforcement).
