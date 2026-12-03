//! Sample logic that uses fetch, storage, and socket events through platform ports.
//!
//! Nothing here depends on a UI layer. The functions are generic over
//! [`Network`] and [`KeyValueStore`], so the same code runs with fakes on the
//! host and with the browser adapters in the wasm tests.

use penoos_ui_platform::{KeyValueStore, Method, NetError, Network, Request, StorageError};

/// Storage key that holds the last good profile body.
pub const PROFILE_KEY: &str = "sample.profile";

/// Storage key that holds the socket event log, one event per line.
pub const SOCKET_LOG_KEY: &str = "sample.socket-log";

/// Where a loaded profile came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The response came from the network and was cached.
    Network,
    /// The network failed, so the cached copy was used.
    Cache,
}

/// A loaded profile body and its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    /// Response body.
    pub body: String,
    /// Where the body came from.
    pub source: Source,
}

/// Failure to load a profile with no cached fallback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// The request failed at the transport level.
    Transport(NetError),
    /// The server answered with a non-2xx status.
    Status(u16),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Transport(error) => write!(f, "profile unavailable: {error}"),
            LoadError::Status(status) => write!(f, "profile request failed with status {status}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// Fetches the profile at `url`, caching a good response and falling back to the cache.
///
/// # Errors
///
/// Returns the network failure when there is no cached copy to fall back to.
pub async fn load_profile<N, S>(net: &N, store: &S, url: &str) -> Result<Loaded, LoadError>
where
    N: Network,
    S: KeyValueStore,
{
    match net.send(Request::new(Method::Get, url)).await {
        Ok(response) if response.is_success() => {
            // The cache is best effort: a full quota must not hide a fresh response.
            let _ = store.set(PROFILE_KEY, &response.body);
            Ok(Loaded {
                body: response.body,
                source: Source::Network,
            })
        }
        Ok(response) => fall_back(store, LoadError::Status(response.status)),
        Err(error) => fall_back(store, LoadError::Transport(error)),
    }
}

fn fall_back<S: KeyValueStore>(store: &S, error: LoadError) -> Result<Loaded, LoadError> {
    match store.get(PROFILE_KEY) {
        Some(body) => Ok(Loaded {
            body,
            source: Source::Cache,
        }),
        None => Err(error),
    }
}

/// Appends one line to the socket event log.
///
/// # Errors
///
/// Returns the storage error when the log cannot be written.
pub fn log_socket_event<S: KeyValueStore>(store: &S, event: &str) -> Result<(), StorageError> {
    let mut log = store.get(SOCKET_LOG_KEY).unwrap_or_default();
    if !log.is_empty() {
        log.push('\n');
    }
    log.push_str(event);
    store.set(SOCKET_LOG_KEY, &log)
}
