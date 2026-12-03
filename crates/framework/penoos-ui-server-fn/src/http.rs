//! HTTP/1.1 requests and responses, and a strict parser with hard limits.
//!
//! The parser accepts only what the adapter needs: a request line, headers, and a body with a
//! `Content-Length`. It refuses `Transfer-Encoding` (request smuggling), duplicate or
//! conflicting `Content-Length`, bare line feeds, control characters in header values, and
//! anything over the configured limits.

use std::fmt;
use std::io::{self, Read, Write};

/// Limits applied while reading a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most bytes allowed for the request line and headers together.
    pub max_header_bytes: usize,
    /// The most bytes allowed in the body.
    pub max_body_bytes: usize,
    /// The most headers allowed.
    pub max_headers: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_header_bytes: 16 * 1024,
            max_body_bytes: 1024 * 1024,
            max_headers: 64,
        }
    }
}

/// Why a request was refused. Each maps to a status code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The connection closed before a full request arrived.
    Incomplete,
    /// The request is malformed. The message is for logs, not for the client.
    Malformed(&'static str),
    /// The headers are larger than the limit.
    HeadersTooLarge,
    /// The body is larger than the limit.
    BodyTooLarge,
    /// The request uses a feature that is not supported, such as chunked bodies.
    Unsupported(&'static str),
    /// Reading failed or timed out.
    Io(io::ErrorKind),
}

impl ParseError {
    /// The status code to answer with.
    pub fn status(&self) -> u16 {
        match self {
            Self::Incomplete | Self::Malformed(_) => 400,
            Self::HeadersTooLarge => 431,
            Self::BodyTooLarge => 413,
            Self::Unsupported(_) => 501,
            Self::Io(io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) => 408,
            Self::Io(_) => 400,
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incomplete => f.write_str("the request ended early"),
            Self::Malformed(why) => write!(f, "malformed request: {why}"),
            Self::HeadersTooLarge => f.write_str("headers are too large"),
            Self::BodyTooLarge => f.write_str("the body is too large"),
            Self::Unsupported(what) => write!(f, "unsupported: {what}"),
            Self::Io(kind) => write!(f, "read failed: {kind}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// A parsed request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The method, upper case, such as `GET`.
    pub method: String,
    /// The path without the query, still percent-encoded.
    pub path: String,
    /// The query string without `?`, still percent-encoded.
    pub query: String,
    /// Headers with lower-case names, in order.
    pub headers: Vec<(String, String)>,
    /// The body.
    pub body: Vec<u8>,
}

impl Request {
    /// A request without headers or a body, for tests and in-process calls.
    pub fn new(method: &str, target: &str) -> Self {
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        Self {
            method: method.to_ascii_uppercase(),
            path: path.to_owned(),
            query: query.to_owned(),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    /// Adds a header. The name is lower-cased.
    #[must_use]
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers
            .push((name.to_ascii_lowercase(), value.to_owned()));
        self
    }

    /// Sets the body.
    #[must_use]
    pub fn body(mut self, body: &[u8]) -> Self {
        self.body = body.to_vec();
        self
    }

    /// The first value of a header, by case-insensitive name.
    pub fn get(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// A response to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    /// The status code.
    pub status: u16,
    /// Headers in order.
    pub headers: Vec<(String, String)>,
    /// The body.
    pub body: Vec<u8>,
}

/// The reason phrase for a status code.
pub fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        422 => "Unprocessable Entity",
        431 => "Request Header Fields Too Large",
        501 => "Not Implemented",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    }
}

impl Response {
    /// A response with a body and a content type.
    pub fn new(status: u16, content_type: &str, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            headers: vec![("content-type".to_owned(), content_type.to_owned())],
            body: body.into(),
        }
    }

    /// An HTML response.
    pub fn html(status: u16, body: &str) -> Self {
        Self::new(status, "text/html; charset=utf-8", body)
    }

    /// A plain text response.
    pub fn text(status: u16, body: &str) -> Self {
        Self::new(status, "text/plain; charset=utf-8", body)
    }

    /// A JSON response with caching turned off.
    pub fn json(status: u16, json: &str) -> Self {
        Self::new(status, "application/json", json).with_header("cache-control", "no-store")
    }

    /// Adds a header. The name is lower-cased.
    #[must_use]
    pub fn with_header(mut self, name: &str, value: &str) -> Self {
        self.headers
            .push((name.to_ascii_lowercase(), value.to_owned()));
        self
    }

    /// The first value of a header, by case-insensitive name.
    pub fn get(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }

    /// Writes the response. It always closes the connection and adds the baseline security
    /// headers unless the handler set them.
    ///
    /// # Errors
    ///
    /// Returns the I/O error from the writer.
    pub fn write_to(&self, out: &mut impl Write) -> io::Result<()> {
        let mut head = format!("HTTP/1.1 {} {}\r\n", self.status, reason(self.status));
        let mut seen = Vec::new();
        for (name, value) in &self.headers {
            // A header value with a line break would split the response.
            if name.contains(['\r', '\n', ':']) || value.contains(['\r', '\n']) {
                continue;
            }
            head.push_str(&format!("{name}: {value}\r\n"));
            seen.push(name.as_str());
        }
        for (name, value) in [
            ("x-content-type-options", "nosniff"),
            ("referrer-policy", "same-origin"),
            ("x-frame-options", "DENY"),
        ] {
            if !seen.contains(&name) {
                head.push_str(&format!("{name}: {value}\r\n"));
            }
        }
        head.push_str(&format!(
            "content-length: {}\r\nconnection: close\r\n\r\n",
            self.body.len()
        ));
        out.write_all(head.as_bytes())?;
        out.write_all(&self.body)?;
        out.flush()
    }
}

/// Reads one request from `reader` within `limits`.
///
/// # Errors
///
/// Returns a [`ParseError`] for a malformed, oversized, unsupported, or incomplete request.
pub fn read_request(reader: &mut impl Read, limits: &Limits) -> Result<Request, ParseError> {
    let mut buffer: Vec<u8> = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    let head_end = loop {
        if let Some(end) = find_head_end(&buffer) {
            break end;
        }
        if buffer.len() > limits.max_header_bytes {
            return Err(ParseError::HeadersTooLarge);
        }
        let read = reader
            .read(&mut chunk)
            .map_err(|e| ParseError::Io(e.kind()))?;
        if read == 0 {
            return Err(ParseError::Incomplete);
        }
        buffer.extend_from_slice(&chunk[..read]);
    };
    if head_end > limits.max_header_bytes {
        return Err(ParseError::HeadersTooLarge);
    }
    let head = std::str::from_utf8(&buffer[..head_end])
        .map_err(|_| ParseError::Malformed("headers are not UTF-8"))?;
    let without_breaks = head.replace("\r\n", "");
    if without_breaks.contains(['\r', '\n']) {
        return Err(ParseError::Malformed("bare line break"));
    }
    let mut lines = head.split("\r\n");
    let request_line = lines.next().unwrap_or_default();
    let mut parts = request_line.split(' ');
    let (method, target, version) = (parts.next(), parts.next(), parts.next());
    let (Some(method), Some(target), Some(version), None) = (method, target, version, parts.next())
    else {
        return Err(ParseError::Malformed("bad request line"));
    };
    if version != "HTTP/1.1" && version != "HTTP/1.0" {
        return Err(ParseError::Malformed("unsupported HTTP version"));
    }
    if method.is_empty() || !method.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(ParseError::Malformed("bad method"));
    }
    if !target.starts_with('/') || target.chars().any(|c| c.is_control() || c == ' ') {
        return Err(ParseError::Malformed("bad request target"));
    }

    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines.filter(|l| !l.is_empty()) {
        if headers.len() >= limits.max_headers {
            return Err(ParseError::HeadersTooLarge);
        }
        let (name, value) = line
            .split_once(':')
            .ok_or(ParseError::Malformed("header without a colon"))?;
        let valid_name = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c));
        if !valid_name {
            return Err(ParseError::Malformed("bad header name"));
        }
        let value = value.trim_matches([' ', '\t']);
        if value.chars().any(|c| c.is_control() && c != '\t') {
            return Err(ParseError::Malformed("control character in a header"));
        }
        headers.push((name.to_ascii_lowercase(), value.to_owned()));
    }

    if headers.iter().any(|(n, _)| n == "transfer-encoding") {
        return Err(ParseError::Unsupported("transfer-encoding"));
    }
    let mut lengths = headers.iter().filter(|(n, _)| n == "content-length");
    let length = match (lengths.next(), lengths.next()) {
        (None, _) => 0,
        (Some((_, value)), None) => value
            .parse::<usize>()
            .ok()
            .filter(|_| value.chars().all(|c| c.is_ascii_digit()))
            .ok_or(ParseError::Malformed("bad content-length"))?,
        (Some(_), Some(_)) => return Err(ParseError::Malformed("duplicate content-length")),
    };
    if length > limits.max_body_bytes {
        return Err(ParseError::BodyTooLarge);
    }

    let mut body = buffer[head_end + 4..].to_vec();
    if body.len() > length {
        return Err(ParseError::Malformed("data after the body"));
    }
    while body.len() < length {
        let want = (length - body.len()).min(chunk.len());
        let read = reader
            .read(&mut chunk[..want])
            .map_err(|e| ParseError::Io(e.kind()))?;
        if read == 0 {
            return Err(ParseError::Incomplete);
        }
        body.extend_from_slice(&chunk[..read]);
    }

    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    Ok(Request {
        method: method.to_owned(),
        path: path.to_owned(),
        query: query.to_owned(),
        headers,
        body,
    })
}

/// The index of the `\r\n\r\n` that ends the headers.
fn find_head_end(buffer: &[u8]) -> Option<usize> {
    buffer.windows(4).position(|w| w == b"\r\n\r\n")
}
