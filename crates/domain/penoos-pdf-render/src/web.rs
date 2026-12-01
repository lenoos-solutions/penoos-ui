//! Canvas 2D binding over `web_sys::CanvasRenderingContext2d`.
//!
//! Font families are not mapped yet: text uses `sans-serif` at the glyph size. `DrawImage` draws
//! nothing: decoded samples are only painted by the CPU rasterizer. Putting them on the canvas
//! needs the `ImageData` and offscreen canvas web-sys features, which are not enabled yet. Calls that the browser rejects (for
//! example a non-finite transform) are ignored, as the canvas specification does.

use js_sys::{Array, Number};
use penoos_pdf_core::{FillRule, Matrix, Point, Rgb};
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule};

use crate::{Canvas2d, ImageRef};

/// A [`Canvas2d`] target that draws on a browser canvas context.
pub struct WebCanvas {
    ctx: CanvasRenderingContext2d,
}

impl WebCanvas {
    /// Wraps a 2D rendering context.
    pub fn new(ctx: CanvasRenderingContext2d) -> Self {
        Self { ctx }
    }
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

    /// A documented no-op: see the module docs.
    fn draw_image(&mut self, _image: ImageRef, _width: u32, _height: u32) {}
}
