//! WCAG 2.2 checks.

use penoos_ui_a11y_check::{Element, Wcag, check, contrast};

#[test]
fn an_unnamed_small_unfocused_control_fails() {
    let findings = check(&[Element {
        tag: "button".into(),
        interactive: true,
        width_px: 20.0,
        height_px: 20.0,
        contrast: Some(4.0),
        ..Element::default()
    }]);
    assert!(findings.iter().any(|f| f.rule == Wcag::Wcag131));
    assert!(findings.iter().any(|f| f.rule == Wcag::Wcag247));
    assert!(findings.iter().any(|f| f.rule == Wcag::Wcag258));
    assert!(findings.iter().any(|f| f.rule == Wcag::Wcag143));
}

#[test]
fn a_named_visible_control_passes_and_contrast_matches_wcag() {
    let findings = check(&[Element {
        tag: "button".into(),
        interactive: true,
        label: Some("Save".into()),
        width_px: 44.0,
        height_px: 44.0,
        focus_visible: true,
        contrast: Some(7.0),
        ..Element::default()
    }]);
    assert!(findings.is_empty());
    let black = (0, 0, 0);
    let white = (255, 255, 255);
    assert!((contrast(black, white) - 21.0).abs() < 0.01);
    assert!(contrast((118, 118, 118), white) >= 4.5);
}
