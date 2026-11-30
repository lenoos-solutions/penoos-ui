//! Static site generation (doc 06 §4).
//!
//! [`Site`] lists the pages to build: every static route of a route table, plus the parameter
//! sets given for dynamic routes. Your render function turns each page into HTML, and
//! [`Site::build`] wraps it in a document and returns the files: `index.html` per route, a
//! `404.html`, and a `sitemap.xml`. [`Output::write_to`] writes them to a folder.
//!
//! - A page with `hydrate: false` ships no script at all, so the site has no wasm. Hydration is
//!   chosen per page.
//! - Output paths are built from route segments and checked: a segment that is empty, starts
//!   with a dot, or contains a path separator is refused, so a parameter value cannot write
//!   outside the output folder.
//! - The sitemap is XML-escaped, and a page can opt out of it.
//! - Two pages must not map to the same file.
//!
//! Incremental regeneration is not part of 1.0: a build always renders every page.

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Component, Path, PathBuf};

use penoos_router::{Location, RouteTable};
use penoos_ssr::Document;

/// What your render function returns for one page.
#[derive(Clone, Debug)]
pub struct Page {
    /// The document title.
    pub title: String,
    /// The HTML of the app, from `penoos_ssr::render_to_string`.
    pub html: String,
    /// Whether the page loads the client bundle. `false` ships no script.
    pub hydrate: bool,
    /// Whether the page is listed in the sitemap.
    pub in_sitemap: bool,
}

impl Page {
    /// A page with a title and HTML. It does not hydrate and is listed in the sitemap.
    pub fn new(title: &str, html: &str) -> Self {
        Self {
            title: title.to_owned(),
            html: html.to_owned(),
            hydrate: false,
            in_sitemap: true,
        }
    }

    /// Loads the client bundle on this page.
    #[must_use]
    pub fn hydrate(mut self) -> Self {
        self.hydrate = true;
        self
    }

    /// Leaves this page out of the sitemap.
    #[must_use]
    pub fn hidden(mut self) -> Self {
        self.in_sitemap = false;
        self
    }
}

/// Why a build failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SsgError {
    /// A dynamic route name was not found, or its URL could not be built.
    Url(String),
    /// A path segment is not safe to use as a folder name.
    UnsafePath(String),
    /// Two pages map to the same file.
    Duplicate(String),
    /// The document could not be written (a bad language tag or script URL).
    Document(String),
    /// The render function refused a page.
    Render(String),
    /// A file could not be written.
    Io(String),
}

impl fmt::Display for SsgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Url(m) => write!(f, "cannot build a URL: {m}"),
            Self::UnsafePath(p) => write!(f, "`{p}` is not a safe output path"),
            Self::Duplicate(p) => write!(f, "two pages write `{p}`"),
            Self::Document(m) => write!(f, "cannot write the document: {m}"),
            Self::Render(m) => write!(f, "cannot render: {m}"),
            Self::Io(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for SsgError {}

/// One generated file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputFile {
    /// The path relative to the output folder, with `/` separators.
    pub path: String,
    /// The text of the file.
    pub content: String,
}

/// The files of a build.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// Files in a stable order.
    pub files: Vec<OutputFile>,
}

impl Output {
    /// The file at `path`.
    pub fn get(&self, path: &str) -> Option<&OutputFile> {
        self.files.iter().find(|f| f.path == path)
    }

    /// Writes every file under `root`, creating folders. It checks again that each target stays
    /// inside `root`.
    ///
    /// # Errors
    ///
    /// Returns [`SsgError::UnsafePath`] for a path that would leave `root` and [`SsgError::Io`]
    /// when a file cannot be written.
    pub fn write_to(&self, root: &Path) -> Result<usize, SsgError> {
        for file in &self.files {
            let relative = Path::new(&file.path);
            let safe = relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)));
            if !safe {
                return Err(SsgError::UnsafePath(file.path.clone()));
            }
            let target: PathBuf = root.join(relative);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| SsgError::Io(format!("{}: {e}", parent.display())))?;
            }
            std::fs::write(&target, &file.content)
                .map_err(|e| SsgError::Io(format!("{}: {e}", target.display())))?;
        }
        Ok(self.files.len())
    }
}

/// The parameters of one page of a dynamic route.
pub type Params = Vec<(String, String)>;

/// Everything needed to generate a site.
pub struct Site<'a, M: Clone> {
    table: &'a RouteTable<M>,
    base_url: String,
    lang: String,
    stylesheets: Vec<String>,
    script: Option<String>,
    dynamic: Vec<(String, Vec<Params>)>,
}

impl<'a, M: Clone> Site<'a, M> {
    /// A site over `table`. `base_url` is the public address, such as `https://example.com`, and
    /// is used only for the sitemap.
    pub fn new(table: &'a RouteTable<M>, base_url: &str) -> Self {
        Self {
            table,
            base_url: base_url.trim_end_matches('/').to_owned(),
            lang: "en".to_owned(),
            stylesheets: Vec::new(),
            script: None,
            dynamic: Vec::new(),
        }
    }

