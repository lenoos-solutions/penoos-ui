//! The TOML subset reader.

use penoos_ui_toml::{Value, parse};

#[test]
fn toml_reads_tables_keys_and_every_scalar() {
    let pairs = parse(
        "# comment\n[a.b]\nname = \"x # not a comment\" # real comment\nsize = 1_000\nratio = 1.5\non = true\n\
         'lit' = 'a\\b'\n\"quoted.key\".sub = 2\n[c]\nd.e = 3\n",
    )
    .unwrap();
    let get = |path: &str| {
        pairs
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, v)| v.clone())
    };
    assert_eq!(
        get("a.b.name"),
        Some(Value::String("x # not a comment".into()))
    );
    assert_eq!(get("a.b.size"), Some(Value::Integer(1000)));
    assert_eq!(get("a.b.ratio"), Some(Value::Float(1.5)));
    assert_eq!(get("a.b.on"), Some(Value::Bool(true)));
    assert_eq!(get("a.b.lit"), Some(Value::String("a\\b".into())));
    assert_eq!(get("a.b.quoted.key.sub"), Some(Value::Integer(2)));
    assert_eq!(get("c.d.e"), Some(Value::Integer(3)));
}

#[test]
fn toml_errors_name_the_line_and_refuse_unsupported_syntax() {
    for (source, line, needle) in [
        ("a = 1\nb\n", 2, "key = value"),
        ("a = 1\na = 2\n", 2, "defined twice"),
        ("[[x]]\n", 1, "arrays of tables"),
        ("a = [[1], [2]]\n", 1, "nested"),
        ("a = [1 2]\n", 1, "not a string"),
        ("a = [1, 2\n", 1, "`]`"),
        ("a = { b = 1 }\n", 1, "inline tables"),
        ("a = \"open\n", 1, "not closed"),
        ("a = \"bad \\q\"\n", 1, "escape"),
        ("[x\n", 1, "`]`"),
        ("a = \n", 1, "missing"),
        ("a = nope\n", 1, "not a string"),
        ("a b = 1\n", 1, "not a valid key"),
        ("= 1\n", 1, "empty"),
        ("a = inf\n", 1, "not a string"),
    ] {
        let error = parse(source).unwrap_err();
        assert_eq!(error.line, line, "{source:?}");
        assert!(
            error.message.contains(needle),
            "{source:?}: {}",
            error.message
        );
    }
}

#[test]
fn toml_limits_line_length_and_nesting() {
    let long = format!("a = \"{}\"\n", "x".repeat(5000));
    assert!(parse(&long).is_err());
    let deep = format!("{} = 1", vec!["k"; 20].join("."));
    assert!(parse(&deep).unwrap_err().message.contains("too deeply"));
}

#[test]
fn toml_never_panics_on_garbage() {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..3000 {
        let mut text = String::new();
        for _ in 0..(seed % 60) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            text.push(b"[]=\"'#.\\ a1\n_-{}"[(seed % 16) as usize] as char);
        }
        let _ = parse(&text);
    }
}

#[test]
fn toml_reads_one_line_arrays_of_scalars() {
    let pairs = parse("files = [\"a.rs\", 'b, c.rs', 3, true]\nempty = []\n").unwrap();
    assert_eq!(
        pairs[0].1,
        Value::Array(vec![
            Value::String("a.rs".into()),
            Value::String("b, c.rs".into()),
            Value::Integer(3),
            Value::Bool(true),
        ])
    );
    assert_eq!(pairs[1].1, Value::Array(vec![]));
}
