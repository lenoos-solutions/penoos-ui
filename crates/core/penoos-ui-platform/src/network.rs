//! Network port. Backends implement it with `fetch`, a native HTTP client, or a
//! test double. The method returns a boxed future, so the trait stays object-safe
//! without an async runtime.

use std::fmt;
use std::future::Future;
use std::pin::Pin;

/// HTTP method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// `GET`
    Get,
    /// `POST`
    Post,
    /// `PUT`
    Put,
    /// `PATCH`
    Patch,
    /// `DELETE`
    Delete,
}

/// An outgoing request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// HTTP method.
    pub method: Method,
    /// Absolute URL or path.
    pub url: String,
    /// Request headers as `(name, value)` pairs.
    pub headers: Vec<(String, String)>,
    /// Optional request body.
    pub body: Option<String>,
}

impl Request {
    /// Creates a request without headers or body.
    pub fn new(method: Method, url: impl Into<String>) -> Self {
        Self {
            method,
            url: url.into(),
            headers: Vec::new(),
            body: None,
        }
    }
}

/// A response with a status and a text body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// HTTP status code.
    pub status: u16,
    /// Response body as text.
    pub body: String,
}

impl Response {
    /// Returns true for status codes in the 2xx range.
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Transport-level failure. An HTTP error status is a successful [`Response`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetError {
    /// The request could not be sent or the connection failed.
    Transport(String),
    /// The request was aborted or timed out.
    Aborted,
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetError::Transport(reason) => write!(f, "network error: {reason}"),
            NetError::Aborted => f.write_str("request aborted"),
        }
    }
}

impl std::error::Error for NetError {}

/// Sends HTTP requests.
pub trait Network {
    /// Sends `request` and resolves to the response or a transport error.
    fn send<'a>(
        &'a self,
        request: Request,
    ) -> Pin<Box<dyn Future<Output = Result<Response, NetError>> + 'a>>;
}
