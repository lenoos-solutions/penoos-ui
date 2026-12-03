# penoos-ui-json

Strict JSON for Penoos UI: a value model, a bounded parser, a writer, and path-aware `Encode` and `Decode` traits. It has no dependencies and no `unsafe` code.

- Architecture: [docs/architecture/drafts/04-platform-and-web-apis.md](../../../docs/architecture/drafts/04-platform-and-web-apis.md) §3.7 and §7, and [10-roadmap.md](../../../docs/architecture/drafts/10-roadmap.md) Phase 2.
- Dependencies: none (ADR-003). Serde support is a D3 decision and stays behind a future feature flag.

Open limits, with priorities and next steps, are in [docs/known-limits.md](./docs/known-limits.md).

## Quick example

```rust
use penoos_ui_json::{parse, Decode, DecodeError, Value};

struct Item {
    name: String,
    price: f64,
}

impl Decode for Item {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        Ok(Item {
            name: value.decode_field("name")?,
            price: value.decode_field("price")?,
        })
    }
}

let root = parse(r#"{"items":[{"name":"a","price":1},{"name":"b","price":"oops"}]}"#)?;
let err = root.decode_field::<Vec<Item>>("items").unwrap_err();
assert_eq!(err.to_string(), "$.items[1].price: expected number, found string");
```

## Behaviour

| Item | Semantics |
|------|-----------|
| `parse` / `parse_with` | Strict RFC 8259 input. Defaults: depth 64, 16 MiB. Rejects duplicate keys, unpaired surrogates, raw control characters, and numbers that overflow `f64`. Error offsets are byte positions. |
| `to_json_string` | Compact output. Rejects `NaN` and infinity, and nesting deeper than 512. |
| `Encode` / `encode_json` | Converts Rust values to `Value`. Covers `bool`, `f64`, `i64` (precision is lost above 2^53), strings, `Option`, `Vec`, and `Value`. |
| `Decode` | Converts `Value` to Rust values. Covers the same types, with `i64` limited to safe integers. |
| `Value::decode_field` | Required member. Errors name the member, for example `$.name: expected a value, found missing`. |
| `Value::decode_optional_field` | Member that may be absent or `null`, which yields `None`. |
| `DecodeError` | Carries the path (`Segment::Field` / `Segment::Index`), the expected type, and the found type. |

Objects keep input order. `Value::object` does not check for duplicate keys. Parsing does.
