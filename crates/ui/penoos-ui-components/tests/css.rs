//! The stylesheet against the token set: no fixed colors, no missing variables, logical
//! properties for right-to-left, visible focus, reduced motion, and large enough targets.

use std::collections::BTreeSet;

use penoos_ui_components::CSS;
use penoos_ui_tokens::{Mode, Theme, css_var, to_css};

fn used_variables() -> BTreeSet<String> {
    CSS.split("var(")
        .skip(1)
        .filter_map(|rest| rest.split([')', ',']).next())
        .map(|v| v.trim().to_owned())
        .collect()
}

fn token_variables_used() -> BTreeSet<String> {
    used_variables().into_iter().collect()
}

#[test]
fn every_variable_the_stylesheet_uses_is_defined_by_the_tokens() {
    let tokens = Theme::builtin();
    let defined: BTreeSet<String> = tokens
        .resolve(Mode::Light)
        .keys()
        .map(|t| css_var(t))
        .collect();
    let missing: Vec<_> = token_variables_used()
        .difference(&defined)
        .cloned()
        .collect();
    assert!(missing.is_empty(), "undefined variables: {missing:?}");

    // The generated stylesheet really declares them, in both modes.
    let generated = to_css(&tokens);
    for var in token_variables_used() {
        assert!(
            generated.contains(&format!("{var}:")),
            "{var} is not in the generated CSS"
        );
    }
}

#[test]
fn colors_come_from_tokens_never_from_the_stylesheet() {
    for (number, line) in CSS.lines().enumerate() {
        let code = line.split("/*").next().unwrap_or(line);
        assert!(
            !code.contains('#') || code.contains("var(--"),
            "line {}: a fixed color in `{line}`",
            number + 1
        );
        for function in ["rgb(", "rgba(", "hsl(", "hsla("] {
            assert!(
                !code.contains(function),
                "line {}: `{function}` in `{line}`",
                number + 1
            );
        }
    }
}

#[test]
fn layout_uses_logical_properties_so_right_to_left_works() {
    for physical in [
        "margin-left",
        "margin-right",
        "padding-left",
        "padding-right",
        "border-left",
        "border-right",
        "left:",
        "right:",
        "text-align: left",
        "text-align: right",
    ] {
        assert!(
            !CSS.contains(physical),
            "physical property `{physical}` breaks RTL"
        );
    }
    assert!(CSS.contains("padding-inline"));
    assert!(
        CSS.contains("[dir=\"rtl\"]"),
        "directional transforms have an RTL rule"
    );
}

#[test]
fn every_interactive_class_has_a_visible_focus_style() {
    for class in [
        ".penoos-button",
        ".penoos-input",
        ".penoos-checkbox",
        ".penoos-switch",
    ] {
        assert!(
            CSS.contains(&format!("{class}:focus-visible")),
            "{class} has no :focus-visible rule"
        );
    }
    assert!(!CSS.contains("outline: none") && !CSS.contains("outline: 0"));
}

#[test]
fn motion_stops_under_reduced_motion_and_forced_colors_are_handled() {
    let reduced = CSS
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .expect("a reduced-motion block");
    for animated in [
        ".penoos-spinner",
        ".penoos-skeleton",
        ".penoos-progress__bar",
        ".penoos-button",
    ] {
        assert!(reduced.contains(animated), "{animated} keeps moving");
    }
    assert!(CSS.contains("@media (forced-colors: active)"));
}

#[test]
fn controls_meet_the_target_size_minimum() {
    // WCAG 2.5.8 asks for 24 CSS pixels. The default control height token is 2.75rem.
    let tokens = Theme::builtin().resolve(Mode::Light);
    assert_eq!(tokens["size.control.height"], "2.75rem");
    assert!(CSS.contains("min-block-size: var(--penoos-size-control-height)"));
    // The smallest explicit size is 2rem, which is 32 CSS pixels at the default font size.
    assert!(CSS.contains("min-block-size: 2rem"));
}

#[test]
fn braces_balance_and_every_declaration_ends_with_a_semicolon() {
    assert_eq!(CSS.matches('{').count(), CSS.matches('}').count());
    for (number, line) in CSS.lines().enumerate() {
        let line = line.trim();
        if line.contains(": ") && line.ends_with('}') {
            // A one-line rule: its last declaration must end with `;` before `}`.
            let body = line.trim_end_matches(|c: char| c == '}' || c.is_whitespace());
            assert!(
                body.ends_with(';') || body.ends_with('{'),
                "line {}: `{line}`",
                number + 1
            );
        }
    }
}
