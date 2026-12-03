//! The dashboard on the server renderer, across form factors, locales, and themes.

use penoos_ui_providers::{FormFactor, ThemeMode};
use penoos_ui_responsive_dashboard::{Context, dashboard};
use penoos_ui_ssr::render_to_string;

fn page(cx: &Context) -> String {
    let rendered = render_to_string(|r| dashboard(r, cx));
    assert!(rendered.warnings.is_empty(), "{:?}", rendered.warnings);
    rendered.html
}

#[test]
fn each_form_factor_builds_its_own_shell() {
    let cx = Context::new();
    for (width, shell, columns) in [
        (400.0, "compact", "1"),
        (700.0, "medium", "1"),
        (1200.0, "expanded", "2"),
    ] {
        cx.layout.set_width(width);
        let html = page(&cx);
        assert!(
            html.contains(&format!("data-layout=\"{shell}\"")),
            "{width}: {html}"
        );
        assert!(html.contains(&format!("data-columns=\"{columns}\"")));
        for other in ["compact", "medium", "expanded"]
            .iter()
            .filter(|o| **o != shell)
        {
            assert!(
                !html.contains(&format!("data-layout=\"{other}\"")),
                "{other} must not be built"
            );
        }
    }
}

#[test]
fn the_compact_shell_puts_the_menu_in_a_labelled_drawer() {
    let cx = Context::new();
    cx.layout.set_width(360.0);
    let html = page(&cx);
    assert!(html.contains("role=\"dialog\""));
    assert!(html.contains("aria-label=\"Menu\""));
    cx.layout.set_width(1200.0);
    assert!(
        !page(&cx).contains("role=\"dialog\""),
        "wide layouts show the navigation in place"
    );
}

#[test]
fn english_is_left_to_right_and_persian_is_right_to_left() {
    let cx = Context::new();
    let en = page(&cx);
    assert!(en.contains("dir=\"ltr\"") && en.contains("lang=\"en\""));
    assert!(en.contains(">Dashboard<") && en.contains("1 active user<"));
    assert!(en.contains("Your plan renews on 2026-12-01."));

    cx.i18n.set_locale("fa").unwrap();
    let fa = page(&cx);
    assert!(fa.contains("dir=\"rtl\"") && fa.contains("lang=\"fa\""));
    assert!(fa.contains(">داشبورد<") && fa.contains("اشتراک شما در 2026-12-01 تمدید می‌شود."));
    assert!(!fa.contains("Dashboard"), "no English left over: {fa}");
}

#[test]
fn plurals_and_data_follow_the_signals() {
    let cx = Context::new();
    cx.users.set(5);
    cx.quota.set(75.0);
    let html = page(&cx);
    assert!(html.contains("5 active users"));
    assert!(html.contains("aria-valuenow=\"75\""));
    assert!(html.contains("width:75%"));
}

#[test]
fn the_theme_reaches_the_root_element() {
    let cx = Context::new();
    assert!(page(&cx).contains("data-theme=\"light\""));
    cx.theme.set_mode(ThemeMode::Dark);
    let html = page(&cx);
    assert!(html.contains("data-theme=\"dark\""));
    assert!(html.contains("color-scheme:dark"));
}

#[test]
fn the_page_has_one_h1_and_labelled_landmarks() {
    let cx = Context::new();
    cx.layout.set_width(1200.0);
    let html = page(&cx);
    assert_eq!(html.matches("<h1").count(), 1);
    assert!(html.contains("<nav aria-label=\"Main\">"));
    assert!(html.contains("<main"));
    assert!(html.contains("<header>"));
    // The card title is an h2, below the page's h1.
    assert!(html.contains("<h2 class=\"penoos-card__title\""));
    assert_eq!(cx.layout.form_factor(), FormFactor::Expanded);
}

#[test]
fn the_page_uses_only_component_classes_for_styling() {
    let cx = Context::new();
    let html = page(&cx);
    // No inline colors: everything visual comes from the token stylesheet.
    for forbidden in [
        "color:#",
        "background:#",
        "style=\"color:",
        "style=\"background:",
    ] {
        assert!(!html.contains(forbidden), "`{forbidden}` in {html}");
    }
    assert!(html.contains("penoos-card") && html.contains("penoos-alert"));
}

#[test]
fn the_stylesheet_and_tokens_cover_the_page() {
    // Every custom property the components use is defined by the generated token stylesheet.
    let tokens = penoos_ui_tokens::to_css(&penoos_ui_tokens::Theme::builtin());
    for variable in penoos_ui_components::CSS
        .split("var(")
        .skip(1)
        .filter_map(|r| r.split([')', ',']).next())
    {
        assert!(
            tokens.contains(&format!("{}:", variable.trim())),
            "{variable}"
        );
    }
}
