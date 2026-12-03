//! The web app manifest (`manifest.webmanifest`), validated.
//!
//! The manifest is read by the browser to install the app, so a wrong value fails quietly there.
//! [`Manifest::to_json`] checks everything it can first: colors are hex, `start_url` and icons are
//! relative paths inside the scope, sizes look like `192x192`, and the icons an installable app
//! needs (192 and 512 pixels) are present.

use std::fmt;

use penoos_ui_json::{Value, to_json_string};

/// How the installed app is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Display {
    /// Without browser chrome. The usual choice.
    #[default]
    Standalone,
    /// Full screen.
    Fullscreen,
    /// A standalone window with a small browser bar.
    MinimalUi,
    /// A normal browser tab.
    Browser,
}

impl Display {
    fn as_str(self) -> &'static str {
        match self {
            Self::Standalone => "standalone",
            Self::Fullscreen => "fullscreen",
            Self::MinimalUi => "minimal-ui",
            Self::Browser => "browser",
        }
    }
}

/// What an icon is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Purpose {
    /// Any use.
    #[default]
    Any,
    /// Adaptive icons that the OS crops to a shape.
    Maskable,
    /// A single-color icon.
    Monochrome,
}

impl Purpose {
    fn as_str(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Maskable => "maskable",
            Self::Monochrome => "monochrome",
        }
    }
}

/// An app icon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Icon {
    /// The path, relative to the manifest.
    pub src: String,
    /// The size, such as `192x192`.
    pub sizes: String,
    /// The media type, such as `image/png`.
    pub media_type: String,
    /// What it is for.
    pub purpose: Purpose,
}

impl Icon {
    /// A PNG icon of `size` by `size` pixels.
    pub fn png(src: &str, size: u32) -> Self {
        Self {
            src: src.to_owned(),
            sizes: format!("{size}x{size}"),
            media_type: "image/png".to_owned(),
            purpose: Purpose::Any,
        }
    }

    /// Marks the icon as maskable.
    #[must_use]
    pub fn maskable(mut self) -> Self {
        self.purpose = Purpose::Maskable;
        self
    }
}

/// The manifest of an app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// The full name.
    pub name: String,
    /// A short name for small spaces. Defaults to `name`.
    pub short_name: Option<String>,
    /// A one-sentence description.
    pub description: Option<String>,
    /// The page the app opens, relative to the manifest.
    pub start_url: String,
    /// The part of the site the app controls.
    pub scope: String,
    /// How the app is shown.
    pub display: Display,
    /// The color of the title bar, as a hex color.
    pub theme_color: String,
    /// The color of the splash screen, as a hex color.
    pub background_color: String,
    /// The language of the manifest.
    pub lang: Option<String>,
    /// The icons.
    pub icons: Vec<Icon>,
}

/// What is wrong with a manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestError(pub Vec<String>);

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid manifest: {}", self.0.join("; "))
    }
}

impl std::error::Error for ManifestError {}

fn is_hex_color(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|d| matches!(d.len(), 3 | 6) && d.chars().all(|c| c.is_ascii_hexdigit()))
}

/// A relative path with no scheme, no `..`, and no backslash.
fn is_relative_path(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with('/')
        && !text.contains('\\')
        && !text.contains("://")
        && !text.contains(':')
        && !text.split('/').any(|part| part == "..")
}

fn is_size(text: &str) -> bool {
    text.split_once('x').is_some_and(|(w, h)| {
        !w.is_empty()
            && !h.is_empty()
            && w.chars().all(|c| c.is_ascii_digit())
            && h.chars().all(|c| c.is_ascii_digit())
            && !w.starts_with('0')
            && !h.starts_with('0')
    })
}

impl Manifest {
    /// A manifest for `name` that opens `./` and uses the standalone display.
    pub fn new(name: &str, theme_color: &str, background_color: &str) -> Self {
        Self {
            name: name.to_owned(),
            short_name: None,
            description: None,
            start_url: "./".to_owned(),
            scope: "./".to_owned(),
            display: Display::default(),
            theme_color: theme_color.to_owned(),
            background_color: background_color.to_owned(),
            lang: None,
            icons: Vec::new(),
        }
    }

    /// Adds an icon.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icons.push(icon);
        self
    }

    /// Lists every problem.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.name.trim().is_empty() || self.name.len() > 45 {
            problems.push("`name` must be 1 to 45 characters".to_owned());
        }
        if self
            .short_name
            .as_deref()
            .is_some_and(|s| s.trim().is_empty() || s.len() > 12)
        {
            problems.push("`short_name` must be 1 to 12 characters".to_owned());
        }
        for (field, value) in [
            ("theme_color", &self.theme_color),
            ("background_color", &self.background_color),
        ] {
            if !is_hex_color(value) {
                problems.push(format!(
                    "`{field}` must be a hex color like #0b6e4f, found `{value}`"
                ));
            }
        }
        for (field, value) in [("start_url", &self.start_url), ("scope", &self.scope)] {
            if value != "./" && !is_relative_path(value) {
                problems.push(format!(
                    "`{field}` must be a relative path inside the app, found `{value}`"
                ));
            }
        }
        for icon in &self.icons {
            if !is_relative_path(&icon.src) {
                problems.push(format!("icon `{}` must be a relative path", icon.src));
            }
            if !is_size(&icon.sizes) {
                problems.push(format!(
                    "icon `{}` has a bad size `{}`",
                    icon.src, icon.sizes
                ));
            }
            if !icon.media_type.starts_with("image/") {
                problems.push(format!(
                    "icon `{}` has a bad media type `{}`",
                    icon.src, icon.media_type
                ));
            }
        }
        for needed in ["192x192", "512x512"] {
            if !self.icons.iter().any(|i| i.sizes == needed) {
                problems.push(format!("an installable app needs a {needed} icon"));
            }
        }
        problems
    }

    /// The manifest as JSON.
    ///
    /// # Errors
    ///
    /// Returns a [`ManifestError`] listing every problem found.
    pub fn to_json(&self) -> Result<String, ManifestError> {
        let problems = self.problems();
        if !problems.is_empty() {
            return Err(ManifestError(problems));
        }
        let text = |s: &str| Value::String(s.to_owned());
        let mut members = vec![
            ("name", text(&self.name)),
            (
                "short_name",
                text(self.short_name.as_deref().unwrap_or(&self.name)),
            ),
            ("start_url", text(&self.start_url)),
            ("scope", text(&self.scope)),
            ("display", text(self.display.as_str())),
            ("theme_color", text(&self.theme_color)),
            ("background_color", text(&self.background_color)),
        ];
        if let Some(description) = &self.description {
            members.push(("description", text(description)));
        }
        if let Some(lang) = &self.lang {
            members.push(("lang", text(lang)));
        }
        members.push((
            "icons",
            Value::Array(
                self.icons
                    .iter()
                    .map(|i| {
                        Value::object([
                            ("src", text(&i.src)),
                            ("sizes", text(&i.sizes)),
                            ("type", text(&i.media_type)),
                            ("purpose", text(i.purpose.as_str())),
                        ])
                    })
                    .collect(),
            ),
        ));
        Ok(to_json_string(&Value::object(members)).expect("strings always encode"))
    }
}
