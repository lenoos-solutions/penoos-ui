//! Server functions: named, typed JSON calls from the client to the server.
//!
//! A function is registered under a name and called with `POST {prefix}/{name}`. The request
//! body is JSON and the response is `{"ok": value}` or `{"error": {"code", "message"}}`.
//!
//! The adapter applies these checks before a handler runs, in this order:
//!
//! 1. The method is `POST`.
//! 2. The name is registered.
//! 3. `Content-Type` is `application/json`. A browser cannot send that type cross-origin from
//!    a plain form, which blocks the simple cross-site request forgery.
//! 4. The request is same-origin: `Origin` must match `Host`, and `Sec-Fetch-Site`, when sent,
//!    must be `same-origin` or `none`.
//! 5. The body parses as JSON within the depth and size limits.
//!
//! A panic in a handler becomes a `500` with a generic message. Internal error text is passed
//! to the logger and never to the client.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use penoos_ui_json::{Decode, Encode, Value, parse};

use crate::http::{Request, Response};

/// What a handler can read about the request.
pub struct Context<'a> {
    /// The whole request, for headers such as `cookie` or `authorization`.
    pub request: &'a Request,
}

/// An error a handler returns. Each maps to a status and a stable code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerFnError {
    /// The input is wrong. The message is sent to the client.
    BadRequest(String),
    /// The caller is not signed in.
    Unauthorized,
    /// The caller is signed in but may not do this. The message is sent to the client.
    Forbidden(String),
    /// The thing the call refers to does not exist. The message is sent to the client.
    NotFound(String),
    /// Something broke on the server. The message goes to the logger only.
    Internal(String),
}

impl ServerFnError {
    /// The HTTP status.
    pub fn status(&self) -> u16 {
        match self {
            Self::BadRequest(_) => 400,
            Self::Unauthorized => 401,
            Self::Forbidden(_) => 403,
            Self::NotFound(_) => 404,
            Self::Internal(_) => 500,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "bad_request",
            Self::Unauthorized => "unauthorized",
            Self::Forbidden(_) => "forbidden",
            Self::NotFound(_) => "not_found",
            Self::Internal(_) => "internal",
        }
    }

    /// The message the client sees. An internal error shows a fixed text.
    fn public_message(&self) -> String {
        match self {
            Self::BadRequest(m) | Self::Forbidden(m) | Self::NotFound(m) => m.clone(),
            Self::Unauthorized => "sign in to continue".to_owned(),
            Self::Internal(_) => "something went wrong".to_owned(),
        }
    }
}

/// A denied check is a `403`. The message names the action but not the rule or the subject.
impl From<penoos_ui_acl::Denied> for ServerFnError {
    fn from(denied: penoos_ui_acl::Denied) -> Self {
        Self::Forbidden(format!("you may not {}", denied.action))
    }
}

type Handler = Arc<dyn Fn(&Context<'_>, &Value) -> Result<Value, ServerFnError> + Send + Sync>;
type Logger = Arc<dyn Fn(&str) + Send + Sync>;

/// Why a function could not be registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterError {
    /// The name is empty or has characters other than `a-z`, `0-9`, `.`, `-`, `_`.
    BadName(String),
    /// The name is taken.
    Duplicate(String),
}

impl std::fmt::Display for RegisterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadName(n) => write!(f, "`{n}` is not a valid function name"),
            Self::Duplicate(n) => write!(f, "a function named `{n}` already exists"),
        }
    }
}

impl std::error::Error for RegisterError {}

/// The registered server functions.
#[derive(Clone)]
pub struct ServerFns {
    prefix: String,
    fns: HashMap<String, Handler>,
    logger: Option<Logger>,
}

impl Default for ServerFns {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerFns {
    /// An empty registry that serves under `/_fn`.
    pub fn new() -> Self {
        Self {
            prefix: "/_fn".to_owned(),
            fns: HashMap::new(),
            logger: None,
        }
    }

    /// Serves under `prefix` instead of `/_fn`.
    #[must_use]
    pub fn prefix(mut self, prefix: &str) -> Self {
        self.prefix = format!("/{}", prefix.trim_matches('/'));
        self
    }

    /// Sends internal error text and panics to `logger`.
    #[must_use]
    pub fn logger(mut self, logger: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.logger = Some(Arc::new(logger));
        self
    }

