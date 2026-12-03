# penoos-ui-validate

Schema-based validation for Penoos UI. Rules collect every problem instead of stopping at the first one. Results are addressed by path and rendered as a tree that mirrors the input data, so the same code can drive client forms and server checks.

- Architecture: [docs/architecture/drafts/04-platform-and-web-apis.md](../../../docs/architecture/drafts/04-platform-and-web-apis.md) §3.8 and §7, [07-ui-components-and-styling.md](../../../docs/architecture/drafts/07-ui-components-and-styling.md) §9.2 (error shape), and [10-roadmap.md](../../../docs/architecture/drafts/10-roadmap.md) Phase 2.
- Dependencies: `penoos-ui-json` only (ADR-003).

## Quick example

```rust
use penoos_ui_json::{parse, Segment};
use penoos_ui_validate::{integer, string, Schema};

let schema = Schema::new()
    .required("username", string().min_len(3).max_len(12))
    .required("email", string().email())
    .optional("age", integer().range(18..=120));

let input = parse(r#"{"username":"ada","email":"nope","age":5}"#)?;
let errors = schema.validate(&input).unwrap_err();
assert_eq!(errors.len(), 2);
assert_eq!(errors.at(&[Segment::Field("age".into())])[0].code, "VAL-RANGE");
```

## Behaviour

| Item | Semantics |
|------|-----------|
| `Schema::required` | Member must be present and not `null`. Missing or `null` yields `VAL-REQUIRED`. |
| `Schema::optional` | Member may be absent or `null`. When it has a value, the rule applies. |
| `string()`, `integer()`, `boolean()`, `array()` | Built-in rules. Length is counted in characters, not bytes. `email()` checks shape only. |
| `custom(...)` | Wraps a closure as a rule, so application rules plug into schemas. |
| `Rule` | Trait for custom or nested rules. A `Schema` is itself a `Rule`. |
| `ValidationErrors` | Tree of field errors. `at(&[Segment])` looks up one path. `to_value` renders the nested `errors` shape from doc 07 §9.2. |
| Messages | Are i18n keys such as `validation.required`, not English text. |
