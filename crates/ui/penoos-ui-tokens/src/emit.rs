//! Output: CSS custom properties, Rust constants, and a Tailwind preset.
//!
//! All three read the same resolved tokens, so the pure CSS path and the Tailwind path cannot
//! drift apart. Names follow doc 19 §3: a token `color.text.primary` becomes the custom property
//! `--penoos-color-text-primary`. Every value was checked with `is_safe_css_value` when the theme
//! was read, and the writers check again, so a theme built in code cannot inject CSS either.

use crate::theme::{Layer, Mode, Theme, is_safe_css_value};

/// The custom property for a token path: `color.text.primary` is `--penoos-color-text-primary`.
pub fn css_var(token: &str) -> String {
    format!("--penoos-{}", token.replace('.', "-"))
}

/// The Rust constant name for a token path: `color.text.primary` is `COLOR_TEXT_PRIMARY`.
pub fn const_name(token: &str) -> String {
    token
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

fn declarations(tokens: &Layer, indent: &str) -> String {
    let mut out = String::new();
    for (token, value) in tokens {
        if is_safe_css_value(value) {
            out.push_str(&format!("{indent}{}: {value};\n", css_var(token)));
        }
    }
    out
}

/// The tokens of `mode` that differ from `base`, so a media query repeats only what changes.
fn differences(base: &Layer, mode: &Layer) -> Layer {
    mode.iter()
        .filter(|(token, value)| base.get(*token) != Some(*value))
        .map(|(token, value)| (token.clone(), value.clone()))
        .collect()
}

/// The stylesheet for a theme.
///
/// - `:root` holds the mode-independent tokens and the light theme.
/// - `[data-theme="dark"]` and `[data-theme="light"]` select a mode explicitly.
/// - `prefers-color-scheme: dark` applies the dark theme when `data-theme` is not set, which is
///   how the `system` mode works without script.
/// - `prefers-contrast: more` and `[data-contrast="more"]` apply the high-contrast overlays.
/// - `prefers-reduced-motion: reduce` sets the motion durations to zero.
/// - `forced-colors: active` keeps the focus ring visible with a system color.
pub fn to_css(theme: &Theme) -> String {
    let light = theme.resolve(Mode::Light);
    let dark = theme.resolve(Mode::Dark);
    let dark_only = differences(&light, &dark);
    let hc_light = differences(&light, &theme.resolve_high_contrast(Mode::Light));
    let hc_dark_over_light = differences(&light, &theme.resolve_high_contrast(Mode::Dark));

    let mut css = format!(
        "/* Generated from theme `{}`. Do not edit. */\n",
        theme.name
    );
    css.push_str(":root {\n  color-scheme: light dark;\n");
    css.push_str(&declarations(&light, "  "));
    css.push_str("}\n");

    css.push_str("[data-theme=\"light\"] {\n  color-scheme: light;\n");
    css.push_str(&declarations(&light, "  "));
    css.push_str("}\n");

    css.push_str("[data-theme=\"dark\"] {\n  color-scheme: dark;\n");
    css.push_str(&declarations(&dark_only, "  "));
    css.push_str("}\n");

    css.push_str("@media (prefers-color-scheme: dark) {\n  :root:not([data-theme]) {\n");
    css.push_str(&declarations(&dark_only, "    "));
    css.push_str("  }\n}\n");

    css.push_str("@media (prefers-contrast: more) {\n  :root:not([data-theme]) {\n");
    css.push_str(&declarations(&hc_light, "    "));
    css.push_str("  }\n}\n");
    css.push_str("@media (prefers-contrast: more) and (prefers-color-scheme: dark) {\n  :root:not([data-theme]) {\n");
    css.push_str(&declarations(&hc_dark_over_light, "    "));
    css.push_str("  }\n}\n");
    css.push_str("[data-theme=\"light\"][data-contrast=\"more\"] {\n");
    css.push_str(&declarations(&hc_light, "  "));
    css.push_str("}\n");
    css.push_str("[data-theme=\"dark\"][data-contrast=\"more\"] {\n");
    css.push_str(&declarations(&hc_dark_over_light, "  "));
    css.push_str("}\n");

    let motion: Layer = light
        .iter()
        .filter(|(token, _)| token.starts_with("motion.duration."))
        .map(|(token, _)| (token.clone(), "0ms".to_owned()))
        .collect();
    css.push_str("@media (prefers-reduced-motion: reduce) {\n  :root {\n");
    css.push_str(&declarations(&motion, "    "));
    css.push_str("  }\n}\n");

    css.push_str(&format!(
        "@media (forced-colors: active) {{\n  :root {{\n    {}: Highlight;\n  }}\n}}\n",
        css_var("color.focus-ring")
    ));
    css
}

/// A Rust source file with one constant per token, holding the custom property name, plus the
/// list of all of them. Components use these instead of spelling names as strings.
pub fn to_rust_constants(theme: &Theme) -> String {
    let tokens = theme.resolve(Mode::Light);
    let mut out = format!(
        "//! Token names for theme `{}`. Generated: do not edit.\n\n",
        theme.name
    );
    for token in tokens.keys() {
        out.push_str(&format!(
            "/// `{token}` as a CSS custom property.\npub const {}: &str = \"{}\";\n\n",
            const_name(token),
            css_var(token)
        ));
    }
    out.push_str("/// Every token name, in order.\npub const ALL: &[&str] = &[\n");
    for token in tokens.keys() {
        out.push_str(&format!("    \"{}\",\n", css_var(token)));
    }
    out.push_str("];\n");
    out
}

/// A Tailwind preset that maps utility names to the custom properties, so `bg-surface` is
/// `background-color: var(--penoos-color-surface)`.
pub fn to_tailwind_preset(theme: &Theme) -> String {
    let tokens = theme.resolve(Mode::Light);
    // (token prefix, Tailwind theme key)
    let groups: &[(&str, &str)] = &[
        ("color.", "colors"),
        ("space.", "spacing"),
        ("radius.", "borderRadius"),
        ("font.family.", "fontFamily"),
        ("font.size.", "fontSize"),
        ("shadow.", "boxShadow"),
        ("z.", "zIndex"),
        ("motion.duration.", "transitionDuration"),
        ("motion.easing.", "transitionTimingFunction"),
    ];
    let mut out = format!(
        "// Tailwind preset for theme `{}`. Generated: do not edit.\nmodule.exports = {{\n  theme: {{\n    extend: {{\n",
        theme.name
    );
    for (prefix, key) in groups {
        let entries: Vec<String> = tokens
            .keys()
            .filter_map(|token| {
                let name = token.strip_prefix(prefix)?.replace('.', "-");
                Some(format!("        '{name}': 'var({})',\n", css_var(token)))
            })
            .collect();
        if entries.is_empty() {
            continue;
        }
        out.push_str(&format!("      {key}: {{\n"));
        out.extend(entries);
        out.push_str("      },\n");
    }
    out.push_str("    },\n  },\n};\n");
    out
}
