//! Locale resolution, the provider, the `t!` macro, and the catalog checks.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use penoos_ui_i18n::check::{Issue, check};
use penoos_ui_i18n::locale::{
    Direction, Sources, direction, fallback_chain, normalize, parse_accept_language, resolve,
};
use penoos_ui_i18n::{
    Catalog, CatalogError, LocaleError, LocaleProvider, Report, t, typed_keys, use_i18n,
};
use penoos_ui_reactive::{Scope, effect};

fn catalog(toml: &str) -> Catalog {
    Catalog::from_toml(toml).unwrap()
}

// ---- Tags and resolution ----

#[test]
fn tags_are_normalized_and_bad_ones_refused() {
    assert_eq!(normalize("fa_ir").as_deref(), Some("fa-IR"));
    assert_eq!(normalize("EN-us").as_deref(), Some("en-US"));
    assert_eq!(normalize("zh-hant-tw").as_deref(), Some("zh-Hant-TW"));
    for bad in [
        "",
        "e",
        "english",
        "en-",
        "-en",
        "en--US",
        "en US",
        "en;q=1",
        "<script>",
        &"a".repeat(40),
        "12",
    ] {
        assert_eq!(normalize(bad), None, "{bad:?}");
    }
}

#[test]
fn fallback_chains_go_from_specific_to_the_default() {
    assert_eq!(fallback_chain("fa-IR", "en"), ["fa-IR", "fa", "en"]);
    assert_eq!(
        fallback_chain("zh-Hant-TW", "en"),
        ["zh-Hant-TW", "zh-Hant", "zh", "en"]
    );
    assert_eq!(fallback_chain("en", "en"), ["en"]);
    assert_eq!(fallback_chain("en-GB", "en"), ["en-GB", "en"]);
}

#[test]
fn right_to_left_languages_are_marked() {
    for tag in ["ar", "fa", "fa-IR", "he", "ur", "ar-EG"] {
        assert_eq!(direction(tag), Direction::Rtl, "{tag}");
    }
    for tag in ["en", "de", "ja", "tr"] {
        assert_eq!(direction(tag), Direction::Ltr, "{tag}");
    }
    assert_eq!(Direction::Rtl.as_str(), "rtl");
}

#[test]
fn accept_language_is_ordered_by_quality_and_bounded() {
    assert_eq!(
        parse_accept_language("fa-IR, en;q=0.8, de;q=0.9, *;q=0.1, fr;q=0"),
        ["fa-IR", "de", "en"]
    );
    assert_eq!(
        parse_accept_language("en;q=abc, de;q=2, fr"),
        ["fr"],
        "bad q values are dropped"
    );
    assert_eq!(parse_accept_language("en, <script>, de"), ["en", "de"]);
    let many = (0..100)
        .map(|i| format!("a{}", i % 10))
        .collect::<Vec<_>>()
        .join(",");
    assert!(parse_accept_language(&many).len() <= 20);
    assert!(
        parse_accept_language(&"x,".repeat(2000)).is_empty(),
        "a huge header is ignored"
    );
}

#[test]
fn the_first_source_with_a_supported_locale_wins() {
    let supported = ["en", "fa", "de"];
    let pick = |s: Sources<'_>| resolve(&s, &supported, "en");
    assert_eq!(
        pick(Sources {
            user: Some("de"),
            url: Some("fa"),
            ..Sources::default()
        }),
        "de"
    );
    assert_eq!(
        pick(Sources {
            user: Some("xx"),
            url: Some("fa"),
            ..Sources::default()
        }),
        "fa"
    );
    assert_eq!(
        pick(Sources {
            cookie: Some("fa-IR"),
            ..Sources::default()
        }),
        "fa",
        "a region matches its language"
    );
    assert_eq!(
        pick(Sources {
            accept_language: Some("ja, de;q=0.8"),
            ..Sources::default()
        }),
        "de"
    );
    assert_eq!(
        pick(Sources {
            navigator: &["ja", "fa-IR"],
            ..Sources::default()
        }),
        "fa"
    );
    assert_eq!(
        pick(Sources::default()),
        "en",
        "the default is the last resort"
    );
    assert_eq!(
        pick(Sources {
            user: Some("<script>"),
            url: Some("../../etc"),
            ..Sources::default()
        }),
        "en",
        "untrusted text never becomes the locale"
    );
}

// ---- Catalogs ----

#[test]
fn catalogs_read_flat_and_table_keys() {
    let c = catalog(
        "\"posts.count\" = \"{n, plural, one {# post} other {# posts}}\"\n[account]\nwelcome = \"Hi {name}\"\n",
    );
    assert_eq!(c.len(), 2);
    assert!(c.get("posts.count").is_some() && c.get("account.welcome").is_some());
    assert_eq!(
        c.keys().collect::<Vec<_>>(),
        ["account.welcome", "posts.count"]
    );
}

