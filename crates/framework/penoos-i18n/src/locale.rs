//! Locale tags, fallback chains, direction, and resolution from the places a locale can come from.

/// Left-to-right or right-to-left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Left to right.
    Ltr,
    /// Right to left.
    Rtl,
}

impl Direction {
    /// The value of the HTML `dir` attribute.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}

const RTL: &[&str] = &["ar", "fa", "he", "ur", "ps", "sd", "ug", "yi", "dv", "ckb"];

/// The writing direction of a locale.
pub fn direction(tag: &str) -> Direction {
    if RTL.contains(&crate::plural::language(tag).as_str()) {
        Direction::Rtl
    } else {
        Direction::Ltr
    }
}

/// Normalizes a locale tag: `fa_ir` becomes `fa-IR`, `EN-us` becomes `en-US`. Returns `None` for
/// text that is not a plausible tag (wrong characters, empty parts, or over 35 characters).
pub fn normalize(tag: &str) -> Option<String> {
    let tag = tag.trim();
    if tag.is_empty() || tag.len() > 35 {
        return None;
    }
    let mut parts = Vec::new();
    for (i, part) in tag.split(['-', '_']).enumerate() {
        if part.is_empty() || part.len() > 8 || !part.chars().all(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        parts.push(match (i, part.len()) {
            (0, _) => part.to_ascii_lowercase(),
            (_, 2) if part.chars().all(|c| c.is_ascii_alphabetic()) => part.to_ascii_uppercase(),
            (_, 4) if part.chars().all(|c| c.is_ascii_alphabetic()) => {
                let mut chars = part.chars();
                let first = chars
                    .next()
                    .map(|c| c.to_ascii_uppercase())
                    .unwrap_or_default();
                format!("{first}{}", chars.as_str().to_ascii_lowercase())
            }
            _ => part.to_ascii_lowercase(),
        });
    }
    if !parts[0].chars().all(|c| c.is_ascii_alphabetic()) || !(2..=3).contains(&parts[0].len()) {
        return None;
    }
    Some(parts.join("-"))
}

/// The locales to try, most specific first: `fa-IR` gives `fa-IR`, `fa`, then `default`.
pub fn fallback_chain(tag: &str, default: &str) -> Vec<String> {
    let mut chain = Vec::new();
    let mut current = tag.to_owned();
    loop {
        if !chain.contains(&current) {
            chain.push(current.clone());
        }
        match current.rfind('-') {
            Some(i) => current.truncate(i),
            None => break,
        }
    }
    if !chain.iter().any(|c| c == default) {
        chain.push(default.to_owned());
    }
    chain
}

/// Reads an `Accept-Language` header into tags, best first.
///
/// Entries with `q=0` and `*` are dropped, entries are ordered by `q` and then by position, and
/// at most 20 are kept from a header of at most 1024 bytes, so a hostile header stays cheap.
pub fn parse_accept_language(header: &str) -> Vec<String> {
    if header.len() > 1024 {
        return Vec::new();
    }
    let mut entries: Vec<(f64, usize, String)> = Vec::new();
    for (position, item) in header.split(',').take(20).enumerate() {
        let mut parts = item.split(';');
        let Some(tag) = parts.next().map(str::trim) else {
            continue;
        };
        if tag == "*" {
            continue;
        }
        let q = parts
            .find_map(|p| p.trim().strip_prefix("q="))
            .map_or(Some(1.0), |v| v.trim().parse::<f64>().ok());
        let Some(q) = q.filter(|q| (0.0..=1.0).contains(q) && *q > 0.0) else {
            continue;
        };
        if let Some(tag) = normalize(tag) {
            entries.push((q, position, tag));
        }
    }
    entries.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.cmp(&b.1))
    });
    entries.into_iter().map(|(_, _, tag)| tag).collect()
}

/// Where a locale can come from, in the order of doc 22 §4.2. Every field is optional.
#[derive(Clone, Debug, Default)]
pub struct Sources<'a> {
    /// The user's saved choice.
    pub user: Option<&'a str>,
    /// A locale segment in the URL.
    pub url: Option<&'a str>,
    /// The locale cookie, read during SSR.
    pub cookie: Option<&'a str>,
    /// The `Accept-Language` header, on the server.
    pub accept_language: Option<&'a str>,
    /// `navigator.languages`, on the client.
    pub navigator: &'a [&'a str],
}

/// Picks the locale to use: the first source that names a supported locale wins, and
/// `default` is the answer when none does.
///
/// A source matches a supported locale exactly or by language (`en-US` matches `en`). The result
/// is always one of `supported`, so no untrusted text becomes the active locale.
pub fn resolve(sources: &Sources<'_>, supported: &[&str], default: &str) -> String {
    let pick = |tag: &str| -> Option<String> {
        let tag = normalize(tag)?;
        fallback_chain(&tag, "")
            .into_iter()
            .find_map(|candidate| {
                supported
                    .iter()
                    .find(|s| normalize(s).as_deref() == Some(&candidate))
            })
            .map(|s| (*s).to_owned())
    };
    let header: Vec<String> = sources
        .accept_language
        .map(parse_accept_language)
        .unwrap_or_default();
    let candidates = [sources.user, sources.url, sources.cookie]
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .chain(header)
        .chain(sources.navigator.iter().map(|s| (*s).to_owned()));
    candidates
        .filter_map(|tag| pick(&tag))
        .next()
        .unwrap_or_else(|| default.to_owned())
}
