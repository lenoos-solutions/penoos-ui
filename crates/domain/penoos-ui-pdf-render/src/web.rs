//! Canvas 2D binding over `web_sys::CanvasRenderingContext2d`.
//!
//! Font families are not mapped yet: text uses `sans-serif` at the glyph size. Images are put on an
//! `OffscreenCanvas` once, as RGBA from the decoded samples, and drawn with `drawImage` under the
//! current transform. A stencil mask is filled with the current fill style through a scratch
//! canvas. Calls that the browser rejects (for example a non-finite transform) are ignored, as the
//! canvas specification does. Images that were never set with [`WebCanvas::set_image`] draw
//! nothing.

use std::collections::HashMap;

use js_sys::{Array, Number};
use penoos_ui_pdf_core::{DecodedImage, FillRule, Matrix, Point, Rgb};
use web_sys::wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{
    CanvasRenderingContext2d, CanvasWindingRule, ImageData, OffscreenCanvas,
    OffscreenCanvasRenderingContext2d,
};

use crate::{Canvas2d, ImageRef};

/// An offscreen canvas that holds one image or a scratch buffer.
struct Surface {
    canvas: OffscreenCanvas,
    ctx: OffscreenCanvasRenderingContext2d,
}

impl Surface {
    fn new(width: u32, height: u32) -> Result<Self, JsValue> {
        let canvas = OffscreenCanvas::new(width, height)?;
        let ctx = canvas
            .get_context("2d")?
            .ok_or_else(|| JsValue::from_str("offscreen canvas has no 2d context"))?
            .dyn_into::<OffscreenCanvasRenderingContext2d>()?;
        Ok(Self { canvas, ctx })
    }
}

/// A decoded image on its surface. A stencil mask holds black pixels with the mask as alpha.
struct ImageSurface {
    surface: Surface,
    stencil: bool,
}

/// A [`Canvas2d`] target that draws on a browser canvas context.
pub struct WebCanvas {
    ctx: CanvasRenderingContext2d,
    images: HashMap<usize, ImageSurface>,
    scratch: Option<Surface>,
}

impl WebCanvas {
    /// Wraps a 2D rendering context.
    pub fn new(ctx: CanvasRenderingContext2d) -> Self {
        Self {
            ctx,
            images: HashMap::new(),
            scratch: None,
        }
    }

    /// Registers the decoded samples of `image`, so that a later `draw_image` paints them. Fails
    /// when the samples do not match the image size, or when the browser refuses the canvas.
    pub fn set_image(&mut self, image: ImageRef, decoded: &DecodedImage) -> Result<(), JsValue> {
        let rgba = rgba_pixels(decoded)
            .ok_or_else(|| JsValue::from_str("image samples do not match its size"))?;
        let (width, height) = (decoded.width, decoded.height);
        let surface = Surface::new(width, height)?;
        let data = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&rgba), width, height)?;
        surface.ctx.put_image_data(&data, 0.0, 0.0)?;
        self.images.insert(
            image.0,
            ImageSurface {
                surface,
                stencil: decoded.is_mask,
            },
        );
        Ok(())
    }
}

/// The straight-alpha RGBA8 pixels of `image`, or `None` when its data is shorter than its size.
fn rgba_pixels(image: &DecodedImage) -> Option<Vec<u8>> {
    let count = image.width as usize * image.height as usize;
    let comps = usize::from(image.components);
    if count == 0 || image.data.len() < count * comps {
        return None;
    }
    let samples = &image.data[..count * comps];
    if image.is_mask {
        return Some(samples.iter().flat_map(|&a| [0, 0, 0, a]).collect());
    }
    match comps {
        3 => Some(
            samples
                .chunks(3)
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect(),
        ),
        4 => Some(samples.to_vec()),
        _ => None,
    }
}

/// The scratch surface in `slot`, reallocated when its size is not `width` x `height`.
fn scratch_for(slot: &mut Option<Surface>, width: u32, height: u32) -> Option<&Surface> {
    let fits = slot
        .as_ref()
        .is_some_and(|s| s.canvas.width() == width && s.canvas.height() == height);
    if !fits {
        *slot = Some(Surface::new(width, height).ok()?);
    }
    slot.as_ref()
}

fn winding(rule: FillRule) -> CanvasWindingRule {
    match rule {
        FillRule::NonZero => CanvasWindingRule::Nonzero,
        FillRule::EvenOdd => CanvasWindingRule::Evenodd,
    }
}