    /// Registers a function that works on raw JSON.
    ///
    /// # Errors
    ///
    /// Returns [`RegisterError`] for a bad or taken name.
    pub fn register(
        &mut self,
        name: &str,
        handler: impl Fn(&Context<'_>, &Value) -> Result<Value, ServerFnError> + Send + Sync + 'static,
    ) -> Result<(), RegisterError> {
        let valid = !name.is_empty()
            && name.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_')
            });
        if !valid {
            return Err(RegisterError::BadName(name.to_owned()));
        }
        if self.fns.contains_key(name) {
            return Err(RegisterError::Duplicate(name.to_owned()));
        }
        self.fns.insert(name.to_owned(), Arc::new(handler));
        Ok(())
    }

    /// Registers a function with typed input and output. A body that does not decode as `I` is
    /// a `400` that names the failing path.
    ///
    /// # Errors
    ///
    /// Returns [`RegisterError`] for a bad or taken name.
    pub fn register_typed<I, O>(
        &mut self,
        name: &str,
        handler: impl Fn(&Context<'_>, I) -> Result<O, ServerFnError> + Send + Sync + 'static,
    ) -> Result<(), RegisterError>
    where
        I: Decode,
        O: Encode,
    {
        self.register(name, move |ctx, value| {
            let input = I::decode(value).map_err(|e| ServerFnError::BadRequest(e.to_string()))?;
            handler(ctx, input).map(|output| output.encode())
        })
    }

    /// Returns true when `path` is under this registry's prefix.
    pub fn owns(&self, path: &str) -> bool {
        path == self.prefix || path.starts_with(&format!("{}/", self.prefix))
    }

    /// Handles one request that [`ServerFns::owns`] accepted.
    pub fn handle(&self, request: &Request) -> Response {
        if request.method != "POST" {
            return error_response(405, "method_not_allowed", "use POST")
                .with_header("allow", "POST");
        }
        let name = request
            .path
            .strip_prefix(&self.prefix)
            .map(|rest| rest.trim_matches('/'))
            .unwrap_or_default();
        let Some(handler) = self.fns.get(name) else {
            return error_response(404, "not_found", "no such function");
        };
        let content_type = request.get("content-type").unwrap_or_default();
        let media = content_type.split(';').next().unwrap_or_default().trim();
        if !media.eq_ignore_ascii_case("application/json") {
            return error_response(415, "unsupported_media_type", "send application/json");
        }
        if !is_same_origin(request) {
            return error_response(403, "forbidden", "cross-origin requests are not allowed");
        }
        let body = match std::str::from_utf8(&request.body).ok().map(parse) {
            Some(Ok(value)) => value,
            _ => return error_response(400, "bad_request", "the body is not valid JSON"),
        };

        let context = Context { request };
        let result = catch_unwind(AssertUnwindSafe(|| handler(&context, &body)));
        match result {
            Ok(Ok(value)) => match penoos_ui_json::to_json_string(&value) {
                Ok(json) => Response::json(200, &format!("{{\"ok\":{json}}}")),
                Err(e) => self.fail(ServerFnError::Internal(format!("{name}: {e}"))),
            },
            Ok(Err(error)) => {
                if let ServerFnError::Internal(detail) = &error {
                    self.log(&format!("server function `{name}` failed: {detail}"));
                }
                self.fail(error)
            }
            Err(_) => {
                self.log(&format!("server function `{name}` panicked"));
                self.fail(ServerFnError::Internal(String::new()))
            }
        }
    }

    fn fail(&self, error: ServerFnError) -> Response {
        error_response(error.status(), error.code(), &error.public_message())
    }

    fn log(&self, message: &str) {
        if let Some(logger) = &self.logger {
            logger(message);
        }
    }
}

/// Builds the error body. The message is JSON-escaped through `penoos-ui-json`.
fn error_response(status: u16, code: &str, message: &str) -> Response {
    let body = Value::object([(
        "error",
        Value::object([
            ("code", Value::String(code.to_owned())),
            ("message", Value::String(message.to_owned())),
        ]),
    )]);
    let json = penoos_ui_json::to_json_string(&body).unwrap_or_else(|_| "{}".to_owned());
    Response::json(status, &json)
}

/// Applies the same-origin rules from the module docs.
fn is_same_origin(request: &Request) -> bool {
    if let Some(site) = request.get("sec-fetch-site")
        && !matches!(site, "same-origin" | "none")
    {
        return false;
    }
    match request.get("origin") {
        None => true,
        Some(origin) => {
            let host = request.get("host").unwrap_or_default();
            let authority = origin
                .strip_prefix("http://")
                .or_else(|| origin.strip_prefix("https://"));
            !host.is_empty() && authority == Some(host)
        }
    }
}
