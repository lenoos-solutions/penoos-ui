//! The theme model: layers, validation, and the built-in theme (doc 19 §3 and §4).
//!
//! A theme is a set of named tokens in layers. For one mode the layers apply in order, and a
//! later one wins:
//!
//! 1. `base`: tokens that do not change with the mode (type, space, radius, motion, layers).
//! 2. `light` or `dark`: the tokens of the mode (colors, shadows).
//! 3. `high-contrast`: an overlay for the `prefers-contrast: more` setting, per base mode.
//!
//! A theme file extends the built-in theme (`penoos-default`), so it only lists what it changes.
//! Unknown tokens are errors, color tokens must be opaque hex colors so they can be checked, and
//! every value must be safe to write into CSS.

use std::collections::BTreeMap;
use std::fmt;

use crate::contrast::{contrast_ratio, parse_hex};
use penoos_ui_toml::{TomlError, Value, parse as parse_toml};

/// One token layer: path to value, such as `color.accent` to `#2563eb`.
pub type Layer = BTreeMap<String, String>;

/// Light or dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    /// The light theme.
    Light,
    /// The dark theme.
    Dark,
}

impl Mode {
    /// `light` or `dark`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// A theme: a name and its layers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    /// The theme name.
    pub name: String,
    /// Mode-independent tokens.
    pub base: Layer,
    /// Light-mode tokens.
    pub light: Layer,
    /// Dark-mode tokens.
    pub dark: Layer,
    /// High-contrast overlay applied on top of the light theme.
    pub high_contrast_light: Layer,
    /// High-contrast overlay applied on top of the dark theme.
    pub high_contrast_dark: Layer,
}

/// What is wrong with a theme.
#[derive(Clone, Debug, PartialEq)]
pub enum ThemeError {
    /// The TOML is malformed.
    Syntax(TomlError),
    /// The file extends a theme this crate does not know.
    UnknownBase(String),
    /// A table is not one of the known theme tables.
    UnknownTable(String),
    /// A token is not in the schema.
    UnknownToken(String),
    /// A value is not safe to write into CSS.
    UnsafeValue {
        /// The token.
        token: String,
        /// The rejected value.
        value: String,
    },
    /// A color token is not an opaque hex color.
    BadColor {
        /// The token.
        token: String,
        /// The rejected value.
        value: String,
    },
    /// A text or control color pair is below its contrast minimum.
    Contrast(Vec<ContrastIssue>),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(e) => write!(f, "theme file: {e}"),
            Self::UnknownBase(name) => write!(f, "cannot extend unknown theme `{name}`"),
            Self::UnknownTable(table) => write!(f, "unknown theme table `{table}`"),
            Self::UnknownToken(token) => write!(f, "unknown token `{token}`"),
            Self::UnsafeValue { token, value } => {
                write!(f, "token `{token}` has an unsafe value `{value}`")
            }
            Self::BadColor { token, value } => {
                write!(
                    f,
                    "token `{token}` must be a hex color like #0b6e4f, found `{value}`"
                )
            }
            Self::Contrast(issues) => {
                write!(f, "{} contrast failure(s): ", issues.len())?;
                for (i, issue) in issues.iter().enumerate() {
                    if i > 0 {
                        f.write_str("; ")?;
                    }
                    write!(f, "{issue}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for ThemeError {}

/// A color pair below its minimum contrast.
#[derive(Clone, Debug, PartialEq)]
pub struct ContrastIssue {
    /// Where it applies, such as `dark` or `light + high-contrast`.
    pub context: String,
    /// The foreground token.
    pub foreground: &'static str,
    /// The background token.
    pub background: &'static str,
    /// The ratio found.
    pub ratio: f64,
    /// The ratio required.
    pub required: f64,
}

impl fmt::Display for ContrastIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} on {} is {:.2}:1, needs {:.1}:1",
            self.context, self.foreground, self.background, self.ratio, self.required
        )
    }
}

/// The pairs checked in every mode: foreground, background, and the WCAG minimum (4.5 for text,
/// 3 for large text and user interface components).
pub const CONTRAST_PAIRS: &[(&str, &str, f64)] = &[
    ("color.text.primary", "color.surface", 4.5),
    ("color.text.primary", "color.surface-raised", 4.5),
    ("color.text.secondary", "color.surface", 4.5),
    ("color.text.on-accent", "color.accent", 4.5),
    ("color.danger", "color.surface", 4.5),
    ("color.success", "color.surface", 4.5),
    ("color.warning", "color.surface", 4.5),
    ("color.focus-ring", "color.surface", 3.0),
    ("color.border", "color.surface", 3.0),
];

/// Safe values only: no statement breaks, blocks, comments, imports, or script URLs.
pub fn is_safe_css_value(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    !value.is_empty()
        && value.len() <= 200
        && !value.contains([';', '{', '}', '<', '>', '\\', '\n', '\r', '@'])
        && !value.chars().any(char::is_control)
        && !lower.contains("/*")
        && !lower.contains("url(")
        && !lower.contains("expression(")
        && !lower.contains("javascript:")
        && !lower.contains("!important")
}

