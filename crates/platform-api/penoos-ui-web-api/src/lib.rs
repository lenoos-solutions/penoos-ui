//! Browser implementations of the `penoos-ui-platform` ports, plus browser APIs
//! that the UI layer builds on.
//!
//! The reconnect [`backoff`] policy is pure and compiles on every target. Every
//! other module is browser-only and compiles for `wasm32-unknown-unknown`.

pub mod backoff;

#[cfg(target_arch = "wasm32")]
mod clock;
#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod error;
#[cfg(target_arch = "wasm32")]
mod events;
#[cfg(target_arch = "wasm32")]
mod history;
#[cfg(target_arch = "wasm32")]
mod indexed_db;
#[cfg(target_arch = "wasm32")]
mod keyboard_port;
#[cfg(target_arch = "wasm32")]
mod media;
#[cfg(target_arch = "wasm32")]
mod network;
#[cfg(target_arch = "wasm32")]
mod pointer_port;
#[cfg(target_arch = "wasm32")]
mod reconnect;
#[cfg(target_arch = "wasm32")]
mod socket;
#[cfg(target_arch = "wasm32")]
mod storage;
#[cfg(target_arch = "wasm32")]
mod timers;
#[cfg(target_arch = "wasm32")]
mod timers_port;

pub use backoff::ReconnectPolicy;
#[cfg(target_arch = "wasm32")]
pub use clock::WebClock;
#[cfg(target_arch = "wasm32")]
pub use dom::{Element, body, document, query};
#[cfg(target_arch = "wasm32")]
pub use error::WebError;
#[cfg(target_arch = "wasm32")]
pub use events::Listener;
#[cfg(target_arch = "wasm32")]
pub use history::History;
#[cfg(target_arch = "wasm32")]
pub use indexed_db::IndexedDb;
#[cfg(target_arch = "wasm32")]
pub use keyboard_port::WebKeyboard;
#[cfg(target_arch = "wasm32")]
pub use media::MediaQuery;
#[cfg(target_arch = "wasm32")]
pub use network::FetchNetwork;
#[cfg(target_arch = "wasm32")]
pub use pointer_port::WebPointer;
#[cfg(target_arch = "wasm32")]
pub use reconnect::ReconnectingSocket;
#[cfg(target_arch = "wasm32")]
pub use socket::{SocketError, SocketEvent, WebSocket};
#[cfg(target_arch = "wasm32")]
pub use storage::WebStorage;
#[cfg(target_arch = "wasm32")]
pub use timers::{Interval, Timeout};
#[cfg(target_arch = "wasm32")]
pub use timers_port::WebTimers;
