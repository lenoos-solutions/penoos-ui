use penoos_ui_pdf_core::{
    DisplayItem, DisplayList, FillRule, Glyph, ImageSource, Limits, LineStyle, Matrix, Outline,
    PathSegment, PdfError, Point, Rgb,
};

/// A reference to an image item of the display list it came from: the index in
/// `DisplayList::items`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageRef(pub usize);

impl ImageRef {
    /// The image's source in `list`, or `None` when the reference is not an image item of `list`.
    pub fn source(self, list: &DisplayList) -> Option<&ImageSource> {
        match list.items.get(self.0)? {
            DisplayItem::Image { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// One backend-neutral drawing command, named after the Canvas 2D calls it maps to.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand {
    /// Pushes the drawing state.
    SaveState,
    /// Pops the drawing state.
    RestoreState,
    /// Replaces the current transform.
    SetTransform(Matrix),
    /// Starts a new path.
    BeginPath,
    /// Starts a subpath at a point.
    MoveTo(Point),
    /// Adds a straight segment to a point.
    LineTo(Point),
    /// Adds a cubic Bézier segment.
    CurveTo {
        /// First control point.
        c1: Point,
        /// Second control point.
        c2: Point,
        /// End point.
        end: Point,
    },
    /// Closes the current subpath.
    ClosePath,
    /// Fills the current path with a fill rule and colour.
    Fill(FillRule, Rgb),
    /// Strokes the current path with a colour and line style.
    Stroke(Rgb, LineStyle),
    /// Intersects the clip region with the current path.
    ClipPath(FillRule),
    /// Fills one glyph's outline, already in user space, with the current transform. Used for
    /// glyphs of an embedded font program.
    FillGlyph {
        /// The glyph path in user space, with nonzero winding.
        segments: Vec<PathSegment>,
        /// Fill colour.
        color: Rgb,
    },
    /// Fills one glyph's text with its origin in the current transform, for glyphs without an
    /// outline.
    FillText {
        /// The Unicode text of the glyph.
        text: String,
        /// Origin, horizontal component, in user space.
        x: f64,
        /// Origin, vertical component, in user space.
        y: f64,
        /// Glyph height in user space.
        font_size: f64,
        /// Fill colour.
        color: Rgb,
        /// The font's resource name.
        font_name: String,
    },
    /// Draws an image into the unit square of the current transform. A stencil mask is filled
    /// with `color`.
    DrawImage {
        /// Width in samples.
        width: u32,
        /// Height in samples.
        height: u32,
        /// The image item in the display list.
        data: ImageRef,
        /// The fill colour, for a stencil mask.
        color: Rgb,
    },
}

/// Maps a display list to draw commands, in painting order.
///
/// Every drawing item starts with `SetTransform` carrying the CTM recorded with it, so the stream
/// does not depend on the transform left by an earlier item. Paths that neither fill nor stroke,
/// and text in a non-fill render mode, produce no commands. A glyph with an embedded outline is a
/// `FillGlyph`; a glyph without one is a `FillText`, and only if it has Unicode text.
///
/// Fails with `PdfError::Limit` when the stream would exceed `limits.max_display_items` commands.
pub fn commands(list: &DisplayList, limits: &Limits) -> Result<Vec<DrawCommand>, PdfError> {
    let mut out = Stream {
        commands: Vec::new(),
        max: limits.max_display_items,
    };
    for (index, item) in list.items.iter().enumerate() {
        match item {
            DisplayItem::Save => out.push(DrawCommand::SaveState)?,
            DisplayItem::Restore => out.push(DrawCommand::RestoreState)?,
            DisplayItem::Path {
                segments,
                paint,
                fill_color,
                stroke_color,
                line,
                ctm,
            } => {
                if !paint.fill && !paint.stroke {
                    continue;
                }
                out.push(DrawCommand::SetTransform(*ctm))?;
                out.push(DrawCommand::BeginPath)?;
                out.segments(segments)?;
                if paint.fill {
                    out.push(DrawCommand::Fill(paint.rule, *fill_color))?;
                }
                if paint.stroke {
                    out.push(DrawCommand::Stroke(*stroke_color, line.clone()))?;
                }
            }
            DisplayItem::Clip {
                segments,
                rule,
                ctm,
            } => {
                out.push(DrawCommand::SetTransform(*ctm))?;
                out.push(DrawCommand::BeginPath)?;
                out.segments(segments)?;
                out.push(DrawCommand::ClipPath(*rule))?;
            }
            DisplayItem::Text {
                glyphs,
                font,
                fill_color,
                render_mode,
                ctm,
                ..
            } => {
                if !fills_text(*render_mode)
                    || !glyphs.iter().any(|g| has_text(g) || g.outline.is_some())
                {
                    continue;
                }
                out.push(DrawCommand::SetTransform(*ctm))?;
                out.glyphs(glyphs, font, *fill_color)?;
            }
            DisplayItem::Image {
                width,
                height,
                ctm,
                fill_color,
                ..
            } => {
                out.push(DrawCommand::SetTransform(*ctm))?;
                out.push(DrawCommand::DrawImage {
                    width: *width,
                    height: *height,
                    data: ImageRef(index),
                    color: *fill_color,
                })?;
            }
        }
    }
    Ok(out.commands)
}

/// Text render modes that paint the glyph fill: 0, 2, 4 and 6.
fn fills_text(mode: u8) -> bool {
    matches!(mode, 0 | 2 | 4 | 6)
}

fn has_text(glyph: &Glyph) -> bool {
    !glyph.unicode.is_empty()
}

/// The outline of `glyph` in user space: font units scaled to em, then the text rendering matrix.
fn glyph_path(glyph: &Glyph, outline: &Outline) -> Vec<PathSegment> {
    let m = glyph.matrix;
    let scale = 1.0 / outline.units_per_em;
    let map = |(x, y): Point| m.apply(x * scale, y * scale);
    outline
        .segments
        .iter()
        .map(|segment| match *segment {
            PathSegment::Move(p) => PathSegment::Move(map(p)),
            PathSegment::Line(p) => PathSegment::Line(map(p)),
            PathSegment::Cubic { c1, c2, end } => PathSegment::Cubic {
                c1: map(c1),
                c2: map(c2),
                end: map(end),
            },
            PathSegment::Close => PathSegment::Close,
        })
        .collect()
}

/// The command buffer, with the cap from `Limits`.
struct Stream {
    commands: Vec<DrawCommand>,
    max: usize,
}

impl Stream {
    fn push(&mut self, command: DrawCommand) -> Result<(), PdfError> {
        if self.commands.len() >= self.max {
            return Err(PdfError::Limit(format!(
                "draw commands exceed the limit of {}",
                self.max
            )));
        }
        self.commands.push(command);
        Ok(())
    }

    fn segments(&mut self, segments: &[PathSegment]) -> Result<(), PdfError> {
        for segment in segments {
            let command = match *segment {
                PathSegment::Move(p) => DrawCommand::MoveTo(p),
                PathSegment::Line(p) => DrawCommand::LineTo(p),
                PathSegment::Cubic { c1, c2, end } => DrawCommand::CurveTo { c1, c2, end },
                PathSegment::Close => DrawCommand::ClosePath,
            };
            self.push(command)?;
        }
        Ok(())
    }

    fn glyphs(&mut self, glyphs: &[Glyph], font: &str, color: Rgb) -> Result<(), PdfError> {
        for glyph in glyphs {
            if let Some(outline) = &glyph.outline {
                self.push(DrawCommand::FillGlyph {
                    segments: glyph_path(glyph, outline),
                    color,
                })?;
            } else if has_text(glyph) {
                self.push(DrawCommand::FillText {
                    text: glyph.unicode.clone(),
                    x: glyph.x,
                    y: glyph.y,
                    font_size: glyph.font_size,
                    color,
                    font_name: font.to_string(),
                })?;
            }
        }
        Ok(())
    }
}
