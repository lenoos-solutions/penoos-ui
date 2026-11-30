//! URL locations: a path, a query, and a hash, with percent decoding and encoding.
//!
//! Paths are split into segments before decoding, so `%2F` stays inside one segment and is
//! never read as a path separator.

use std::fmt;

/// The decoded query parameters of a location, in order of appearance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pairs: Vec<(String, String)>,
}

impl Query {
    /// Returns the first value for `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Returns every value for `key`, in order.
    pub fn get_all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> {
        self.pairs
            .iter()
            .filter(move |(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Iterates over every key and value in order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Returns true when there are no parameters.
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    fn parse(raw: &str) -> Self {
        let pairs = raw
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| {
                let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                (decode_query_part(key), decode_query_part(value))
            })
            .collect();
        Self { pairs }
    }
}

impl<'a> FromIterator<(&'a str, &'a str)> for Query {
    fn from_iter<I: IntoIterator<Item = (&'a str, &'a str)>>(iter: I) -> Self {
        Self {
            pairs: iter
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
        }
    }
}

/// A parsed URL location. The path is always absolute and has no trailing slash, except `/`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Location {
    path: String,
    query: Query,
    hash: String,
}

impl Location {
    /// Parses `input` as a path with an optional `?query` and `#hash`.
    ///
    /// A missing leading slash is added, empty segments are dropped, and a trailing slash is
    /// removed. Percent escapes in the path stay as written, and are decoded per segment when
    /// the path is matched. Escapes that are not valid UTF-8 are kept literally.
    pub fn parse(input: &str) -> Self {
        let (rest, hash) = input.split_once('#').unwrap_or((input, ""));
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let mut normalized = String::from("/");
        normalized.push_str(
            &path
                .split('/')
                .filter(|segment| !segment.is_empty())
                .collect::<Vec<_>>()
                .join("/"),
        );
        Self {
            path: normalized,
            query: Query::parse(query),
            hash: decode(hash).unwrap_or_else(|| hash.to_owned()),
        }
    }

    /// The normalized path, still percent-encoded.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The decoded query parameters.
    pub fn query(&self) -> &Query {
        &self.query
    }

    /// The decoded hash, without the `#`.
    pub fn hash(&self) -> &str {
        &self.hash
    }

    /// The decoded path segments. A segment that contained `%2F` keeps the `/` inside it.
    pub fn segments(&self) -> Vec<String> {
        self.path
            .split('/')
            .filter(|segment| !segment.is_empty())
            .map(|segment| decode(segment).unwrap_or_else(|| segment.to_owned()))
            .collect()
    }
}

impl fmt::Display for Location {
    /// Writes `path?query#hash` with the query and hash encoded again.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path)?;
        let mut first = true;
        for (key, value) in self.query.iter() {
            f.write_str(if first { "?" } else { "&" })?;
            first = false;
            write!(f, "{}={}", encode(key), encode(value))?;
        }
        if !self.hash.is_empty() {
            write!(f, "#{}", encode(&self.hash))?;
        }
        Ok(())
    }
}

/// Decodes percent escapes. Returns `None` for a bad escape or when the bytes are not UTF-8.
pub fn decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = hex(*bytes.get(i + 1)?)?;
            let lo = hex(*bytes.get(i + 2)?)?;
            out.push(hi << 4 | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// A query part also reads `+` as a space.
fn decode_query_part(part: &str) -> String {
    let spaced = part.replace('+', " ");
    decode(&spaced).unwrap_or(spaced)
}

/// Percent-encodes everything except the unreserved characters `A-Z a-z 0-9 - . _ ~`.
///
/// Use it for one path segment, a query key or value, or a hash. `/` is encoded, so a value
/// can never add a path segment.
pub fn encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
