//! Messages and plural rules.

use penoos_ui_i18n::plural::{Category, categories, category};
use penoos_ui_i18n::{Args, Chunk, FormatError, Message};

fn fmt(source: &str, lang: &str, args: Args) -> String {
    Message::parse(source).unwrap().format(lang, &args).unwrap()
}

#[test]
fn placeholders_and_text() {
    let args = Args::new().with("name", "Ada").with("n", 3);
    assert_eq!(
        fmt("Hello {name}! You have {n}.", "en", args),
        "Hello Ada! You have 3."
    );
    assert_eq!(fmt("no placeholders", "en", Args::new()), "no placeholders");
    assert_eq!(fmt("{x}", "en", Args::new().with("x", 1.5)), "1.5");
    assert_eq!(fmt("{x}", "en", Args::new().with("x", -2)), "-2");
}

#[test]
fn quoting_follows_icu() {
    assert_eq!(fmt("It''s {n}", "en", Args::new().with("n", 1)), "It's 1");
    assert_eq!(fmt("it's fine", "en", Args::new()), "it's fine");
    assert_eq!(fmt("'{'literal'}'", "en", Args::new()), "{literal}");
    assert_eq!(fmt("a '<b>' c", "en", Args::new()), "a <b> c");
    assert_eq!(fmt("'#' stays", "en", Args::new()), "# stays");
}

#[test]
fn plural_picks_by_category_and_exact_cases_win() {
    let source = "{count, plural, =0 {No posts} one {# post} other {# posts}}";
    let n = |v: i32| fmt(source, "en", Args::new().with("count", v));
    assert_eq!(n(0), "No posts");
    assert_eq!(n(1), "1 post");
    assert_eq!(n(2), "2 posts");
    assert_eq!(n(1000), "1000 posts");
}

#[test]
fn plural_offset_and_pound_use_the_adjusted_count() {
    let source = "{n, plural, offset:1 =0 {Nobody} =1 {Just you} one {You and # other} other {You and # others}}";
    let n = |v: i32| fmt(source, "en", Args::new().with("n", v));
    assert_eq!(n(0), "Nobody");
    assert_eq!(n(1), "Just you");
    assert_eq!(n(2), "You and 1 other");
    assert_eq!(n(5), "You and 4 others");
}

#[test]
fn select_picks_by_value_with_other_as_the_fallback() {
    let source = "{g, select, female {She} male {He} other {They}} replied.";
    let g = |v: &str| fmt(source, "en", Args::new().with("g", v));
    assert_eq!(g("female"), "She replied.");
    assert_eq!(g("male"), "He replied.");
    assert_eq!(g("nonbinary"), "They replied.");
}

#[test]
fn nesting_works_within_the_limit() {
    let source = "{a, select, x {{n, plural, one {# apple} other {# apples}}} other {none}}";
    assert_eq!(
        fmt(source, "en", Args::new().with("a", "x").with("n", 2)),
        "2 apples"
    );
    assert_eq!(
        fmt(source, "en", Args::new().with("a", "y").with("n", 2)),
        "none"
    );
}

#[test]
fn tags_are_structure_and_text_is_never_markup() {
    let message = Message::parse("Read the <b>terms</b> and <i>conditions</i>.<br/>").unwrap();
    assert_eq!(
        message.format_rich("en", &Args::new()).unwrap(),
        vec![
            Chunk::Text("Read the ".into()),
            Chunk::Tag {
                name: "b".into(),
                children: vec![Chunk::Text("terms".into())]
            },
            Chunk::Text(" and ".into()),
            Chunk::Tag {
                name: "i".into(),
                children: vec![Chunk::Text("conditions".into())]
            },
            Chunk::Text(".".into()),
            Chunk::Tag {
                name: "br".into(),
                children: vec![]
            },
        ]
    );
    assert_eq!(
        message.format("en", &Args::new()).unwrap(),
        "Read the terms and conditions."
    );

    // A hostile argument stays a text chunk: nothing in it is parsed as a tag.
    let hostile = Message::parse("Hi {name}").unwrap();
    let chunks = hostile
        .format_rich("en", &Args::new().with("name", "<script>alert(1)</script>"))
        .unwrap();
    assert_eq!(
        chunks,
        vec![Chunk::Text("Hi <script>alert(1)</script>".into())]
    );
}

