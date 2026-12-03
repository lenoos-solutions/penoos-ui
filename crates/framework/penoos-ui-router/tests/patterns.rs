//! URL parsing and pattern matching.

use penoos_ui_router::{Location, Matched, ParamType, Pattern, decode, encode};

fn segs(path: &str) -> Vec<String> {
    Location::parse(path).segments()
}

fn params(pattern: &str, path: &str) -> Option<Vec<(String, String)>> {
    match Pattern::parse(pattern).unwrap().matches(&segs(path)) {
        Matched::Yes(p) => Some(
            p.iter()
                .map(|(n, v)| (n.to_owned(), v.to_owned()))
                .collect(),
        ),
        _ => None,
    }
}

#[test]
fn locations_are_normalized() {
    let l = Location::parse("users//7/?tab=a+b&tab=c&flag#top%20x");
    assert_eq!(l.path(), "/users/7");
    assert_eq!(l.query().get("tab"), Some("a b"));
    assert_eq!(l.query().get_all("tab").collect::<Vec<_>>(), ["a b", "c"]);
    assert_eq!(l.query().get("flag"), Some(""));
    assert_eq!(l.hash(), "top x");
    assert_eq!(Location::parse("").path(), "/");
}

#[test]
fn an_encoded_slash_stays_inside_one_segment() {
    let l = Location::parse("/files/a%2Fb/c");
    assert_eq!(l.segments(), ["files", "a/b", "c"]);
}

#[test]
fn encode_and_decode_round_trip_and_reject_bad_input() {
    let text = "a b/ü?&=#";
    assert_eq!(decode(&encode(text)).as_deref(), Some(text));
    assert_eq!(encode("a/b"), "a%2Fb");
    assert_eq!(decode("%zz"), None);
    assert_eq!(decode("%C3"), None, "a lone byte is not UTF-8");
    assert_eq!(decode("%"), None);
}

#[test]
fn display_re_encodes_the_query_and_hash() {
    let l = Location::parse("/a?q=x%26y#h");
    assert_eq!(l.to_string(), "/a?q=x%26y#h");
}

#[test]
fn static_and_param_segments() {
    assert_eq!(params("/users", "/users"), Some(vec![]));
    assert_eq!(params("/users", "/user"), None);
    assert_eq!(params("/users", "/users/7"), None);
    assert_eq!(
        params("/users/:id", "/users/ada"),
        Some(vec![("id".into(), "ada".into())])
    );
    assert_eq!(params("/users/:id", "/users"), None);
    assert_eq!(params("/", "/"), Some(vec![]));
}

#[test]
fn typed_params_report_the_failing_value() {
    let p = Pattern::parse("/users/:id<u64>").unwrap();
    assert!(matches!(p.matches(&segs("/users/7")), Matched::Yes(_)));
    let Matched::BadParam(error) = p.matches(&segs("/users/-1")) else {
        panic!("expected a parameter error");
    };
    assert_eq!(error.name, "id");
    assert_eq!(error.expected, ParamType::U64);
    assert_eq!(error.found, "-1");
    assert_eq!(error.to_string(), "parameter `id` must be u64, found `-1`");
    assert!(matches!(p.matches(&segs("/other/7")), Matched::No));
}

#[test]
fn every_param_type_accepts_and_rejects() {
    for (ty, good, bad) in [
        ("u64", "18446744073709551615", "18446744073709551616"),
        ("i64", "-5", "5.0"),
        ("u32", "4294967295", "4294967296"),
        ("i32", "-2147483648", "2147483648"),
        ("f64", "1.5", "NaN"),
        ("bool", "true", "yes"),
    ] {
        let pattern = Pattern::parse(&format!("/:v<{ty}>")).unwrap();
        let good = [good.to_owned()];
        let bad = [bad.to_owned()];
        assert!(
            matches!(pattern.matches(&good), Matched::Yes(_)),
            "{ty} accepts"
        );
        assert!(
            matches!(pattern.matches(&bad), Matched::BadParam(_)),
            "{ty} rejects"
        );
    }
    let any = Pattern::parse("/:v<str>").unwrap();
    assert!(matches!(any.matches(&["x".to_owned()]), Matched::Yes(_)));
}

#[test]
fn segment_globs() {
    assert!(params("/files/*.pdf", "/files/a.pdf").is_some());
    assert!(params("/files/*.pdf", "/files/a.png").is_none());
    assert!(params("/files/*.pdf", "/files/x/a.pdf").is_none());
    assert!(params("/f/file-?", "/f/file-1").is_some());
    assert!(params("/f/file-?", "/f/file-12").is_none());
    assert!(params("/f/[ab]x", "/f/bx").is_some());
    assert!(params("/f/[a-c]x", "/f/dx").is_none());
    assert!(params("/f/[!a]x", "/f/bx").is_some());
    assert!(params("/f/[!a]x", "/f/ax").is_none());
    assert!(params("/f/{png,jpg}", "/f/jpg").is_some());
    assert!(params("/f/{png,jpg}", "/f/gif").is_none());
    assert!(params("/f/a*b*c", "/f/aXXbYYc").is_some());
    assert!(params("/f/a*b*c", "/f/aXXbYY").is_none());
    assert!(params("/f/*.PDF", "/f/a.pdf").is_none(), "case-sensitive");
}

#[test]
fn rest_segments_capture_the_remaining_path() {
    assert_eq!(
        params("/docs/**", "/docs/a/b/c"),
        Some(vec![("rest".into(), "a/b/c".into())])
    );
    assert_eq!(
        params("/docs/**", "/docs"),
        Some(vec![("rest".into(), String::new())])
    );
    assert_eq!(
        params("/docs/*path", "/docs/x/y"),
        Some(vec![("path".into(), "x/y".into())])
    );
    assert_eq!(
        params("/*", "/anything/at/all"),
        Some(vec![("rest".into(), "anything/at/all".into())])
    );
    assert_eq!(
        params("/**", "/"),
        Some(vec![("rest".into(), String::new())])
    );
}

#[test]
fn bad_patterns_are_rejected_with_a_reason() {
    for (pattern, reason) in [
        ("/a/**/b", "only at the end"),
        ("/a/:id<nope>", "unknown parameter type"),
        ("/a/:id<u64", "must end with"),
        ("/a/:1x", "not a valid parameter name"),
        ("/a/:id/:id", "used twice"),
        ("/a/[ab", "no closing"),
        ("/a/{a,b", "no closing"),
        ("/a/{a,{b,c}}", "nested"),
        ("/a/[]x", "empty"),
    ] {
        let error = Pattern::parse(pattern).unwrap_err();
        assert!(
            error.reason.contains(reason),
            "{pattern}: {} should mention `{reason}`",
            error.reason
        );
    }
}

#[test]
fn glob_matching_stays_fast_on_hostile_input() {
    let pattern = Pattern::parse("/f/*a*a*a*a*a*a*a*a*b").unwrap();
    let text = "a".repeat(2000);
    let start = std::time::Instant::now();
    assert!(matches!(
        pattern.matches(&["f".to_owned(), text]),
        Matched::No
    ));
    assert!(start.elapsed().as_secs() < 2);
}
