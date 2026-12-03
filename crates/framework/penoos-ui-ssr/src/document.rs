//! The HTML document around a rendered app: head, app root, serialized loader data, scripts.
//!
//! [`Document::parts`] returns the shell and the tail separately, so a server can send the shell
//! first and stream the rest. Every value is escaped or checked: the title and URLs are
//! escaped, URLs with a script scheme are refused, and data is embedded as JSON that cannot
//! close its `<script>` element.

use penoos_ui_json::{EncodeError, Value, to_json_string};

use crate::escape::{escape_attr, escape_json_for_script, escape_text, is_dangerous_url};

/// The id of the element that holds the rendered app.
pub const APP_ID: &str = "app";
/// The id of the script element that holds the serialized loader data.
pub const DATA_ID: &str = "penoos-data";

/// Why a document could not be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentError {
    /// A data value could not be encoded as JSON.
    Json(EncodeError),
    /// A data key is empty or has characters other than ASCII letters, digits, `-`, and `_`.
    BadDataKey(String),
    /// A language tag has characters other than ASCII letters, digits, and `-`.
    BadLang(String),
    /// A URL uses a script scheme.
    DangerousUrl(String),
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(e) => write!(f, "data cannot be encoded: {e}"),
            Self::BadDataKey(key) => write!(f, "`{key}` is not a valid data key"),
            Self::BadLang(lang) => write!(f, "`{lang}` is not a valid language tag"),
            Self::DangerousUrl(url) => write!(f, "`{url}` uses a script scheme"),
        }
    }
}

impl std::error::Error for DocumentError {}

/// Builds an HTML document around the rendered app.
#[derive(Clone, Debug)]
pub struct Document {
    lang: String,
    title: String,
    stylesheets: Vec<String>,
    scripts: Vec<String>,
    nonce: Option<String>,
    data: Vec<(String, Value)>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// A document with language `en`, no title, and no data.
    pub fn new() -> Self {
        Self {
            lang: "en".to_owned(),
            title: String::new(),
            stylesheets: Vec::new(),
            scripts: Vec::new(),
            nonce: None,
            data: Vec::new(),
        }
    }

    /// Sets the document language, such as `en` or `fa-IR`.
    #[must_use]
    pub fn lang(mut self, lang: &str) -> Self {
        self.lang = lang.to_owned();
        self
    }

    /// Sets the title.
    #[must_use]
    pub fn title(mut self, title: &str) -> Self {
        self.title = title.to_owned();
        self
    }

    /// Adds a stylesheet link.
    #[must_use]
    pub fn stylesheet(mut self, href: &str) -> Self {
        self.stylesheets.push(href.to_owned());
        self
    }

    /// Adds a module script, such as the wasm loader.
    #[must_use]
    pub fn module_script(mut self, src: &str) -> Self {
        self.scripts.push(src.to_owned());
        self
    }

    /// Sets the CSP nonce written on every script element.
    #[must_use]
    pub fn nonce(mut self, nonce: &str) -> Self {
        self.nonce = Some(nonce.to_owned());
        self
    }

    /// Adds loader data under `key`. The browser reads it back instead of fetching again.
    #[must_use]
    pub fn data(mut self, key: &str, value: Value) -> Self {
        self.data.push((key.to_owned(), value));
        self
    }

    /// The part up to and including the opening of the app element, and the part after the app.
    ///
    /// # Errors
    ///
    /// Returns a [`DocumentError`] for a bad language, URL, data key, or unencodable data.
    pub fn parts(&self) -> Result<(String, String), DocumentError> {
        if self.lang.is_empty()
            || !self
                .lang
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(DocumentError::BadLang(self.lang.clone()));
        }
        for url in self.stylesheets.iter().chain(&self.scripts) {
            if is_dangerous_url(url) {
                return Err(DocumentError::DangerousUrl(url.clone()));
            }
        }
        let nonce = self
            .nonce
            .as_ref()
            .map(|n| format!(" nonce=\"{}\"", escape_attr(n)))
            .unwrap_or_default();

        let mut head = format!(
            "<!DOCTYPE html><html lang=\"{}\"><head><meta charset=\"utf-8\">\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
             <title>{}</title>",
            escape_attr(&self.lang),
            escape_text(&self.title)
        );
        for href in &self.stylesheets {
            head.push_str(&format!(
                "<link rel=\"stylesheet\" href=\"{}\">",
                escape_attr(href)
            ));
        }
        head.push_str(&format!("</head><body><div id=\"{APP_ID}\">"));

        let mut tail = String::from("</div>");
        if !self.data.is_empty() {
            tail.push_str(&format!(
                "<script type=\"application/json\" id=\"{DATA_ID}\"{nonce}>{}</script>",
                self.data_json()?
            ));
        }
        for src in &self.scripts {
            tail.push_str(&format!(
                "<script type=\"module\" src=\"{}\"{nonce}></script>",
                escape_attr(src)
            ));
        }
        tail.push_str("</body></html>");
        Ok((head, tail))
    }

    /// The whole document with `app_html` inside the app element.
    ///
    /// # Errors
    ///
    /// As [`Document::parts`].
    pub fn render(&self, app_html: &str) -> Result<String, DocumentError> {
        let (head, tail) = self.parts()?;
        Ok(format!("{head}{app_html}{tail}"))
    }

    fn data_json(&self) -> Result<String, DocumentError> {
        let mut members = Vec::new();
        for (key, value) in &self.data {
            let valid = !key.is_empty()
                && key
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
            if !valid {
                return Err(DocumentError::BadDataKey(key.clone()));
            }
            let json = to_json_string(value).map_err(DocumentError::Json)?;
            members.push(format!("\"{key}\":{json}"));
        }
        Ok(escape_json_for_script(&format!(
            "{{{}}}",
            members.join(",")
        )))
    }
}