#[test]
fn tags_inside_plural_cases_keep_the_count() {
    let message =
        Message::parse("{n, plural, one {<b>#</b> item} other {<b>#</b> items}}").unwrap();
    let chunks = message
        .format_rich("en", &Args::new().with("n", 4))
        .unwrap();
    assert_eq!(
        chunks[0],
        Chunk::Tag {
            name: "b".into(),
            children: vec![Chunk::Text("4".into())]
        }
    );
}

#[test]
fn bad_messages_are_refused_with_a_position() {
    for (source, needle) in [
        ("Hello {name", "expected"),
        ("Hello {", "name is expected"),
        ("{n, plural, one {x}}", "`other` case is required"),
        ("{g, select, a {x}}", "`other` case is required"),
        ("{n, plural, few2 {x} other {y}}", "not a plural category"),
        ("{n, plural, one {x} one {y} other {z}}", "repeated"),
        ("{n, ordinal, other {x}}", "unknown argument type"),
        ("<b>unclosed", "is not closed"),
        ("</b>", "unexpected"),
        ("a } b", "unexpected"),
        ("<b class=\"x\">y</b>", "no attributes"),
        ("<B>x</B>", "lower-case"),
        ("'{ never closed", "not closed"),
        ("{n, plural, =x {a} other {b}}", "needs a number"),
    ] {
        let error = Message::parse(source).unwrap_err();
        assert!(
            error.message.contains(needle),
            "{source:?}: {}",
            error.message
        );
    }
}

#[test]
fn limits_stop_hostile_messages() {
    let deep = "{a, select, x {".repeat(20) + "z" + &"} other {}}".repeat(20);
    assert!(
        Message::parse(&deep)
            .unwrap_err()
            .message
            .contains("too deeply")
    );
    assert!(
        Message::parse(&"x".repeat(5000))
            .unwrap_err()
            .message
            .contains("too long")
    );
}

#[test]
fn the_parser_never_panics_on_garbage() {
    let mut seed = 0x1234_5678_9abc_def0u64;
    let alphabet: Vec<char> = "{}<>'#,= abnplural:/é\u{3000}".chars().collect();
    for _ in 0..5000 {
        let mut text = String::new();
        for _ in 0..(seed % 40) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            text.push(alphabet[(seed % alphabet.len() as u64) as usize]);
        }
        if let Ok(message) = Message::parse(&text) {
            let _ = message.format("en", &Args::new());
        }
    }
}

#[test]
fn argument_errors_are_precise() {
    let m = Message::parse("Hi {name}").unwrap();
    assert_eq!(
        m.format("en", &Args::new()).unwrap_err(),
        FormatError::MissingArg("name".into())
    );
    let p = Message::parse("{n, plural, one {a} other {b}}").unwrap();
    assert_eq!(
        p.format("en", &Args::new().with("n", "many")).unwrap_err(),
        FormatError::NotANumber("n".into())
    );
    assert_eq!(
        p.format("en", &Args::new()).unwrap_err(),
        FormatError::MissingArg("n".into())
    );
}

#[test]
fn argument_names_and_selectors_are_listed_for_checks() {
    let m = Message::parse(
        "{a} {n, plural, one {{b} #} other {<b>{c}</b>}} {g, select, x {{d}} other {}}",
    )
    .unwrap();
    assert_eq!(
        m.arg_names().into_iter().collect::<Vec<_>>(),
        ["a", "b", "c", "d", "g", "n"]
    );
    assert_eq!(m.plural_selectors(), ["one", "other"]);
}

