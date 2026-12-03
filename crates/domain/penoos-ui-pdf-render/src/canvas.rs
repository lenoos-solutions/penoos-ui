use penoos_ui_pdf_core::{FillRule, Matrix, PathSegment, Point, Rgb};

use crate::{DrawCommand, ImageRef};

/// The Canvas 2D calls a [`DrawCommand`] stream needs, named after `CanvasRenderingContext2D`.
///
/// Line caps and joins are passed as the canvas names (`"butt"`, `"round"`, `"square"`,
/// `"miter"`, `"bevel"`). Font size is in the current transform's units.
pub trait Canvas2d {
    /// Pushes the drawing state (`save`).
    fn save(&mut self);
    /// Pops the drawing state (`restore`).
    fn restore(&mut self);
    /// Replaces the transform (`setTransform`).
    fn set_transform(&mut self, m: Matrix);
    /// Starts a new path (`beginPath`).
    fn begin_path(&mut self);
    /// Starts a subpath (`moveTo`).
    fn move_to(&mut self, p: Point);
    /// Adds a straight segment (`lineTo`).
    fn line_to(&mut self, p: Point);
    /// Adds a cubic Bézier segment (`bezierCurveTo`).
    fn bezier_curve_to(&mut self, c1: Point, c2: Point, end: Point);
    /// Closes the current subpath (`closePath`).
    fn close_path(&mut self);
    /// Fills the current path (`fill`).
    fn fill(&mut self, rule: FillRule);
    /// Strokes the current path (`stroke`).
    fn stroke(&mut self);
    /// Intersects the clip with the current path (`clip`).
    fn clip(&mut self, rule: FillRule);
    /// Sets the fill colour (`fillStyle`).
    fn set_fill_style(&mut self, color: Rgb);
    /// Sets the stroke colour (`strokeStyle`).
    fn set_stroke_style(&mut self, color: Rgb);
    /// Sets the line width (`lineWidth`).
    fn set_line_width(&mut self, width: f64);
    /// Sets the line cap (`lineCap`).
    fn set_line_cap(&mut self, cap: &str);
    /// Sets the line join (`lineJoin`).
    fn set_line_join(&mut self, join: &str);
    /// Sets the miter limit (`miterLimit`).
    fn set_miter_limit(&mut self, limit: f64);
    /// Sets the dash pattern (`setLineDash`), empty for a solid line.
    fn set_line_dash(&mut self, segments: &[f64]);
    /// Sets the dash offset (`lineDashOffset`).
    fn set_line_dash_offset(&mut self, offset: f64);
    /// Sets the font size and resource name (`font`).
    fn set_font(&mut self, size: f64, name: &str);
    /// Fills text at a point (`fillText`).
    fn fill_text(&mut self, text: &str, x: f64, y: f64);
    /// Draws an image into the unit square of the current transform (`drawImage`). A stencil
    /// mask is painted with the current fill style.
    fn draw_image(&mut self, image: ImageRef, width: u32, height: u32);
}

/// Runs `commands` on `target` in order.
pub fn replay(commands: &[DrawCommand], target: &mut dyn Canvas2d) {
    for command in commands {
        match command {
            DrawCommand::SaveState => target.save(),
            DrawCommand::RestoreState => target.restore(),
            DrawCommand::SetTransform(m) => target.set_transform(*m),
            DrawCommand::BeginPath => target.begin_path(),
            DrawCommand::MoveTo(p) => target.move_to(*p),
            DrawCommand::LineTo(p) => target.line_to(*p),
            DrawCommand::CurveTo { c1, c2, end } => target.bezier_curve_to(*c1, *c2, *end),
            DrawCommand::ClosePath => target.close_path(),
            DrawCommand::Fill(rule, color) => {
                target.set_fill_style(*color);
                target.fill(*rule);
            }
            DrawCommand::Stroke(color, line) => {
                target.set_stroke_style(*color);
                target.set_line_width(line.width);
                target.set_line_cap(line_cap_name(line.cap));
                target.set_line_join(line_join_name(line.join));
                target.set_miter_limit(line.miter_limit);
                target.set_line_dash(&line.dash);
                target.set_line_dash_offset(line.dash_phase);
                target.stroke();
            }
            DrawCommand::ClipPath(rule) => target.clip(*rule),
            DrawCommand::FillGlyph { segments, color } => {
                target.set_fill_style(*color);
                target.begin_path();
                replay_segments(segments, target);
                target.fill(FillRule::NonZero);
            }
            DrawCommand::FillText {
                text,
                x,
                y,
                font_size,
                color,
                font_name,
            } => {
                target.set_fill_style(*color);
                target.set_font(*font_size, font_name);
                target.fill_text(text, *x, *y);
            }
            DrawCommand::DrawImage {
                width,
                height,
                data,
                color,
            } => {
                target.set_fill_style(*color);
                target.draw_image(*data, *width, *height);
            }
        }
    }
}

/// Adds `segments` to the current path.
fn replay_segments(segments: &[PathSegment], target: &mut dyn Canvas2d) {
    for segment in segments {
        match *segment {
            PathSegment::Move(p) => target.move_to(p),
            PathSegment::Line(p) => target.line_to(p),
            PathSegment::Cubic { c1, c2, end } => target.bezier_curve_to(c1, c2, end),
            PathSegment::Close => target.close_path(),
        }
    }
}

/// The canvas name of a PDF line cap (0 butt, 1 round, 2 projecting square).
fn line_cap_name(cap: u8) -> &'static str {
    match cap {
        1 => "round",
        2 => "square",
        _ => "butt",
    }
}

/// The canvas name of a PDF line join (0 miter, 1 round, 2 bevel).
fn line_join_name(join: u8) -> &'static str {
    match join {
        1 => "round",
        2 => "bevel",
        _ => "miter",
    }
}