fn css_color(c: Rgb) -> String {
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("rgb({},{},{})", byte(c.r), byte(c.g), byte(c.b))
}

impl Canvas2d for WebCanvas {
    fn save(&mut self) {
        self.ctx.save();
    }

    fn restore(&mut self) {
        self.ctx.restore();
    }

    fn set_transform(&mut self, m: Matrix) {
        let _ = self.ctx.set_transform(m.a, m.b, m.c, m.d, m.e, m.f);
    }

    fn begin_path(&mut self) {
        self.ctx.begin_path();
    }

    fn move_to(&mut self, p: Point) {
        self.ctx.move_to(p.0, p.1);
    }

    fn line_to(&mut self, p: Point) {
        self.ctx.line_to(p.0, p.1);
    }

    fn bezier_curve_to(&mut self, c1: Point, c2: Point, end: Point) {
        self.ctx
            .bezier_curve_to(c1.0, c1.1, c2.0, c2.1, end.0, end.1);
    }

    fn close_path(&mut self) {
        self.ctx.close_path();
    }

    fn fill(&mut self, rule: FillRule) {
        self.ctx.fill_with_canvas_winding_rule(winding(rule));
    }

    fn stroke(&mut self) {
        self.ctx.stroke();
    }

    fn clip(&mut self, rule: FillRule) {
        self.ctx.clip_with_canvas_winding_rule(winding(rule));
    }

    fn set_fill_style(&mut self, color: Rgb) {
        self.ctx.set_fill_style_str(&css_color(color));
    }

    fn set_stroke_style(&mut self, color: Rgb) {
        self.ctx.set_stroke_style_str(&css_color(color));
    }

    fn set_line_width(&mut self, width: f64) {
        self.ctx.set_line_width(width);
    }

    fn set_line_cap(&mut self, cap: &str) {
        self.ctx.set_line_cap(cap);
    }

    fn set_line_join(&mut self, join: &str) {
        self.ctx.set_line_join(join);
    }

    fn set_miter_limit(&mut self, limit: f64) {
        self.ctx.set_miter_limit(limit);
    }

    fn set_line_dash(&mut self, segments: &[f64]) {
        let array = Array::new();
        for segment in segments {
            array.push(&Number::from(*segment));
        }
        let _ = self.ctx.set_line_dash(&array);
    }

    fn set_line_dash_offset(&mut self, offset: f64) {
        self.ctx.set_line_dash_offset(offset);
    }

    fn set_font(&mut self, size: f64, _name: &str) {
        self.ctx.set_font(&format!("{size}px sans-serif"));
    }

    fn fill_text(&mut self, text: &str, x: f64, y: f64) {
        let _ = self.ctx.fill_text(text, x, y);
    }

    /// Draws the image registered with [`WebCanvas::set_image`] into the unit square of the current
    /// transform. Row 0 is the top of the unit square, as in the CPU rasterizer. A stencil mask is
    /// filled with the current fill style, through the scratch surface.
    fn draw_image(&mut self, image: ImageRef, _width: u32, _height: u32) {
        let Some(entry) = self.images.get(&image.0) else {
            return;
        };
        let (width, height) = (entry.surface.canvas.width(), entry.surface.canvas.height());
        let canvas = if entry.stencil {
            let fill = self
                .ctx
                .fill_style()
                .as_string()
                .unwrap_or_else(|| "#000000".to_owned());
            let Some(scratch) = scratch_for(&mut self.scratch, width, height) else {
                return;
            };
            let f = f64::from(width);
            let g = f64::from(height);
            let _ = scratch.ctx.set_global_composite_operation("copy");
            let _ = scratch.ctx.draw_image_with_offscreen_canvas_and_dw_and_dh(
                &entry.surface.canvas,
                0.0,
                0.0,
                f,
                g,
            );
            let _ = scratch.ctx.set_global_composite_operation("source-in");
            scratch.ctx.set_fill_style_str(&fill);
            scratch.ctx.fill_rect(0.0, 0.0, f, g);
            let _ = scratch.ctx.set_global_composite_operation("source-over");
            &scratch.canvas
        } else {
            &entry.surface.canvas
        };
        let _ = self
            .ctx
            .draw_image_with_offscreen_canvas_and_dw_and_dh(canvas, 0.0, 1.0, 1.0, -1.0);
    }
}