// ---- CLDR plural categories ----

#[test]
fn english_and_friends_have_one_and_other() {
    for lang in ["en", "de", "it", "nl", "sv", "xx"] {
        assert_eq!(category(lang, 1.0), Category::One, "{lang}");
        assert_eq!(category(lang, 0.0), Category::Other);
        assert_eq!(category(lang, 2.0), Category::Other);
        assert_eq!(
            category(lang, 1.5),
            Category::Other,
            "fractions are `other`"
        );
        assert_eq!(categories(lang), &[Category::One, Category::Other]);
    }
}

#[test]
fn french_portuguese_and_persian_treat_zero_as_one() {
    for lang in ["fr", "pt", "fa", "fa-IR"] {
        assert_eq!(category(lang, 0.0), Category::One, "{lang}");
        assert_eq!(category(lang, 1.0), Category::One);
        assert_eq!(category(lang, 2.0), Category::Other);
    }
}

#[test]
fn arabic_has_all_six_categories() {
    let expect = [
        (0.0, Category::Zero),
        (1.0, Category::One),
        (2.0, Category::Two),
        (3.0, Category::Few),
        (10.0, Category::Few),
        (11.0, Category::Many),
        (99.0, Category::Many),
        (100.0, Category::Other),
        (102.0, Category::Other),
        (103.0, Category::Few),
        (111.0, Category::Many),
    ];
    for (n, want) in expect {
        assert_eq!(category("ar", n), want, "ar {n}");
    }
    assert_eq!(categories("ar").len(), 6);
    let seen: std::collections::BTreeSet<_> =
        (0..=200).map(|n| category("ar", f64::from(n))).collect();
    assert_eq!(seen.len(), 6, "every category occurs");
}

#[test]
fn russian_polish_and_hebrew_follow_cldr() {
    let ru = |n: u32| category("ru", f64::from(n));
    assert_eq!(
        (ru(1), ru(21), ru(101)),
        (Category::One, Category::One, Category::One)
    );
    assert_eq!(
        (ru(2), ru(23), ru(104)),
        (Category::Few, Category::Few, Category::Few)
    );
    assert_eq!(
        (ru(5), ru(11), ru(12), ru(14), ru(20), ru(0)),
        (
            Category::Many,
            Category::Many,
            Category::Many,
            Category::Many,
            Category::Many,
            Category::Many
        )
    );
    let pl = |n: u32| category("pl", f64::from(n));
    assert_eq!(
        (pl(1), pl(2), pl(5), pl(22), pl(12)),
        (
            Category::One,
            Category::Few,
            Category::Many,
            Category::Few,
            Category::Many
        )
    );
    assert_eq!(
        (
            category("he", 1.0),
            category("he", 2.0),
            category("he", 3.0)
        ),
        (Category::One, Category::Two, Category::Other)
    );
    assert_eq!(category("ja", 1.0), Category::Other);
    assert_eq!(categories("ja"), &[Category::Other]);
}

#[test]
fn an_arabic_message_uses_the_right_case() {
    let source = "{n, plural, zero {لا شيء} one {واحد} two {اثنان} few {# قليلة} many {# كثيرة} other {# عادية}}";
    let m = Message::parse(source).unwrap();
    let at = |n: i32| m.format("ar", &Args::new().with("n", n)).unwrap();
    assert_eq!(at(0), "لا شيء");
    assert_eq!(at(2), "اثنان");
    assert_eq!(at(5), "5 قليلة");
    assert_eq!(at(50), "50 كثيرة");
    assert_eq!(at(100), "100 عادية");
}

#[test]
fn bad_counts_fall_back_to_other() {
    for n in [f64::NAN, f64::INFINITY, -1.0, 0.5] {
        assert_eq!(category("en", n), Category::Other);
        assert_eq!(category("ar", n), Category::Other);
    }
    assert_eq!(Category::parse("few"), Some(Category::Few));
    assert_eq!(Category::parse("some"), None);
}
