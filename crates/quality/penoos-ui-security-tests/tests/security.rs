//! OWASP-mapped checks for HTML, paths, headers, requests and secrets.

use std::collections::BTreeMap;

use penoos_ui_security_tests::{
    Owasp, html_injection, path_traversal, request_checks, response_headers, script_json_safety,
    secret_not_exposed,
};

#[test]
fn html_injection_finds_script_urls_and_active_markup() {
    assert!(html_injection("hello").is_empty());
    let findings = html_injection(
        "<img src=x onerror=alert(1)><script>alert(1)</script><a href=javascript:alert(1)>",
    );
    assert!(findings.iter().all(|f| f.rule == Owasp::A03));
    assert_eq!(findings.len(), 2);
}

#[test]
fn path_traversal_finds_absolute_windows_and_control_paths() {
    assert!(path_traversal("icons/a.png").is_empty());
    for path in ["/etc/passwd", "../../x", "..\\x", "C:/x", "a\0b", "a\nb"] {
        assert!(
            path_traversal(path).iter().any(|f| f.rule == Owasp::A01),
            "{path:?}"
        );
    }
}

#[test]
fn response_headers_require_all_baseline_security_headers_and_reject_splitting() {
    let good = BTreeMap::from([
        ("x-content-type-options".into(), "nosniff".into()),
        ("x-frame-options".into(), "DENY".into()),
        ("referrer-policy".into(), "same-origin".into()),
    ]);
    assert!(response_headers(&good).is_empty());
    let mut bad = good.clone();
    bad.remove("x-frame-options");
    bad.insert("x-test".into(), "a\r\nset-cookie: pwned=1".into());
    let findings = response_headers(&bad);
    assert!(
        findings
            .iter()
            .any(|f| f.reason.contains("missing `x-frame-options`"))
    );
    assert!(findings.iter().any(|f| f.reason.contains("can split")));
}

#[test]
fn server_function_requests_need_post_json_and_same_origin() {
    assert!(
        request_checks(
            "POST",
            "application/json; charset=utf-8",
            true,
            Some("same-origin")
        )
        .is_empty()
    );
    let findings = request_checks("GET", "text/plain", false, Some("cross-site"));
    assert_eq!(findings.len(), 4);
    assert!(
        findings
            .iter()
            .all(|f| matches!(f.rule, Owasp::A01 | Owasp::A04))
    );
}

#[test]
fn secrets_are_never_exposed() {
    assert!(secret_not_exposed("hello", "hunter2").is_empty());
    let finding = secret_not_exposed("body hunter2", "hunter2");
    assert_eq!(finding[0].rule, Owasp::A02);
}

#[test]
fn script_json_must_escape_every_script_breaker() {
    assert!(script_json_safety(r#"{"ok":true}"#).is_empty());
    for bad in ["</script>", "<b>", "x>y", "a&b", "\u{2028}", "\u{2029}"] {
        assert!(script_json_safety(bad).iter().any(|f| f.rule == Owasp::A03));
    }
}
