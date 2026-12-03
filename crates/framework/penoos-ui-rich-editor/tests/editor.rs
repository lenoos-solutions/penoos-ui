//! Rich editor sanitizer and document model tests.

use penoos_ui_rich_editor::{Document, Mark, Run, safe_link, sanitize_html};

#[test]
fn plain_documents_preserve_lines() {
    let d = Document::plain("one\ntwo");
    assert_eq!(d.text(), "one\ntwo");
    assert_eq!(d.blocks.len(), 2)
}
#[test]
fn sanitizer_allows_typed_tags_and_escapes_text() {
    assert_eq!(
        sanitize_html("<b>Hello</b> & <i>x</i>").unwrap(),
        "Hello &amp; x"
    );
    assert!(sanitize_html("<script>x</script>").is_err())
}
#[test]
fn links_only_allow_safe_schemes() {
    assert_eq!(
        safe_link("https://example.com"),
        Some("https://example.com".into())
    );
    assert_eq!(safe_link("javascript:alert(1)"), None)
}
#[test]
fn marks_are_typed() {
    let r = Run {
        text: "Bold".into(),
        marks: [Mark::Bold].into_iter().collect(),
    };
    assert!(r.marks.contains(&Mark::Bold))
}
