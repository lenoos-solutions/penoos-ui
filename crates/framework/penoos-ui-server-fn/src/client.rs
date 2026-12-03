//! The client side of a server function call, over any [`Network`].
//!
//! On the web the network is `FetchNetwork`, natively it is an HTTP client, and in tests it is
//! `FakeNetwork`. The call sends `POST {prefix}/{name}` with a JSON body. A same-origin browser
//! `fetch` adds the `Origin` header on its own, which is what the server's check reads.

use std::fmt;

use penoos_ui_json::{EncodeError, Value, parse, to_json_string};
use penoos_ui_platform::{Method, NetError, Network, Request};

/// Why a server function call failed.
#[derive(Clone, Debug, PartialEq)]
pub enum CallError {
    /// The input could not be encoded as JSON.
    Encode(EncodeError),
    /// The request did not reach the server.
    Transport(NetError),
    /// The server answered with an error. `code` is the stable code, such as `forbidden`.
    Server {
        /// The HTTP status.
        status: u16,
        /// The stable error code.
        code: String,
        /// The message the server chose to show.
        message: String,
    },
    /// The response was not in the server function format.
    BadResponse,
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encode(e) => write!(f, "cannot encode the input: {e}"),
            Self::Transport(e) => e.fmt(f),
            Self::Server {
                status,
                code,
                message,
            } => write!(f, "server error {status} ({code}): {message}"),
            Self::BadResponse => f.write_str("the response is not a server function response"),
        }
    }
}

impl std::error::Error for CallError {}

/// Calls the server function `name` under `prefix` (use `/_fn` by default).
///
/// # Errors
///
/// Returns a [`CallError`] for an unencodable input, a transport failure, a server error, or a
/// response that is not in the expected format.
pub async fn call<N: Network>(
    net: &N,
    prefix: &str,
    name: &str,
    input: &Value,
) -> Result<Value, CallError> {
    let mut request = Request::new(
        Method::Post,
        format!("/{}/{name}", prefix.trim_matches('/')),
    );
    request
        .headers
        .push(("content-type".to_owned(), "application/json".to_owned()));
    request.body = Some(to_json_string(input).map_err(CallError::Encode)?);

    let response = net.send(request).await.map_err(CallError::Transport)?;
    let body = parse(&response.body).map_err(|_| CallError::BadResponse)?;
    if response.is_success() {
        return body.get("ok").cloned().ok_or(CallError::BadResponse);
    }
    let error = body.get("error").ok_or(CallError::BadResponse)?;
    let text = |key: &str| {
        error
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    Err(CallError::Server {
        status: response.status,
        code: text("code"),
        message: text("message"),
    })
}