#[test]
fn bad_catalogs_name_the_key() {
    assert!(matches!(Catalog::from_toml("a = 1\n"), Err(CatalogError::NotAString(k)) if k == "a"));
    let error = Catalog::from_toml("greeting = \"Hi {name\"\n").unwrap_err();
    assert!(matches!(&error, CatalogError::Message { key, .. } if key == "greeting"));
    assert!(error.to_string().contains("greeting"));
    assert!(matches!(
        Catalog::from_toml("\"a b\" = \"x\"\n"),
        Err(CatalogError::BadKey(_))
    ));
    assert!(matches!(
        Catalog::from_toml("a = \n"),
        Err(CatalogError::Syntax(_))
    ));
}

#[test]
fn typed_keys_become_constants() {
    let source = typed_keys(&catalog(
        "\"posts.delete.confirm\" = \"x\"\n\"a-b_c\" = \"y\"\n",
    ));
    assert!(source.contains("pub const POSTS_DELETE_CONFIRM: &str = \"posts.delete.confirm\";"));
    assert!(source.contains("pub const A_B_C: &str = \"a-b_c\";"));
}

// ---- Provider ----

fn app() -> LocaleProvider {
    let i18n = LocaleProvider::new(&["en", "fa", "fa-IR", "de"], "en").unwrap();
    i18n.add_catalog("en", catalog("\"hello\" = \"Hello {name}\"\n\"only.en\" = \"English only\"\n\"posts\" = \"{n, plural, one {# post} other {# posts}}\"\n")).unwrap();
    i18n.add_catalog("fa", catalog("\"hello\" = \"سلام {name}\"\n\"posts\" = \"{n, plural, one {# نوشته} other {# نوشته‌ها}}\"\n")).unwrap();
    i18n.add_catalog("fa-IR", catalog("\"hello\" = \"درود {name}\"\n"))
        .unwrap();
    i18n
}

#[test]
fn t_follows_the_locale_and_the_fallback_chain() {
    let i18n = app();
    assert_eq!(t!(i18n, "hello", name = "Ada"), "Hello Ada");

    i18n.set_locale("fa-IR").unwrap();
    assert_eq!(
        t!(i18n, "hello", name = "Ada"),
        "درود Ada",
        "the most specific catalog wins"
    );
    assert_eq!(t!(i18n, "posts", n = 2), "2 نوشته‌ها", "then the language");
    assert_eq!(t!(i18n, "only.en"), "English only", "then the default");
    assert_eq!(i18n.direction(), Direction::Rtl);

    i18n.set_locale("de").unwrap();
    assert_eq!(
        t!(i18n, "hello", name = "Ada"),
        "Hello Ada",
        "no German catalog yet, so the default"
    );
    assert_eq!(i18n.direction(), Direction::Ltr);
}

#[test]
fn a_more_specific_tag_selects_the_closest_supported_locale() {
    let i18n = app();
    i18n.set_locale("de-AT").unwrap();
    assert_eq!(i18n.locale(), "de");
    assert_eq!(
        i18n.set_locale("ja").unwrap_err(),
        LocaleError::Unsupported("ja".into())
    );
    assert_eq!(
        i18n.set_locale("<x>").unwrap_err(),
        LocaleError::Invalid("<x>".into())
    );
    assert_eq!(i18n.locale(), "de", "a failed switch changes nothing");
}

#[test]
fn views_update_when_the_locale_changes_or_a_catalog_arrives() {
    let i18n = LocaleProvider::new(&["en", "fa"], "en").unwrap();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let (sink, reader) = (Rc::clone(&seen), i18n.clone());
    effect(move || sink.borrow_mut().push(t!(reader, "hello", name = "Ada")));
    // Production mode: nothing is shown before the catalog is there.
    assert_eq!(*seen.borrow(), [""]);

    i18n.add_catalog("en", catalog("hello = \"Hello {name}\"\n"))
        .unwrap();
    i18n.add_catalog("fa", catalog("hello = \"سلام {name}\"\n"))
        .unwrap();
    i18n.set_locale("fa").unwrap();
    assert_eq!(seen.borrow().last().map(String::as_str), Some("سلام Ada"));
    assert!(seen.borrow().len() >= 3);
}

#[test]
fn a_missing_key_is_reported_once_and_never_shown_raw() {
    let i18n = app();
    let reports = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&reports);
    i18n.set_logger(move |r| sink.borrow_mut().push(r.clone()));

    assert_eq!(
        t!(i18n, "nope"),
        "",
        "production shows nothing, not the key"
    );
    t!(i18n, "nope");
    t!(i18n, "nope");
    assert_eq!(
        *reports.borrow(),
        [Report::Missing {
            key: "nope".into(),
            locale: "en".into()
        }],
        "logged once per key and locale"
    );
    i18n.set_locale("fa").unwrap();
    t!(i18n, "nope");
    assert_eq!(reports.borrow().len(), 2, "another locale reports again");

    i18n.set_dev(true);
    assert_eq!(t!(i18n, "other.missing"), "[missing: other.missing]");
}

