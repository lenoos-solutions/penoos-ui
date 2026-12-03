//! Compile-time checks for `view!`: valid templates build, malformed ones fail with a pointed error.

#[test]
fn view_ui() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/pass/*.rs");
    cases.compile_fail("tests/ui/fail/*.rs");
}
