//! The document shell and the safe embedding of loader data.

use penoos_ui_json::{Value, parse};
use penoos_ui_ssr::escape::{escape_attr, escape_json_for_script, escape_text, is_dangerous_url};
use penoos_ui_ssr::{DATA_ID, Document, DocumentError};

#[test]
fn a_document_wraps_the_app_with_head_data_and_scripts() {
    let data = parse(r#"{"user":{"id":42,"name":"Ada"}}"#).unwrap();
    let page = Document::new()
        .lang("fa-IR")
        .title("Users & more")
        .stylesheet("/app.css")
        .module_script("/app.js")
        .data("route", data)
        .render("<p>hi</p>")
        .unwrap();
    assert_eq!(
        page,
        "<!DOCTYPE html><html lang=\"fa-IR\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>Users &amp; more</title><link rel=\"stylesheet\" href=\"/app.css\"></head>\
         <body><div id=\"app\"><p>hi</p></div>\
         <script type=\"application/json\" id=\"penoos-data\">\
         {\"route\":{\"user\":{\"id\":42,\"name\":\"Ada\"}}}</script>\
         <script type=\"module\" src=\"/app.js\"></script></body></html>"
    );
}

#[test]
fn parts_split_the_shell_from_the_tail_for_streaming() {
    let (head, tail) = Document::new().title("t").parts().unwrap();
    assert!(head.ends_with("<div id=\"app\">"));
    assert_eq!(tail, "</div></body></html>");
}

#[test]
fn data_cannot_close_the_script_element_or_open_a_comment() {
    let hostile = "</script><script>alert(1)</script><!-- & \u{2028}\u{2029}";
    let value = Value::String(hostile.to_owned());
    let page = Document::new().data("x", value.clone()).render("").unwrap();

    let start = page.find("id=\"penoos-data\">").unwrap() + "id=\"penoos-data\">".len();
    let end = page[start..].find("</script>").unwrap() + start;
    let embedded = &page[start..end];
    assert!(!embedded.contains('<') && !embedded.contains('>') && !embedded.contains('&'));
    assert!(!embedded.contains('\u{2028}') && !embedded.contains('\u{2029}'));

    // The escaped text is still JSON, and it decodes to exactly what went in.
    let round = parse(embedded).unwrap();
    assert_eq!(round, Value::Object(vec![("x".to_owned(), value)]));
}

#[test]
fn a_nonce_is_written_on_every_script() {
    let page = Document::new()
        .nonce("abc\"123")
        .module_script("/a.js")
        .data("k", Value::Null)
        .render("")
        .unwrap();
    assert_eq!(page.matches("nonce=\"abc&quot;123\"").count(), 2);
}

#[test]
fn bad_input_is_rejected_before_any_html_is_written() {
    assert_eq!(
        Document::new().lang("en\"><x").parts().unwrap_err(),
        DocumentError::BadLang("en\"><x".into())
    );
    assert_eq!(
        Document::new()
            .stylesheet("javascript:alert(1)")
            .parts()
            .unwrap_err(),
        DocumentError::DangerousUrl("javascript:alert(1)".into())
    );
    assert_eq!(
        Document::new()
            .data("a\":1,\"b", Value::Null)
            .parts()
            .unwrap_err(),
        DocumentError::BadDataKey("a\":1,\"b".into())
    );
    assert!(matches!(
        Document::new().data("n", Value::Number(f64::NAN)).parts(),
        Err(DocumentError::Json(_))
    ));
}

#[test]
fn the_data_element_id_is_stable_for_the_client() {
    assert_eq!(DATA_ID, "penoos-data");
}

#[test]
fn escape_helpers_cover_every_special_character() {
    assert_eq!(
        escape_text("<a href=\"x\">&'"),
        "&lt;a href=\"x\"&gt;&amp;'"
    );
    assert_eq!(
        escape_attr("<a href=\"x\">&'"),
        "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
    );
    assert_eq!(escape_json_for_script("</script>"), "\\u003c/script\\u003e");
}

#[test]
fn dangerous_urls_are_found_through_tricks_browsers_allow() {
    for url in [
        "javascript:alert(1)",
        "JAVASCRIPT:alert(1)",
        " \tjava\nscript:alert(1)",
        "vbscript:x",
        "data:text/html,<script>",
    ] {
        assert!(is_dangerous_url(url), "{url:?} must be refused");
    }
    for url in [
        "/path",
        "https://example.com/?q=javascript:",
        "data:image/png;base64,AA",
        "mailto:a@b.c",
    ] {
        assert!(!is_dangerous_url(url), "{url:?} is fine");
    }
}
