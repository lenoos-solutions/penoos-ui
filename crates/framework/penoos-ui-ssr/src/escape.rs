//! Escaping and name checks for HTML output. Everything the renderer writes goes through here.
//!
//! The rules follow the OWASP cross-site scripting guidance: escape by context, never trust a
//! name or a URL, and keep data out of script-breaking positions.

/// Escapes text for an element body: `&`, `<`, and `>`.
pub fn escape_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    out
}

/// Escapes a value for a double-quoted attribute: `&`, `<`, `>`, `"`, and `'`.
pub fn escape_attr(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Returns true for a tag name made of ASCII letters, digits, and `-`, starting with a letter.
pub fn is_valid_tag(tag: &str) -> bool {
    let mut chars = tag.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Returns true for an attribute name that cannot break out of the tag.
///
/// Names are limited to ASCII letters, digits, `-`, `_`, `:`, and `.`. A name that starts with
/// `on` is refused: event handlers are attached with `on:event`, never as HTML attributes.
pub fn is_valid_attr_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))
        && !name.to_ascii_lowercase().starts_with("on")
}

/// Returns true for attributes whose value is a URL.
pub fn is_url_attr(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "href" | "src" | "action" | "formaction" | "poster" | "xlink:href" | "data" | "srcset"
    )
}

/// Returns true when a URL has a scheme that can run script: `javascript:`, `vbscript:`, or
/// `data:` other than an image. Whitespace and control characters inside the scheme are
/// ignored, because browsers ignore them too.
pub fn is_dangerous_url(url: &str) -> bool {
    let compact: String = url
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect::<String>()
        .to_ascii_lowercase();
    compact.starts_with("javascript:")
        || compact.starts_with("vbscript:")
        || (compact.starts_with("data:") && !compact.starts_with("data:image/"))
}

/// Escapes JSON for embedding in a `<script type="application/json">` element.
///
/// `<`, `>`, and `&` become `\u003c`, `\u003e`, and `\u0026`, so the data can never close the
/// script element or open a comment. U+2028 and U+2029 are escaped as well. The result is still
/// valid JSON that parses to the same value.
pub fn escape_json_for_script(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out
}

/// Elements that have no end tag and no children.
pub const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// Elements whose text is not parsed as HTML, so escaping would show wrong text and leaving it
/// raw could close the element early.
pub const RAW_TEXT_ELEMENTS: &[&str] = &["script", "style"];