#[test]
fn a_format_error_is_reported_and_shows_nothing() {
    let i18n = app();
    let reports = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&reports);
    i18n.set_logger(move |r| sink.borrow_mut().push(r.clone()));
    assert_eq!(t!(i18n, "hello"), "", "the `name` argument is missing");
    assert!(
        matches!(&reports.borrow()[0], Report::Format { key, reason } if key == "hello" && reason.contains("name"))
    );
}

#[test]
fn catalogs_are_added_only_for_supported_locales() {
    let i18n = app();
    assert_eq!(
        i18n.add_catalog("ja", Catalog::new()).unwrap_err(),
        LocaleError::Unsupported("ja".into())
    );
    assert!(matches!(
        LocaleProvider::new(&["bad tag"], "en"),
        Err(LocaleError::Invalid(_))
    ));
    assert_eq!(i18n.supported()[0], "en", "the default comes first");
    assert_eq!(i18n.default_locale(), "en");
}

#[test]
fn namespaces_are_searched_in_the_order_they_were_added() {
    let i18n = LocaleProvider::new(&["en"], "en").unwrap();
    i18n.add_catalog(
        "en",
        catalog("shared = \"from posts\"\nposts.title = \"Posts\"\n"),
    )
    .unwrap();
    i18n.add_catalog(
        "en",
        catalog("shared = \"from billing\"\nbilling.title = \"Billing\"\n"),
    )
    .unwrap();
    assert_eq!(t!(i18n, "shared"), "from posts");
    assert_eq!(t!(i18n, "billing.title"), "Billing");
}

#[test]
fn the_provider_is_found_through_context() {
    assert!(use_i18n().is_none());
    let scope = Scope::new();
    scope.run(|| {
        LocaleProvider::fake().install().unwrap();
        assert_eq!(use_i18n().unwrap().locale(), "en");
    });
    scope.dispose();
}

// ---- Checks ----

#[test]
fn a_complete_translation_passes() {
    let en = catalog(
        "hello = \"Hello {name}\"\nposts = \"{n, plural, one {# post} other {# posts}}\"\n",
    );
    let de = catalog(
        "hello = \"Hallo {name}\"\nposts = \"{n, plural, one {# Beitrag} other {# Beiträge}}\"\n",
    );
    let report = check(&en, &[("de", &de)], None);
    assert!(report.passed(), "{:?}", report.issues);
    assert!(report.issues.is_empty());
    assert_eq!(report.untranslated["de"], 0);
}

#[test]
fn missing_extra_and_mismatched_keys_fail() {
    let en = catalog("a = \"{x} {y}\"\nb = \"b\"\nc = \"c\"\n");
    let de = catalog("a = \"{x} {z}\"\nb = \"b\"\nd = \"extra\"\n");
    let report = check(&en, &[("de", &de)], None);
    assert!(!report.passed());
    assert!(report.issues.contains(&Issue::MissingKey {
        locale: "de".into(),
        key: "c".into()
    }));
    assert!(report.issues.contains(&Issue::ExtraKey {
        locale: "de".into(),
        key: "d".into()
    }));
    assert!(report.issues.iter().any(|i| matches!(i,
        Issue::PlaceholderMismatch { key, expected, found, .. }
            if key == "a" && expected == &["x", "y"] && found == &["x", "z"])));
    assert_eq!(report.untranslated["de"], 1);
}

#[test]
fn plural_categories_are_checked_against_the_language() {
    let en = catalog("n = \"{c, plural, one {# a} other {# b}}\"\n");
    let ja = catalog("n = \"{c, plural, one {# a} other {# b}}\"\n");
    let ar_partial = catalog("n = \"{c, plural, one {# a} other {# b}}\"\n");
    let report = check(&en, &[("ja", &ja), ("ar", &ar_partial)], None);
    // Japanese has only `other`, so `one` does not belong.
    assert!(report.issues.contains(&Issue::InvalidPluralCategory {
        locale: "ja".into(),
        key: "n".into(),
        category: "one".into()
    }));
    assert!(!report.passed());
    // Arabic needs five more categories, which is a warning, not a failure.
    let missing: Vec<_> = report
        .issues
        .iter()
        .filter(|i| matches!(i, Issue::MissingPluralCategory { locale, .. } if locale == "ar"))
        .collect();
    assert_eq!(missing.len(), 4, "zero, two, few, many");
    let only_ar = check(&en, &[("ar", &ar_partial)], None);
    assert!(only_ar.passed(), "warnings do not fail CI");
}

#[test]
fn unused_keys_are_warnings() {
    let en = catalog("a = \"a\"\nb = \"b\"\n");
    let used: BTreeSet<String> = ["a".to_owned()].into();
    let report = check(&en, &[], Some(&used));
    assert_eq!(report.issues, [Issue::UnusedKey { key: "b".into() }]);
    assert!(report.passed());
    assert!(
        check(&en, &[], None).issues.is_empty(),
        "without a usage list nothing is reported unused"
    );
}
