//! OWASP-mapped security test helpers.
//!
//! These are assertions for program text and HTTP-shaped values, not a substitute for a real
//! penetration test. They cover the rules that Penoos can enforce locally: injection, broken
//! access control, secret data, unsafe paths, and unsafe JSON embedding.

use std::collections::BTreeMap;

/// Stable OWASP Top 10 2021 identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owasp {
    /// Broken access control.
    A01,
    /// Cryptographic failures.
    A02,
    /// Injection.
    A03,
    /// Insecure design.
    A04,
    /// Security misconfiguration.
    A05,
    /// Vulnerable and outdated components.
    A06,
    /// Identification and authentication failures.
    A07,
    /// Software and data integrity failures.
    A08,
    /// Security logging and monitoring failures.
    A09,
    /// Server-side request forgery.
    A10,
}

impl Owasp {
    /// The stable identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::A01 => "A01",
            Self::A02 => "A02",
            Self::A03 => "A03",
            Self::A04 => "A04",
            Self::A05 => "A05",
            Self::A06 => "A06",
            Self::A07 => "A07",
            Self::A08 => "A08",
            Self::A09 => "A09",
            Self::A10 => "A10",
        }
    }
}

/// One failed security assertion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// OWASP rule.
    pub rule: Owasp,
    /// Why it failed.
    pub reason: String,
}

/// Returns findings for HTML/JS text.
pub fn html_injection(text: &str) -> Vec<Finding> {
    let lower = text.to_ascii_lowercase();
    let mut findings = Vec::new();
    if lower.contains("javascript:") || lower.contains("vbscript:") {
        findings.push(Finding {
            rule: Owasp::A03,
            reason: "script URL in HTML text".to_owned(),
        });
    }
    if lower.contains("<script") || lower.contains("onerror=") || lower.contains("onload=") {
        findings.push(Finding {
            rule: Owasp::A03,
            reason: "active markup or an event attribute".to_owned(),
        });
    }
    findings
}

/// Returns findings for a path. It refuses traversal, absolute paths, Windows roots, and control
/// characters.
pub fn path_traversal(path: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let bad = path.starts_with('/')
        || path.contains("..")
        || path.contains('\\')
        || path.contains(':')
        || path.chars().any(char::is_control);
    if bad {
        findings.push(Finding {
            rule: Owasp::A01,
            reason: format!("unsafe path `{path}`"),
        });
    }
    findings
}

/// Returns findings for HTTP headers. It refuses split values and checks for baseline headers.
pub fn response_headers(headers: &BTreeMap<String, String>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (name, value) in headers {
        if name.contains(['\r', '\n', ':']) || value.contains(['\r', '\n']) {
            findings.push(Finding {
                rule: Owasp::A05,
                reason: format!("response header `{name}` can split"),
            });
        }
    }
    for required in [
        "x-content-type-options",
        "x-frame-options",
        "referrer-policy",
    ] {
        if !headers.contains_key(required) {
            findings.push(Finding {
                rule: Owasp::A05,
                reason: format!("missing `{required}`"),
            });
        }
    }
    findings
}

/// A server-function call: same-origin and content-type checks.
pub fn request_checks(
    method: &str,
    content_type: &str,
    origin_matches: bool,
    sec_fetch_site: Option<&str>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    if method != "POST" {
        findings.push(Finding {
            rule: Owasp::A01,
            reason: "server function uses a method other than POST".to_owned(),
        });
    }
    if !content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .eq_ignore_ascii_case("application/json")
    {
        findings.push(Finding {
            rule: Owasp::A04,
            reason: "server function does not require JSON".to_owned(),
        });
    }
    if !origin_matches {
        findings.push(Finding {
            rule: Owasp::A01,
            reason: "Origin does not match Host".to_owned(),
        });
    }
    if sec_fetch_site.is_some_and(|s| !matches!(s, "same-origin" | "none")) {
        findings.push(Finding {
            rule: Owasp::A01,
            reason: "Sec-Fetch-Site is cross-origin".to_owned(),
        });
    }
    findings
}

/// A secret should never appear in the client-facing text.
pub fn secret_not_exposed(client_text: &str, secret: &str) -> Vec<Finding> {
    if !secret.is_empty() && client_text.contains(secret) {
        vec![Finding {
            rule: Owasp::A02,
            reason: "a secret is exposed in client text".to_owned(),
        }]
    } else {
        Vec::new()
    }
}

/// JSON that will be embedded in a script must escape `<`, `>`, `&`, U+2028 and U+2029.
pub fn script_json_safety(text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    if text.contains(['<', '>', '&']) || text.contains(['\u{2028}', '\u{2029}']) {
        findings.push(Finding {
            rule: Owasp::A03,
            reason: "JSON data can close or modify a script element".to_owned(),
        });
    }
    findings
}
