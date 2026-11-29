//! Browser implementations of the `penoos-platform` ports.
//!
//! The reconnect [`backoff`] policy is pure and compiles on every target. The
//! adapters are browser-only and compile for `wasm32-unknown-unknown`.

pub mod backoff;

#[cfg(target_arch = "wasm32")]
mod clock;
#[cfg(target_arch = "wasm32")]
mod network;
#[cfg(target_arch = "wasm32")]
mod socket;
#[cfg(target_arch = "wasm32")]
mod storage;

pub use backoff::ReconnectPolicy;
#[cfg(target_arch = "wasm32")]
pub use clock::WebClock;
#[cfg(target_arch = "wasm32")]
pub use network::FetchNetwork;
#[cfg(target_arch = "wasm32")]
pub use socket::{SocketError, SocketEvent, WebSocket};
#[cfg(target_arch = "wasm32")]
pub use storage::WebStorage;