impl Theme {
    /// The built-in theme `penoos-default`.
    pub fn builtin() -> Self {
        let mut theme = Self {
            name: "penoos-default".to_owned(),
            base: Layer::new(),
            light: Layer::new(),
            dark: Layer::new(),
            high_contrast_light: Layer::new(),
            high_contrast_dark: Layer::new(),
        };
        for (token, value) in BASE {
            theme.base.insert((*token).to_owned(), (*value).to_owned());
        }
        for (token, light, dark) in MODES {
            theme.light.insert((*token).to_owned(), (*light).to_owned());
            theme.dark.insert((*token).to_owned(), (*dark).to_owned());
        }
        for (token, light, dark) in HIGH_CONTRAST {
            theme
                .high_contrast_light
                .insert((*token).to_owned(), (*light).to_owned());
            theme
                .high_contrast_dark
                .insert((*token).to_owned(), (*dark).to_owned());
        }
        theme
    }

    /// Reads a theme file. The file extends `penoos-default`, so it lists only its changes.
    ///
    /// # Errors
    ///
    /// Returns a [`ThemeError`] for bad syntax, an unknown base, table or token, an unsafe value,
    /// or a bad color. Contrast is checked separately by [`Theme::check_contrast`].
    pub fn from_toml(source: &str) -> Result<Self, ThemeError> {
        let entries = parse_toml(source).map_err(ThemeError::Syntax)?;
        let mut theme = Self::builtin();
        let known = Self::builtin();

        // `extends` and `name` first, so layers always apply over the right base.
        for (path, value) in &entries {
            match (path.as_str(), value) {
                ("theme.name", Value::String(name)) => theme.name.clone_from(name),
                ("theme.extends", Value::String(base)) if base == "penoos-default" => {}
                ("theme.extends", Value::String(base)) => {
                    return Err(ThemeError::UnknownBase(base.clone()));
                }
                _ => {}
            }
        }
        for (path, value) in &entries {
            if matches!(path.as_str(), "theme.name" | "theme.extends") {
                continue;
            }
            let rest = path
                .strip_prefix("theme.")
                .ok_or_else(|| ThemeError::UnknownTable(path.clone()))?;
            let (layers, token): (Vec<&mut Layer>, &str) = match rest.split_once('.') {
                Some(("base", token)) => (vec![&mut theme.base], token),
                Some(("light", token)) => (vec![&mut theme.light], token),
                Some(("dark", token)) => (vec![&mut theme.dark], token),
                Some(("high-contrast", token)) => match token.split_once('.') {
                    Some(("light", token)) => (vec![&mut theme.high_contrast_light], token),
                    Some(("dark", token)) => (vec![&mut theme.high_contrast_dark], token),
                    // A token directly under `high-contrast` applies over both modes.
                    _ => {
                        let token = token.to_owned();
                        check_token(&known, &token, value)?;
                        theme
                            .high_contrast_light
                            .insert(token.clone(), value.render());
                        theme.high_contrast_dark.insert(token, value.render());
                        continue;
                    }
                },
                _ => return Err(ThemeError::UnknownTable(path.clone())),
            };
            check_token(&known, token, value)?;
            for layer in layers {
                layer.insert(token.to_owned(), value.render());
            }
        }
        Ok(theme)
    }

    /// The tokens in effect for `mode`, without the high-contrast overlay.
    pub fn resolve(&self, mode: Mode) -> Layer {
        let mut tokens = self.base.clone();
        let layer = match mode {
            Mode::Light => &self.light,
            Mode::Dark => &self.dark,
        };
        tokens.extend(layer.iter().map(|(k, v)| (k.clone(), v.clone())));
        tokens
    }

    /// The tokens in effect for `mode` with the high-contrast overlay applied.
    pub fn resolve_high_contrast(&self, mode: Mode) -> Layer {
        let mut tokens = self.resolve(mode);
        let overlay = match mode {
            Mode::Light => &self.high_contrast_light,
            Mode::Dark => &self.high_contrast_dark,
        };
        tokens.extend(overlay.iter().map(|(k, v)| (k.clone(), v.clone())));
        tokens
    }

