//! Backend-neutral rendering of PDF pages.
//!
//! [`commands`] maps a page's display list to a flat stream of [`DrawCommand`]s in painting order,
//! with no backend types. [`replay`] runs that stream on a [`Canvas2d`] target, a trait that
//! mirrors the Canvas 2D calls the stream needs. [`RecordingCanvas`] records those calls for tests.
//! [`RasterCanvas`] is the native CPU target, and [`render_page`] rasterizes a page with it. Glyph
//! outlines of embedded fonts are drawn as paths, and images are decoded by `penoos-ui-pdf-core` and
//! drawn by the CPU rasterizer or, on the web, by `web::WebCanvas` through an offscreen canvas.
//! Standard-14 text is not yet drawn: those fonts have no embedded program. The web binding is
//! behind the `web` feature on wasm32.

mod canvas;
mod command;
mod png;
mod raster;
mod recording;
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub mod web;

pub use canvas::{Canvas2d, replay};
pub use command::{DrawCommand, ImageRef, commands};
pub use png::encode_png;
pub use raster::{
    RasterCanvas, RasterImage, page_pixel_size, render_page, render_page_with_layers,
};
pub use recording::RecordingCanvas;
