//! The TOML reader, themes, contrast, and the three outputs.

use penoos_ui_tokens::contrast::{contrast_ratio, parse_hex};
use penoos_ui_tokens::toml::{parse, Value};
use penoos_ui_tokens::{
    const_name, css_var, is_safe_css_value, to_css, to_rust_constants, to_tailwind_preset, Mode,
    Theme, ThemeError,
};

// ---- TOML ----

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

// ---- themes ----

#[test]
fn the_builtin_theme_passes_every_contrast_check() {
    Theme::builtin().check_contrast().unwrap();
}

#[test]
fn a_theme_file_changes_only_what_it_lists() {
    let theme = Theme::from_toml(
        "[theme]\nname = \"brand\"\nextends = \"penoos-default\"\n\
         [theme.light.color]\naccent = \"#0b6e4f\"\n\
         [theme.dark.color]\naccent = \"#5ed3a8\"\n\
         [theme.base.radius]\ncontrol = \"0.25rem\"\n",
    )
    .unwrap();
    assert_eq!(theme.name, "brand");
    let builtin = Theme::builtin();
    assert_eq!(theme.resolve(Mode::Light)["color.accent"], "#0b6e4f");
    assert_eq!(theme.resolve(Mode::Dark)["color.accent"], "#5ed3a8");
    assert_eq!(theme.resolve(Mode::Light)["radius.control"], "0.25rem");
    assert_eq!(
        theme.resolve(Mode::Light)["color.surface"],
        builtin.resolve(Mode::Light)["color.surface"]
    );
    theme.check_contrast().unwrap();
}

#[test]
fn high_contrast_overlays_apply_over_the_right_base() {
    let theme =
        Theme::from_toml("[theme.high-contrast.dark.color]\nfocus-ring = \"#ffee00\"\n").unwrap();
    assert_eq!(
        theme.resolve_high_contrast(Mode::Dark)["color.focus-ring"],
        "#ffee00"
    );
    assert_ne!(
        theme.resolve_high_contrast(Mode::Light)["color.focus-ring"],
        "#ffee00"
    );
    let both = Theme::from_toml("[theme.high-contrast.color]\nborder = \"#123456\"\n").unwrap();
    assert_eq!(
        both.resolve_high_contrast(Mode::Light)["color.border"],
        "#123456"
    );
    assert_eq!(
        both.resolve_high_contrast(Mode::Dark)["color.border"],
        "#123456"
    );
}

#[test]
fn unknown_bases_tables_and_tokens_are_errors() {
    assert_eq!(
        Theme::from_toml("[theme]\nextends = \"material\"\n").unwrap_err(),
        ThemeError::UnknownBase("material".into())
    );
    assert!(matches!(
        Theme::from_toml("[theme.sepia.color]\nsurface = \"#fff\"\n").unwrap_err(),
        ThemeError::UnknownTable(_)
    ));
    assert!(matches!(
        Theme::from_toml("[other]\nx = 1\n").unwrap_err(),
        ThemeError::UnknownTable(_)
    ));
    assert_eq!(
        Theme::from_toml("[theme.light.color]\naccnt = \"#fff\"\n").unwrap_err(),
        ThemeError::UnknownToken("color.accnt".into())
    );
    assert!(matches!(
        Theme::from_toml("[theme.light.color\n").unwrap_err(),
        ThemeError::Syntax(_)
    ));
}

#[test]
fn colors_must_be_opaque_hex_and_values_must_be_safe() {
    for bad in ["red", "rgb(0,0,0)", "#12", "#ggg", "#11223344"] {
        let source = format!("[theme.light.color]\naccent = \"{bad}\"\n");
        assert!(
            matches!(
                Theme::from_toml(&source),
                Err(ThemeError::BadColor { .. } | ThemeError::UnsafeValue { .. })
            ),
            "{bad}"
        );
    }
    for hostile in [
        "1rem; } body { display: none",
        "red} @import 'x'",
        "url(javascript:alert(1))",
        "1rem /* x */",
        "expression(alert(1))",
        "1rem !important",
        "</style><script>",
    ] {
        let source = format!("[theme.base.radius]\ncontrol = \"{hostile}\"\n");
        assert!(
            matches!(
                Theme::from_toml(&source),
                Err(ThemeError::UnsafeValue { .. })
            ),
            "{hostile}"
        );
    }
    assert!(is_safe_css_value("cubic-bezier(0.2, 0, 0, 1)"));
    assert!(!is_safe_css_value(""));
    assert!(!is_safe_css_value(&"x".repeat(201)));
}

#[test]
fn contrast_failures_list_every_pair_and_context() {
    let theme = Theme::from_toml(
        "[theme.light.color]\ntext.primary = \"#cccccc\"\nfocus-ring = \"#eeeeee\"\n",
    )
    .unwrap();
    let ThemeError::Contrast(issues) = theme.check_contrast().unwrap_err() else {
        panic!("expected contrast failures");
    };
    assert!(issues
        .iter()
        .any(|i| i.foreground == "color.text.primary" && i.context == "light"));
    assert!(issues
        .iter()
        .any(|i| i.foreground == "color.focus-ring" && i.required == 3.0));
    assert!(issues.iter().all(|i| i.ratio < i.required));
    let text = ThemeError::Contrast(issues).to_string();
    assert!(text.contains("color.text.primary on color.surface"));
}

