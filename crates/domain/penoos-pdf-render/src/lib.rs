//! Backend-neutral rendering of PDF pages.
//!
//! [`commands`] maps a page's display list to a flat stream of [`DrawCommand`]s in painting order,
//! with no backend types. [`replay`] runs that stream on a [`Canvas2d`] target, a trait that
//! mirrors the Canvas 2D calls the stream needs. [`RecordingCanvas`] records those calls for tests.
//! The web binding is behind the `web` feature on wasm32. The CPU rasterizer is not in this crate
//! yet.

mod canvas;
mod command;
mod recording;
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub mod web;

pub use canvas::{replay, Canvas2d};
pub use command::{commands, DrawCommand, ImageRef};
pub use recording::RecordingCanvas;
