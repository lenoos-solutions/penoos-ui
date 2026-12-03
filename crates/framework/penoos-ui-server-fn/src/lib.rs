//! Server functions and a minimal HTTP/1.1 adapter for Penoos UI.
//!
//! - [`ServerFns`] registers named JSON functions, typed or raw, and answers
//!   `POST /_fn/{name}` with strict checks: content type, same origin, size and depth limits.
//!   Internal errors and panics never reach the client.
//! - [`read_request`] and [`Response`] are a strict HTTP/1.1 parser and writer with hard limits.
//! - [`call`] is the client side over any `penoos_ui_platform::Network`.
//! - [`Server`] serves a handler on `std::net` for development and small deployments.
//!
//! The crate depends only on `penoos-ui-json` (ADR-003) and on no HTTP framework. A different
//! adapter calls [`ServerFns::handle`] with its own request type converted to [`Request`].
//!
//! ```
//! use penoos_ui_json::Value;
//! use penoos_ui_server_fn::{Request, ServerFns};
//!
//! let mut fns = ServerFns::new();
//! fns.register("echo", |_, input| Ok(input.clone())).unwrap();
//!
//! let request = Request::new("POST", "/_fn/echo")
//!     .header("content-type", "application/json")
//!     .body(br#"{"n":1}"#);
//! let response = fns.handle(&request);
//! assert_eq!(response.status, 200);
//! assert_eq!(String::from_utf8_lossy(&response.body), r#"{"ok":{"n":1}}"#);
//! # let _ = Value::Null;
//! ```

mod client;
mod fns;
mod http;
mod server;

pub use client::{CallError, call};
pub use fns::{Context, RegisterError, ServerFnError, ServerFns};
pub use http::{Limits, ParseError, Request, Response, read_request, reason};
pub use server::{Handler, ServeOptions, Server};