#[test]
fn contrast_math_matches_the_wcag_reference_values() {
    let white = parse_hex("#fff").unwrap();
    let black = parse_hex("#000000").unwrap();
    assert!((contrast_ratio(white, black) - 21.0).abs() < 1e-9);
    assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-9);
    assert!((contrast_ratio(white, white) - 1.0).abs() < 1e-9);
    // #767676 on white is the well-known 4.54:1 boundary for AA text.
    let grey = parse_hex("#767676").unwrap();
    let ratio = contrast_ratio(grey, white);
    assert!((4.5..4.6).contains(&ratio), "{ratio}");
    assert_eq!(parse_hex("#abcd").unwrap().a, 0xdd);
    assert!(parse_hex("abc").is_none() && parse_hex("#abcde").is_none());
}

// ---- outputs ----

#[test]
fn css_has_every_mode_and_preference() {
    let css = to_css(&Theme::builtin());
    for needle in [
        ":root {",
        "color-scheme: light dark;",
        "[data-theme=\"dark\"] {",
        "@media (prefers-color-scheme: dark) {\n  :root:not([data-theme]) {",
        "@media (prefers-contrast: more)",
        "[data-theme=\"dark\"][data-contrast=\"more\"]",
        "@media (prefers-reduced-motion: reduce)",
        "--penoos-motion-duration-fast: 0ms;",
        "@media (forced-colors: active)",
        "--penoos-color-focus-ring: Highlight;",
        "--penoos-color-surface: #ffffff;",
        "--penoos-color-surface: #0f1412;",
    ] {
        assert!(css.contains(needle), "missing `{needle}` in\n{css}");
    }
}

#[test]
fn css_only_repeats_what_changes_between_modes() {
    let css = to_css(&Theme::builtin());
    let dark_block = css
        .split("[data-theme=\"dark\"] {")
        .nth(1)
        .unwrap()
        .split('}')
        .next()
        .unwrap();
    assert!(dark_block.contains("--penoos-color-surface"));
    assert!(
        !dark_block.contains("--penoos-space-4"),
        "mode-independent tokens stay in :root"
    );
}

#[test]
fn css_braces_balance_and_no_value_can_break_out() {
    let css = to_css(&Theme::builtin());
    assert_eq!(css.matches('{').count(), css.matches('}').count());
    for line in css.lines().filter(|l| l.contains("--penoos-")) {
        assert!(
            line.trim_end().ends_with(';') || line.ends_with('{'),
            "{line}"
        );
    }
}

#[test]
fn names_follow_the_token_path() {
    assert_eq!(css_var("color.text.primary"), "--penoos-color-text-primary");
    assert_eq!(const_name("color.text.on-accent"), "COLOR_TEXT_ON_ACCENT");
}

#[test]
fn rust_constants_cover_every_token_and_compile_as_valid_names() {
    let source = to_rust_constants(&Theme::builtin());
    assert!(source.contains("pub const COLOR_SURFACE: &str = \"--penoos-color-surface\";"));
    assert!(source.contains("pub const SPACE_4: &str = \"--penoos-space-4\";"));
    assert!(source.contains("pub const ALL: &[&str]"));
    let count = Theme::builtin().resolve(Mode::Light).len();
    assert_eq!(source.matches("pub const ").count(), count + 1);
    let mut names: Vec<_> = source
        .lines()
        .filter_map(|l| l.strip_prefix("pub const "))
        .filter_map(|l| l.split(':').next())
        .collect();
    let total = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), total, "no two tokens share a constant name");
}

#[test]
fn the_tailwind_preset_maps_utilities_to_the_same_variables() {
    let js = to_tailwind_preset(&Theme::builtin());
    for needle in [
        "module.exports = {",
        "colors: {",
        "'surface': 'var(--penoos-color-surface)'",
        "'text-primary': 'var(--penoos-color-text-primary)'",
        "spacing: {",
        "'4': 'var(--penoos-space-4)'",
        "borderRadius: {",
        "'control': 'var(--penoos-radius-control)'",
        "transitionDuration: {",
    ] {
        assert!(js.contains(needle), "missing `{needle}`");
    }
    // Every custom property in the preset is defined by the stylesheet, so utilities cannot
    // point at a variable that does not exist.
    let css = to_css(&Theme::builtin());
    for var in js
        .split("var(")
        .skip(1)
        .map(|r| r.split(')').next().unwrap())
    {
        assert!(
            css.contains(&format!("{var}:")),
            "{var} is not defined in the CSS"
        );
    }
}

#[test]
fn a_custom_theme_flows_into_all_three_outputs() {
    let theme =
        Theme::from_toml("[theme]\nname = \"brand\"\n[theme.light.color]\naccent = \"#0b6e4f\"\n")
            .unwrap();
    assert!(to_css(&theme).contains("/* Generated from theme `brand`."));
    assert!(to_css(&theme).contains("--penoos-color-accent: #0b6e4f;"));
    assert!(to_rust_constants(&theme).contains("theme `brand`"));
    assert!(to_tailwind_preset(&theme).contains("theme `brand`"));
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

#[test]
fn a_theme_token_cannot_be_an_array() {
    assert!(matches!(
        Theme::from_toml("[theme.base.radius]\ncontrol = [\"1rem\"]\n"),
        Err(ThemeError::UnsafeValue { .. })
    ));
}
