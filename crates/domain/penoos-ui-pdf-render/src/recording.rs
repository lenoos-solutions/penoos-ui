use penoos_ui_pdf_core::{FillRule, Matrix, Point, Rgb};

use crate::{Canvas2d, ImageRef};

/// A [`Canvas2d`] target that records every call as a string, for tests.
///
/// Calls read like the canvas API: `save`, `setTransform(a,b,c,d,e,f)`, `moveTo(x,y)`,
/// `fill(nonzero)`, `fillStyle(rgb(r,g,b))`, and so on.
#[derive(Debug, Default)]
pub struct RecordingCanvas {
    calls: Vec<String>,
}

impl RecordingCanvas {
    /// An empty recording.
    pub fn new() -> Self {
        Self::default()
    }

    /// The recorded calls, in order.
    pub fn calls(&self) -> &[String] {
        &self.calls
    }

    fn record(&mut self, call: String) {
        self.calls.push(call);
    }
}

fn point(p: Point) -> String {
    format!("({},{})", p.0, p.1)
}

fn color(c: Rgb) -> String {
    format!("rgb({},{},{})", c.r, c.g, c.b)
}

fn rule(rule: FillRule) -> &'static str {
    match rule {
        FillRule::NonZero => "nonzero",
        FillRule::EvenOdd => "evenodd",
    }
}

impl Canvas2d for RecordingCanvas {
    fn save(&mut self) {
        self.record("save".into());
    }

    fn restore(&mut self) {
        self.record("restore".into());
    }

    fn set_transform(&mut self, m: Matrix) {
        self.record(format!(
            "setTransform({},{},{},{},{},{})",
            m.a, m.b, m.c, m.d, m.e, m.f
        ));
    }

    fn begin_path(&mut self) {
        self.record("beginPath".into());
    }

    fn move_to(&mut self, p: Point) {
        self.record(format!("moveTo{}", point(p)));
    }

    fn line_to(&mut self, p: Point) {
        self.record(format!("lineTo{}", point(p)));
    }

    fn bezier_curve_to(&mut self, c1: Point, c2: Point, end: Point) {
        self.record(format!(
            "bezierCurveTo{}{}{}",
            point(c1),
            point(c2),
            point(end)
        ));
    }

    fn close_path(&mut self) {
        self.record("closePath".into());
    }

    fn fill(&mut self, fill_rule: FillRule) {
        self.record(format!("fill({})", rule(fill_rule)));
    }

    fn stroke(&mut self) {
        self.record("stroke".into());
    }

    fn clip(&mut self, fill_rule: FillRule) {
        self.record(format!("clip({})", rule(fill_rule)));
    }

    fn set_fill_style(&mut self, c: Rgb) {
        self.record(format!("fillStyle({})", color(c)));
    }

    fn set_stroke_style(&mut self, c: Rgb) {
        self.record(format!("strokeStyle({})", color(c)));
    }

    fn set_line_width(&mut self, width: f64) {
        self.record(format!("lineWidth({width})"));
    }

    fn set_line_cap(&mut self, cap: &str) {
        self.record(format!("lineCap({cap})"));
    }

    fn set_line_join(&mut self, join: &str) {
        self.record(format!("lineJoin({join})"));
    }

    fn set_miter_limit(&mut self, limit: f64) {
        self.record(format!("miterLimit({limit})"));
    }

    fn set_line_dash(&mut self, segments: &[f64]) {
        let values: Vec<String> = segments.iter().map(f64::to_string).collect();
        self.record(format!("setLineDash([{}])", values.join(",")));
    }

    fn set_line_dash_offset(&mut self, offset: f64) {
        self.record(format!("lineDashOffset({offset})"));
    }

    fn set_font(&mut self, size: f64, name: &str) {
        self.record(format!("font({size},{name})"));
    }

    fn fill_text(&mut self, text: &str, x: f64, y: f64) {
        self.record(format!("fillText(\"{text}\",{x},{y})"));
    }

    fn draw_image(&mut self, image: ImageRef, width: u32, height: u32) {
        self.record(format!("drawImage({width},{height},#{})", image.0));
    }
}
