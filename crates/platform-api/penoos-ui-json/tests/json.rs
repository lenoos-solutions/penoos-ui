//! Parser limits, writer output, and path-aware decoding for penoos-ui-json.

use penoos_ui_json::{
    Decode, DecodeError, EncodeError, ParseErrorKind, ParseOptions, Value, encode_json, parse,
    parse_with, to_json_string,
};

#[derive(Debug, PartialEq)]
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

fn kind_of(src: &str) -> ParseErrorKind {
    parse(src).expect_err("input should be rejected").kind
}

#[test]
fn parses_every_value_kind_in_order() {
    let value = parse(r#"{"a":[1,-2.5e2,true,false,null],"b":"x\u00e9"}"#).unwrap();
    let items = value.get("a").and_then(Value::as_array).unwrap();
    assert_eq!(items[0], Value::Number(1.0));
    assert_eq!(items[1], Value::Number(-250.0));
    assert_eq!(items[4], Value::Null);
    assert_eq!(value.get("b").and_then(Value::as_str), Some("xé"));
    let keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(keys, ["a", "b"]);
}

#[test]
fn decodes_surrogate_pairs() {
    assert_eq!(
        parse(r#""\ud83d\ude00""#).unwrap(),
        Value::String("😀".to_owned())
    );
}

#[test]
fn rejects_malformed_input_with_specific_kinds() {
    assert_eq!(kind_of("[1,]"), ParseErrorKind::UnexpectedChar(']'));
    assert_eq!(kind_of("01"), ParseErrorKind::TrailingCharacters);
    assert_eq!(kind_of(r#""\ud800""#), ParseErrorKind::LoneSurrogate);
    assert_eq!(kind_of(r#""\udc00""#), ParseErrorKind::LoneSurrogate);
    assert_eq!(kind_of("\"a\u{1}\""), ParseErrorKind::ControlCharacter);
    assert_eq!(
        kind_of(r#"{"a":1,"a":2}"#),
        ParseErrorKind::DuplicateKey("a".to_owned())
    );
    assert_eq!(kind_of("1e999"), ParseErrorKind::NumberOutOfRange);
    assert_eq!(kind_of("[1] x"), ParseErrorKind::TrailingCharacters);
    assert_eq!(kind_of(r#""abc"#), ParseErrorKind::UnexpectedEnd);
    assert_eq!(kind_of(r#""\x""#), ParseErrorKind::InvalidEscape);
    assert_eq!(kind_of("-"), ParseErrorKind::InvalidNumber);
}

#[test]
fn enforces_depth_and_size_limits() {
    let shallow = ParseOptions {
        max_depth: 2,
        max_bytes: 100,
    };
    assert_eq!(
        parse_with("[[[1]]]", &shallow).unwrap_err().kind,
        ParseErrorKind::DepthExceeded
    );
    let tiny = ParseOptions {
        max_depth: 8,
        max_bytes: 2,
    };
    assert_eq!(
        parse_with("[1]", &tiny).unwrap_err().kind,
        ParseErrorKind::TooLarge
    );
}

#[test]
fn round_trips_escapes_and_unicode() {
    let original = Value::String("line\n\"quote\"\u{1}😀\\".to_owned());
    let text = to_json_string(&original).unwrap();
    assert_eq!(parse(&text).unwrap(), original);
}

#[test]
fn refuses_to_write_non_finite_numbers_and_deep_nesting() {
    assert_eq!(
        to_json_string(&Value::Number(f64::NAN)),
        Err(EncodeError::NonFiniteNumber)
    );
    assert_eq!(
        to_json_string(&Value::Number(f64::INFINITY)),
        Err(EncodeError::NonFiniteNumber)
    );
    let mut deep = Value::Null;
    for _ in 0..600 {
        deep = Value::Array(vec![deep]);
    }
    assert_eq!(to_json_string(&deep), Err(EncodeError::DepthExceeded));
}

#[test]
fn decode_errors_report_the_failing_path() {
    let root = parse(r#"{"items":[{"name":"a","price":1},{"name":"b","price":"oops"}]}"#).unwrap();
    let err = root.decode_field::<Vec<Item>>("items").unwrap_err();
    assert_eq!(
        err.to_string(),
        "$.items[1].price: expected number, found string"
    );
}

#[test]
fn missing_required_field_is_reported_and_optional_fields_default_to_none() {
    let empty = parse("{}").unwrap();
    assert_eq!(
        empty
            .decode_field::<String>("name")
            .unwrap_err()
            .to_string(),
        "$.name: expected a value, found missing"
    );
    assert_eq!(empty.decode_optional_field::<f64>("x").unwrap(), None);
    let explicit_null = parse(r#"{"x":null}"#).unwrap();
    assert_eq!(
        explicit_null.decode_optional_field::<f64>("x").unwrap(),
        None
    );
}

#[test]
fn integers_must_be_safe_and_integral() {
    assert_eq!(i64::decode(&Value::Number(3.0)), Ok(3));
    assert!(i64::decode(&Value::Number(1.5)).is_err());
    assert!(i64::decode(&Value::Number(9_007_199_254_740_992.0)).is_err());
}

#[test]
fn encodes_options_and_vectors() {
    let values: Vec<Option<String>> = vec![Some("a".to_owned()), None];
    assert_eq!(encode_json(&values).unwrap(), r#"["a",null]"#);
}

#[test]
fn every_proper_prefix_of_a_document_is_rejected() {
    let doc = r#"{"a":[1,true,"x\u0041"]}"#;
    assert!(parse(doc).is_ok());
    for end in 0..doc.len() {
        assert!(parse(&doc[..end]).is_err(), "prefix {end} was accepted");
    }
}

#[test]
fn junk_input_never_panics() {
    const ALPHABET: &[u8] = b"{}[]\":,-+.eE0123456789tfnu \\\x01";
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..5_000 {
        let len = {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) as usize % 40
        };
        let input: String = (0..len)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                ALPHABET[(state >> 33) as usize % ALPHABET.len()] as char
            })
            .collect();
        let _ = parse(&input);
    }
}