    /// Checks every pair in [`CONTRAST_PAIRS`] for light, dark, and both high-contrast overlays.
    ///
    /// # Errors
    ///
    /// Returns [`ThemeError::Contrast`] with every failing pair.
    pub fn check_contrast(&self) -> Result<(), ThemeError> {
        let mut issues = Vec::new();
        for mode in [Mode::Light, Mode::Dark] {
            let contexts = [
                (mode.name().to_owned(), self.resolve(mode)),
                (
                    format!("{} + high-contrast", mode.name()),
                    self.resolve_high_contrast(mode),
                ),
            ];
            for (context, tokens) in contexts {
                for (foreground, background, required) in CONTRAST_PAIRS {
                    let (Some(fg), Some(bg)) = (
                        tokens.get(*foreground).and_then(|v| parse_hex(v)),
                        tokens.get(*background).and_then(|v| parse_hex(v)),
                    ) else {
                        continue;
                    };
                    let ratio = contrast_ratio(fg, bg);
                    if ratio < *required {
                        issues.push(ContrastIssue {
                            context: context.clone(),
                            foreground,
                            background,
                            ratio,
                            required: *required,
                        });
                    }
                }
            }
        }
        if issues.is_empty() {
            Ok(())
        } else {
            Err(ThemeError::Contrast(issues))
        }
    }
}

/// Checks one token against the built-in schema and the value rules.
fn check_token(known: &Theme, token: &str, value: &Value) -> Result<(), ThemeError> {
    let exists = known.base.contains_key(token)
        || known.light.contains_key(token)
        || known.dark.contains_key(token);
    if !exists {
        return Err(ThemeError::UnknownToken(token.to_owned()));
    }
    let text = value.render();
    if matches!(value, Value::Array(_)) || !is_safe_css_value(&text) {
        return Err(ThemeError::UnsafeValue {
            token: token.to_owned(),
            value: text,
        });
    }
    if token.starts_with("color.") {
        match parse_hex(&text) {
            Some(color) if color.a == 255 => {}
            _ => {
                return Err(ThemeError::BadColor {
                    token: token.to_owned(),
                    value: text,
                });
            }
        }
    }
    Ok(())
}

/// Tokens that do not change with the mode.
const BASE: &[(&str, &str)] = &[
    (
        "font.family.sans",
        "system-ui, -apple-system, \"Segoe UI\", Roboto, sans-serif",
    ),
    (
        "font.family.mono",
        "ui-monospace, \"SFMono-Regular\", Menlo, Consolas, monospace",
    ),
    ("font.size.body", "1rem"),
    ("font.size.small", "0.875rem"),
    ("font.size.heading", "1.5rem"),
    ("font.line-height.body", "1.5"),
    ("breakpoint.medium", "600px"),
    ("breakpoint.expanded", "840px"),
    ("space.1", "0.25rem"),
    ("space.2", "0.5rem"),
    ("space.3", "0.75rem"),
    ("space.4", "1rem"),
    ("space.6", "1.5rem"),
    ("space.8", "2rem"),
    ("size.control.height", "2.75rem"),
    ("radius.control", "0.5rem"),
    ("radius.card", "0.75rem"),
    ("border.width.default", "1px"),
    ("border.width.focus", "2px"),
    ("motion.duration.fast", "120ms"),
    ("motion.duration.normal", "240ms"),
    ("motion.easing.standard", "cubic-bezier(0.2, 0, 0, 1)"),
    ("z.popover", "1000"),
    ("z.modal", "1100"),
];

/// Tokens that change with the mode: name, light value, dark value.
const MODES: &[(&str, &str, &str)] = &[
    ("color.surface", "#ffffff", "#0f1412"),
    ("color.surface-raised", "#f3f4f6", "#1a211e"),
    ("color.text.primary", "#111827", "#f3f4f6"),
    ("color.text.secondary", "#4b5563", "#b8c0cc"),
    ("color.text.on-accent", "#ffffff", "#0b1220"),
    ("color.accent", "#2563eb", "#60a5fa"),
    ("color.focus-ring", "#1d4ed8", "#93c5fd"),
    ("color.border", "#6b7280", "#8b93a1"),
    ("color.danger", "#b91c1c", "#f87171"),
    ("color.success", "#15803d", "#4ade80"),
    ("color.warning", "#92400e", "#fbbf24"),
    (
        "shadow.popover",
        "0 4px 16px rgba(17, 24, 39, 0.18)",
        "0 4px 16px rgba(0, 0, 0, 0.6)",
    ),
    (
        "shadow.page",
        "0 2px 8px rgba(17, 24, 39, 0.12)",
        "0 2px 8px rgba(0, 0, 0, 0.5)",
    ),
];

/// High-contrast overlays: name, over light, over dark.
const HIGH_CONTRAST: &[(&str, &str, &str)] = &[
    ("color.surface", "#ffffff", "#000000"),
    ("color.surface-raised", "#ffffff", "#000000"),
    ("color.text.primary", "#000000", "#ffffff"),
    ("color.text.secondary", "#000000", "#ffffff"),
    ("color.text.on-accent", "#ffffff", "#000000"),
    ("color.accent", "#0000cc", "#ffff00"),
    ("color.focus-ring", "#0000cc", "#ffff00"),
    ("color.border", "#000000", "#ffffff"),
    ("color.danger", "#8b0000", "#ff9999"),
    ("color.success", "#006400", "#99ff99"),
    ("color.warning", "#5c3d00", "#ffd24d"),
];