    /// Sets the document language.
    #[must_use]
    pub fn lang(mut self, lang: &str) -> Self {
        self.lang = lang.to_owned();
        self
    }

    /// Adds a stylesheet to every page.
    #[must_use]
    pub fn stylesheet(mut self, href: &str) -> Self {
        self.stylesheets.push(href.to_owned());
        self
    }

    /// Sets the client script that pages with `hydrate` load.
    #[must_use]
    pub fn script(mut self, src: &str) -> Self {
        self.script = Some(src.to_owned());
        self
    }

    /// Lists the pages of the dynamic route `name`, one parameter set per page. This is the
    /// `paths()` function of doc 06 §4.
    #[must_use]
    pub fn paths(mut self, name: &str, pages: Vec<Params>) -> Self {
        self.dynamic.push((name.to_owned(), pages));
        self
    }

    /// The URL paths that will be rendered: the static routes of the table, then the dynamic ones.
    ///
    /// # Errors
    ///
    /// Returns [`SsgError::Url`] when a dynamic route is unknown or a parameter set does not
    /// build a URL.
    pub fn urls(&self) -> Result<Vec<String>, SsgError> {
        let mut urls: Vec<String> = self
            .table
            .routes()
            .into_iter()
            .filter(|r| r.is_static)
            .map(|r| r.path)
            .collect();
        for (name, pages) in &self.dynamic {
            for params in pages {
                let pairs: Vec<(&str, &str)> = params
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                let url = self
                    .table
                    .url_for(name, &pairs)
                    .map_err(|e| SsgError::Url(format!("{name}: {e}")))?;
                urls.push(url);
            }
        }
        Ok(urls)
    }

    /// Renders every page with `render` and returns the files. `not_found` renders `404.html`.
    ///
    /// # Errors
    ///
    /// Returns an [`SsgError`] for an unsafe or duplicate output path, a bad document, or when
    /// `render` fails.
    pub fn build(
        &self,
        render: impl Fn(&Location) -> Result<Page, String>,
        not_found: impl Fn() -> Page,
    ) -> Result<Output, SsgError> {
        let mut output = Output::default();
        let mut seen = BTreeSet::new();
        let mut listed: Vec<String> = Vec::new();

        let mut push = |output: &mut Output, path: String, content: String| {
            if !seen.insert(path.clone()) {
                return Err(SsgError::Duplicate(path));
            }
            output.files.push(OutputFile { path, content });
            Ok(())
        };

        for url in self.urls()? {
            let location = Location::parse(&url);
            let page = render(&location).map_err(SsgError::Render)?;
            let path = output_path(&location)?;
            let html = self.document(&page)?;
            push(&mut output, path, html)?;
            if page.in_sitemap {
                listed.push(location.path().to_owned());
            }
        }
        let missing = not_found();
        let html = self.document(&missing)?;
        push(&mut output, "404.html".to_owned(), html)?;
        push(&mut output, "sitemap.xml".to_owned(), self.sitemap(&listed))?;
        Ok(output)
    }

    fn document(&self, page: &Page) -> Result<String, SsgError> {
        let mut document = Document::new().lang(&self.lang).title(&page.title);
        for href in &self.stylesheets {
            document = document.stylesheet(href);
        }
        if page.hydrate {
            if let Some(src) = &self.script {
                document = document.module_script(src);
            }
        }
        document
            .render(&page.html)
            .map_err(|e| SsgError::Document(e.to_string()))
    }

    fn sitemap(&self, paths: &[String]) -> String {
        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
        );
        for path in paths {
            let loc = xml_escape(&format!("{}{}", self.base_url, path));
            xml.push_str(&format!("  <url><loc>{loc}</loc></url>\n"));
        }
        xml.push_str("</urlset>\n");
        xml
    }
}

/// The file a page is written to: `/` is `index.html`, and `/a/b` is `a/b/index.html`.
///
/// # Errors
///
/// Returns [`SsgError::UnsafePath`] when a decoded segment could escape the output folder.
pub fn output_path(location: &Location) -> Result<String, SsgError> {
    let segments = location.segments();
    for segment in &segments {
        let bad = segment.is_empty()
            || segment.starts_with('.')
            || segment.contains(['/', '\\', '\0', ':'])
            || segment.chars().any(char::is_control);
        if bad {
            return Err(SsgError::UnsafePath(location.path().to_owned()));
        }
    }
    Ok(if segments.is_empty() {
        "index.html".to_owned()
    } else {
        format!("{}/index.html", segments.join("/"))
    })
}

/// Escapes text for XML: `&`, `<`, `>`, `"`, and `'`.
pub fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// A cache-busting file name: `app.js` with these bytes becomes `app.<hash>.js`. The hash is
/// FNV-1a over the content, which is enough to tell two versions apart and is not for security.
pub fn hashed_name(name: &str, bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    let short = format!("{hash:016x}");
    match name.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}.{}.{ext}", &short[..8]),
        None => format!("{name}.{}", &short[..8]),
    }
}
