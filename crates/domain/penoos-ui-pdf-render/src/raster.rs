//! A native CPU rasterizer for display lists, with no external crates.
//!
//! [`RasterCanvas`] implements [`Canvas2d`] over a straight-alpha RGBA8 buffer. Paths are
//! transformed to device space when they are recorded and curves are flattened there, to within
//! 0.25 device pixels. Fills are anti-aliased by 4x vertical subsampling: each pixel row is sampled
//! on four sub-scanlines, and each sub-scanline covers its spans exactly in x. Strokes are unions
//! of oriented polygons (segment quads, joins and caps) filled with the non-zero rule. The clip is
//! an 8-bit coverage mask, shared between saved states.
//!
//! Glyphs of embedded font programs are filled as paths, like any other path. Text without an
//! outline (standard-14 fonts, which have no program here) is a documented no-op in `fill_text`.
//! Images are drawn by `draw_image` from the decoded pixels registered with
//! [`RasterCanvas::set_image`]. They are sampled with the nearest neighbour, not interpolated.

use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::Arc;

use penoos_ui_pdf_core::{
    DecodedImage, DisplayList, Document, FillRule, Limits, MAX_IMAGE_BYTES, Matrix, PdfError,
    Point, Rgb, decode_source, display_list_with_layers,
};

use crate::{Canvas2d, DrawCommand, ImageRef, commands, replay};

/// The largest pixel buffer, in pixels, that a canvas or a rendered page may allocate.
const MAX_PIXELS: u64 = 64 * 1024 * 1024;
/// Sub-scanlines per pixel row.
const SUBSAMPLES: usize = 4;
/// Maximum deviation of a flattened curve or round join from the true shape, in device pixels.
const FLATNESS: f64 = 0.25;
/// The most line segments one Bézier curve is flattened to.
const MAX_CURVE_SEGMENTS: usize = 1000;
const WHITE: Rgb = Rgb {
    r: 1.0,
    g: 1.0,
    b: 1.0,
};

/// A rendered page or canvas: `pixels` holds `width * height` RGBA8 pixels, row by row, top
/// row first, so `pixels.len() == 4 * width * height`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RasterImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Straight-alpha RGBA8 pixels.
    pub pixels: Vec<u8>,
}

/// The drawing state that `save` and `restore` push and pop.
#[derive(Clone)]
struct State {
    /// Device transform: user space to device pixels.
    ctm: Matrix,
    fill: Rgb,
    stroke: Rgb,
    line_width: f64,
    /// 0 butt, 1 round, 2 square.
    cap: u8,
    /// 0 miter, 1 round, 2 bevel.
    join: u8,
    miter_limit: f64,
    dash: Vec<f64>,
    dash_offset: f64,
    /// Per-pixel clip coverage, 255 inside. `None` means no clip.
    clip: Option<Arc<Vec<u8>>>,
}

impl State {
    fn new(base: Matrix) -> Self {
        Self {
            ctm: base,
            fill: Rgb::BLACK,
            stroke: Rgb::BLACK,
            line_width: 1.0,
            cap: 0,
            join: 0,
            miter_limit: 10.0,
            dash: Vec::new(),
            dash_offset: 0.0,
            clip: None,
        }
    }
}

/// A subpath in device space. The first point is the subpath's start.
struct Subpath {
    points: Vec<Point>,
    closed: bool,
}

/// A straight edge with `y0 < y1`, `dir` the winding direction of the original edge.
#[derive(Clone, Copy)]
struct Edge {
    x0: f64,
    y0: f64,
    y1: f64,
    slope: f64,
    dir: i32,
}

impl Edge {
    fn new(a: Point, b: Point) -> Option<Edge> {
        if a.1 == b.1 {
            return None;
        }
        let (lo, hi, dir) = if a.1 < b.1 { (a, b, 1) } else { (b, a, -1) };
        Some(Edge {
            x0: lo.0,
            y0: lo.1,
            y1: hi.1,
            slope: (hi.0 - lo.0) / (hi.1 - lo.1),
            dir,
        })
    }
}

/// Stroke geometry in device pixels.
struct StrokeStyle {
    half: f64,
    cap: u8,
    join: u8,
    miter_limit: f64,
}

/// A CPU canvas that paints into an RGBA8 buffer.
///
/// Created with a base transform that maps user space to device pixels. Every `set_transform`
/// composes with the base, so a display list's CTMs, which are in default user space, paint at the
/// right place. The buffer starts transparent; [`RasterCanvas::clear`] paints a background.
pub struct RasterCanvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    base: Matrix,
    state: State,
    stack: Vec<State>,
    subpaths: Vec<Subpath>,
    /// Decoded images, by the `ImageRef` of the display-list item they came from.
    images: HashMap<usize, DecodedImage>,
}

impl RasterCanvas {
    /// A transparent `width` x `height` canvas whose `set_transform` composes with `base`.
    ///
    /// Fails with `PdfError::Limit` when the canvas would have more than 64M pixels.
    pub fn new(width: u32, height: u32, base: Matrix) -> Result<Self, PdfError> {
        let count = pixel_count(width, height)?;
        Ok(Self {
            width,
            height,
            pixels: vec![0; count * 4],
            base,
            state: State::new(base),
            stack: Vec::new(),
            subpaths: Vec::new(),
            images: HashMap::new(),
        })
    }

    /// Width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Registers the decoded pixels of the image item `image`, so that `draw_image` paints them.
    pub fn set_image(&mut self, image: ImageRef, decoded: DecodedImage) {
        self.images.insert(image.0, decoded);
    }

    /// Paints every pixel opaque `color`.
    pub fn clear(&mut self, color: Rgb) {
        let px = [to_u8(color.r), to_u8(color.g), to_u8(color.b), 255];
        self.pixels = px.repeat(self.pixels.len() / 4);
    }

    /// Consumes the canvas and returns its pixels.
    pub fn into_image(self) -> RasterImage {
        RasterImage {
            width: self.width,
            height: self.height,
            pixels: self.pixels,
        }
    }

    /// A device-space point, or `None` when it is not finite.
    fn device(&self, p: Point) -> Option<Point> {
        let (x, y) = self.state.ctm.apply(p.0, p.1);
        (x.is_finite() && y.is_finite()).then_some((x, y))
    }

    /// The current point: the last point of an open subpath, or the start of a closed one.
    fn current_point(&self) -> Option<Point> {
        match self.subpaths.last() {
            Some(s) if !s.closed => s.points.last().copied(),
            Some(s) => s.points.first().copied(),
            None => None,
        }
    }

    /// The open subpath to extend, starting a new one at `fallback` when there is none.
    fn open_subpath(&mut self, fallback: Point) -> &mut Vec<Point> {
        if !matches!(self.subpaths.last(), Some(s) if !s.closed) {
            let start = self.subpaths.last().map_or(fallback, |s| s.points[0]);
            self.subpaths.push(Subpath {
                points: vec![start],
                closed: false,
            });
        }
        let last = self.subpaths.len() - 1;
        &mut self.subpaths[last].points
    }

    /// The user-to-device scale of the current transform, for line widths and dashes.
    fn scale(&self) -> f64 {
        let m = self.state.ctm;
        (m.a * m.d - m.b * m.c).abs().sqrt()
    }

    /// Fills `edges` with `rule` in `color`, multiplied by the clip mask, with source-over blending.
    fn paint(&mut self, edges: Vec<Edge>, rule: FillRule, color: Rgb) {
        let width = self.width as usize;
        let height = self.height as usize;
        let clip = self.state.clip.clone();
        let src = [unit(color.r), unit(color.g), unit(color.b)];
        let pixels = &mut self.pixels;
        rasterize(
            edges,
            rule,
            width,
            height,
            &mut |y: usize, lo: usize, cov: &[f32]| {
                for (i, &c) in cov.iter().enumerate() {
                    let index = y * width + lo + i;
                    let mut a = c.min(1.0);
                    if let Some(mask) = clip.as_deref() {
                        a *= f32::from(mask[index]) / 255.0;
                    }
                    if a > 0.0 {
                        blend(&mut pixels[index * 4..index * 4 + 4], src, a);
                    }
                }
            },
        );
    }

    /// The device-space outlines of the current stroke.
    fn stroke_polygons(&self) -> Vec<Vec<Point>> {
        let state = &self.state;
        let scale = self.scale();
        // A line width of zero means the thinnest line, one device pixel.
        let width = if state.line_width > 0.0 {
            state.line_width * scale
        } else {
            1.0
        };
        let style = StrokeStyle {
            half: width / 2.0,
            cap: state.cap,
            join: state.join,
            miter_limit: state.miter_limit,
        };
        let mut polygons = Vec::new();
        if style.half.is_nan() || style.half <= 0.0 {
            return polygons;
        }
        let dash: Vec<f64> = state.dash.iter().map(|d| d * scale).collect();
        let dashed = dash.iter().sum::<f64>() > 0.0;
        // An odd-length pattern repeats once to give an even on/off count.
        let pattern: Vec<f64> = if dash.len() % 2 == 1 {
            dash.iter().chain(dash.iter()).copied().collect()
        } else {
            dash
        };
        let offset = state.dash_offset * scale;
        for sub in &self.subpaths {
            if dashed {
                for piece in dash_pieces(&sub.points, sub.closed, &pattern, offset) {
                    stroke_polyline(&piece, false, &style, &mut polygons);
                }
            } else {
                stroke_polyline(&sub.points, sub.closed, &style, &mut polygons);
            }
        }
        polygons
    }
}

impl Canvas2d for RasterCanvas {
    fn save(&mut self) {
        self.stack.push(self.state.clone());
    }

    fn restore(&mut self) {
        if let Some(state) = self.stack.pop() {
            self.state = state;
        }
    }

    fn set_transform(&mut self, m: Matrix) {
        self.state.ctm = m.then(self.base);
    }

    fn begin_path(&mut self) {
        self.subpaths.clear();
    }

    fn move_to(&mut self, p: Point) {
        if let Some(q) = self.device(p) {
            self.subpaths.push(Subpath {
                points: vec![q],
                closed: false,
            });
        }
    }

    fn line_to(&mut self, p: Point) {
        if let Some(q) = self.device(p) {
            self.open_subpath(q).push(q);
        }
    }

    fn bezier_curve_to(&mut self, c1: Point, c2: Point, end: Point) {
        let (Some(d1), Some(d2), Some(de)) = (self.device(c1), self.device(c2), self.device(end))
        else {
            return;
        };
        let start = self.current_point().unwrap_or(d1);
        let segments = curve_segments(start, d1, d2, de);
        let points = self.open_subpath(start);
        for i in 1..=segments {
            points.push(cubic_point(start, d1, d2, de, i as f64 / segments as f64));
        }
    }

    fn close_path(&mut self) {
        if let Some(s) = self.subpaths.last_mut() {
            s.closed = true;
        }
    }

    fn fill(&mut self, rule: FillRule) {
        let edges = polygon_edges(self.subpaths.iter().map(|s| s.points.as_slice()));
        self.paint(edges, rule, self.state.fill);
    }

    fn stroke(&mut self) {
        let polygons = self.stroke_polygons();
        let edges = polygon_edges(polygons.iter().map(Vec::as_slice));
        self.paint(edges, FillRule::NonZero, self.state.stroke);
    }

    fn clip(&mut self, rule: FillRule) {
        let width = self.width as usize;
        let height = self.height as usize;
        let edges = polygon_edges(self.subpaths.iter().map(|s| s.points.as_slice()));
        let old = self.state.clip.clone();
        let mut mask = vec![0u8; width * height];
        rasterize(
            edges,
            rule,
            width,
            height,
            &mut |y: usize, lo: usize, cov: &[f32]| {
                for (i, &c) in cov.iter().enumerate() {
                    let index = y * width + lo + i;
                    let mut m = (c.min(1.0) * 255.0).round() as u8;
                    if let Some(old) = old.as_deref() {
                        m = ((u16::from(m) * u16::from(old[index]) + 127) / 255) as u8;
                    }
                    mask[index] = m;
                }
            },
        );
        self.state.clip = Some(Arc::new(mask));
    }

    fn set_fill_style(&mut self, color: Rgb) {
        self.state.fill = color;
    }

    fn set_stroke_style(&mut self, color: Rgb) {
        self.state.stroke = color;
    }

    fn set_line_width(&mut self, width: f64) {
        self.state.line_width = width;
    }

    fn set_line_cap(&mut self, cap: &str) {
        self.state.cap = match cap {
            "round" => 1,
            "square" => 2,
            _ => 0,
        };
    }

    fn set_line_join(&mut self, join: &str) {
        self.state.join = match join {
            "round" => 1,
            "bevel" => 2,
            _ => 0,
        };
    }

    fn set_miter_limit(&mut self, limit: f64) {
        self.state.miter_limit = limit;
    }

    fn set_line_dash(&mut self, segments: &[f64]) {
        let valid = segments.iter().all(|d| d.is_finite() && *d >= 0.0);
        self.state.dash = if valid { segments.to_vec() } else { Vec::new() };
    }

    fn set_line_dash_offset(&mut self, offset: f64) {
        self.state.dash_offset = offset;
    }

    /// Font size and name are recorded by the display list only. Glyphs with an outline are drawn
    /// as `FillGlyph` paths and never reach this call.
    fn set_font(&mut self, _size: f64, _name: &str) {}

    /// Text without an embedded outline is not rasterized: standard-14 text has no program to draw
    /// from, so this is a no-op.
    fn fill_text(&mut self, _text: &str, _x: f64, _y: f64) {}

    /// Draws the image registered for `image` into the unit square of the current transform. A
    /// stencil mask is filled with the fill colour. An image that was never registered draws
    /// nothing.
    fn draw_image(&mut self, image: ImageRef, _width: u32, _height: u32) {
        let Some(decoded) = self.images.get(&image.0) else {
            return;
        };
        let clip = self.state.clip.clone();
        paint_image(
            &mut self.pixels,
            self.width,
            self.height,
            clip.as_deref().map(Vec::as_slice),
            decoded,
            self.state.ctm,
            self.state.fill,
        );
    }
}

/// Source-over paints `image` through the unit square of `ctm`, which maps user space to device
/// pixels. Each device pixel centre is mapped back into the image and takes its nearest sample,
/// so the image is not interpolated. Pixels outside the square, or where the clip is zero, are
/// left alone.
fn paint_image(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    clip: Option<&[u8]>,
    image: &DecodedImage,
    ctm: Matrix,
    fill: Rgb,
) {
    let det = ctm.a * ctm.d - ctm.b * ctm.c;
    if !det.is_finite() || det.abs() < 1e-12 {
        return;
    }
    let inverse = Matrix::new(
        ctm.d / det,
        -ctm.b / det,
        -ctm.c / det,
        ctm.a / det,
        (ctm.c * ctm.f - ctm.d * ctm.e) / det,
        (ctm.b * ctm.e - ctm.a * ctm.f) / det,
    );
    let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(x, y)| ctm.apply(x, y));
    let min_x = corners.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let max_x = corners
        .iter()
        .map(|p| p.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = corners.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_y = corners
        .iter()
        .map(|p| p.1)
        .fold(f64::NEG_INFINITY, f64::max);
    if !(min_x.is_finite() && max_x.is_finite() && min_y.is_finite() && max_y.is_finite()) {
        return;
    }
    let x0 = min_x.floor().clamp(0.0, f64::from(width)) as usize;
    let x1 = max_x.ceil().clamp(0.0, f64::from(width)) as usize;
    let y0 = min_y.floor().clamp(0.0, f64::from(height)) as usize;
    let y1 = max_y.ceil().clamp(0.0, f64::from(height)) as usize;

    let (iw, ih) = (image.width as usize, image.height as usize);
    let nc = usize::from(image.components);
    let fill_src = [unit(fill.r), unit(fill.g), unit(fill.b)];
    if iw == 0 || ih == 0 {
        return;
    }
    for py in y0..y1 {
        for px in x0..x1 {
            let (u, v) = inverse.apply(px as f64 + 0.5, py as f64 + 0.5);
            if !((0.0..1.0).contains(&u) && (0.0..1.0).contains(&v)) {
                continue;
            }
            let col = ((u * iw as f64) as usize).min(iw - 1);
            let row = (((1.0 - v) * ih as f64) as usize).min(ih - 1);
            let sample = row * iw + col;
            let index = py * width as usize + px;
            let clip_cover = clip.map_or(1.0, |m| f32::from(m[index]) / 255.0);
            let (src, alpha) = if image.is_mask {
                let Some(&a) = image.data.get(sample) else {
                    continue;
                };
                (fill_src, f32::from(a) / 255.0)
            } else {
                let Some(p) = image.data.get(sample * nc..sample * nc + nc) else {
                    continue;
                };
                let src = [
                    unit(f64::from(p[0]) / 255.0),
                    unit(f64::from(p[1]) / 255.0),
                    unit(f64::from(p[2]) / 255.0),
                ];
                let a = if nc == 4 {
                    f32::from(p[3]) / 255.0
                } else {
                    1.0
                };
                (src, a)
            };
            let a = alpha * clip_cover;
            if a > 0.0 {
                blend(&mut pixels[index * 4..index * 4 + 4], src, a);
            }
        }
    }
}

/// Renders one page of `doc` at `scale` device pixels per PDF point, on a white background.
///
/// The image is the media box, rotated by `/Rotate` (clockwise), and is `round(width * scale)`
/// by `round(height * scale)` pixels, at least 1 by 1. Glyphs of embedded fonts, paths and images
/// are drawn; standard-14 text is not yet. Images are decoded with `penoos_ui_pdf_core::decode_source`.
/// An image the decoder does not support, such as JPEG 2000 or a malformed one, is left out and the
/// rest of the page is drawn.
///
/// Fails with `PdfError::Invalid` for a non-positive scale or an empty media box, and with
/// `PdfError::Limit` when the image would have more than 64M pixels, the display list exceeds
/// `limits`, an image is over `limits.max_image_pixels`, or the page's decoded images exceed
/// `MAX_IMAGE_BYTES` in total.
pub fn render_page(
    doc: &Document<'_>,
    page: usize,
    scale: f64,
    limits: &Limits,
) -> Result<RasterImage, PdfError> {
    render_page_with_layers(doc, page, scale, limits, &[])
}

/// [`render_page`] with the layer visibility `layer_visible`, in the order of
/// [`Document::layers`]. Layers past the end of the slice keep their default visibility. See
/// `penoos_ui_pdf_core::display_list_with_layers`. Fails when `doc` is a sparse document that
/// refused a read of an unloaded range (see `Document::missing_ranges`).
pub fn render_page_with_layers(
    doc: &Document<'_>,
    page: usize,
    scale: f64,
    limits: &Limits,
    layer_visible: &[bool],
) -> Result<RasterImage, PdfError> {
    let frame = PageFrame::new(doc, page, scale)?;
    let list = display_list_with_layers(doc, page, limits, layer_visible)?;
    let draw = commands(&list, limits)?;
    let mut canvas = RasterCanvas::new(frame.width, frame.height, frame.base)?;
    canvas.clear(WHITE);
    decode_images(doc, &list, &draw, limits, &mut canvas)?;
    replay(&draw, &mut canvas);
    // A read of a byte that a sparse document does not have is refused, and the page would be drawn
    // without it. Fail instead, so the caller loads the range and renders again.
    if let Some(range) = doc.missing_ranges().first() {
        return Err(PdfError::Invalid(format!(
            "range not loaded at offset {}",
            range.start
        )));
    }
    Ok(canvas.into_image())
}

/// The size in pixels of `page` at `scale`, exactly as [`render_page`] would produce it. Nothing is
/// drawn, so a caller can check a memory budget before it rasterizes. Fails as `render_page` does
/// for a bad scale, an empty media box, or a page over the pixel limit.
pub fn page_pixel_size(
    doc: &Document<'_>,
    page: usize,
    scale: f64,
) -> Result<(u32, u32), PdfError> {
    let frame = PageFrame::new(doc, page, scale)?;
    Ok((frame.width, frame.height))
}

/// The output size of one page at a scale, and the transform from page space to output pixels.
struct PageFrame {
    width: u32,
    height: u32,
    base: Matrix,
}

impl PageFrame {
    fn new(doc: &Document<'_>, page: usize, scale: f64) -> Result<Self, PdfError> {
        if !(scale.is_finite() && scale > 0.0) {
            return Err(PdfError::Invalid(format!(
                "render scale {scale} is not a positive number"
            )));
        }
        let info = doc.page(page)?;
        let [x0, y0, x1, y1] = info.media_box;
        let (pw, ph) = (x1 - x0, y1 - y0);
        if !(pw > 0.0 && ph > 0.0 && pw.is_finite() && ph.is_finite()) {
            return Err(PdfError::Invalid(format!(
                "page {page} has an empty media box"
            )));
        }
        let (uw, uh) = (pw * scale, ph * scale);
        // Quarter turns clockwise, from `/Rotate` rounded to the nearest 90 degrees.
        let quarter = ((info.rotate.rem_euclid(360) + 45) / 90) % 4;
        let (width, height) = if quarter % 2 == 0 { (uw, uh) } else { (uh, uw) };
        let width = width.round().max(1.0);
        let height = height.round().max(1.0);
        if width * height > MAX_PIXELS as f64 {
            return Err(PdfError::Limit(format!(
                "page {page} renders to {width} x {height} pixels, over the limit of {MAX_PIXELS}"
            )));
        }

        // Flip the y axis onto the top of the unrotated page, then turn it.
        let unrotated = Matrix::new(scale, 0.0, 0.0, -scale, -x0 * scale, y1 * scale);
        let turn = match quarter {
            1 => Matrix::new(0.0, 1.0, -1.0, 0.0, uh, 0.0),
            2 => Matrix::new(-1.0, 0.0, 0.0, -1.0, uw, uh),
            3 => Matrix::new(0.0, -1.0, 1.0, 0.0, 0.0, uw),
            _ => Matrix::IDENTITY,
        };
        Ok(Self {
            width: width as u32,
            height: height as u32,
            base: unrotated.then(turn),
        })
    }
}

/// Decodes the image of each `DrawImage` command and registers it with `canvas`.
fn decode_images(
    doc: &Document<'_>,
    list: &DisplayList,
    draw: &[DrawCommand],
    limits: &Limits,
    canvas: &mut RasterCanvas,
) -> Result<(), PdfError> {
    let mut total = 0usize;
    for command in draw {
        let DrawCommand::DrawImage { data, .. } = command else {
            continue;
        };
        let Some(source) = data.source(list) else {
            continue;
        };
        match decode_source(doc, source, limits) {
            Ok(image) => {
                total += image.data.len();
                if total > MAX_IMAGE_BYTES {
                    return Err(PdfError::Limit(format!(
                        "the page's images exceed {MAX_IMAGE_BYTES} decoded bytes"
                    )));
                }
                canvas.set_image(*data, image);
            }
            Err(PdfError::Limit(message)) => return Err(PdfError::Limit(message)),
            Err(PdfError::Invalid(_) | PdfError::PasswordRequired) => {}
        }
    }
    Ok(())
}

/// The pixel count of a `width` x `height` canvas, refused above the limit.
fn pixel_count(width: u32, height: u32) -> Result<usize, PdfError> {
    let count = u64::from(width) * u64::from(height);
    if count > MAX_PIXELS {
        return Err(PdfError::Limit(format!(
            "{width} x {height} pixels exceed the limit of {MAX_PIXELS}"
        )));
    }
    Ok(count as usize)
}

fn unit(c: f64) -> f32 {
    c.clamp(0.0, 1.0) as f32
}

fn to_u8(c: f64) -> u8 {
    (c.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Source-over blends `src` with coverage `a` into the straight-alpha pixel `px`.
fn blend(px: &mut [u8], src: [f32; 3], a: f32) {
    let da = f32::from(px[3]) / 255.0;
    let out_a = a + da * (1.0 - a);
    if out_a <= 0.0 {
        return;
    }
    for (c, &s) in src.iter().enumerate() {
        let d = f32::from(px[c]) / 255.0;
        let out = (s * a + d * da * (1.0 - a)) / out_a;
        px[c] = (out * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    px[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

/// Edges of closed polygons; the last point joins back to the first.
fn polygon_edges<'a>(polygons: impl Iterator<Item = &'a [Point]>) -> Vec<Edge> {
    let mut edges = Vec::new();
    for poly in polygons {
        let n = poly.len();
        for i in 0..n {
            edges.extend(Edge::new(poly[i], poly[(i + 1) % n]));
        }
    }
    edges
}

/// Calls `emit(y, lo, coverage)` for each pixel row with coverage, where `coverage[i]` is the
/// coverage of pixel `(lo + i, y)` in `0.0..=1.0`. Rows are visited top to bottom.
fn rasterize(
    mut edges: Vec<Edge>,
    rule: FillRule,
    width: usize,
    height: usize,
    emit: &mut dyn FnMut(usize, usize, &[f32]),
) {
    if width == 0 || height == 0 || edges.is_empty() {
        return;
    }
    edges.sort_by(|a, b| a.y0.total_cmp(&b.y0));
    let top = edges[0].y0.floor().max(0.0) as usize;
    let bottom = edges
        .iter()
        .map(|e| e.y1)
        .fold(f64::MIN, f64::max)
        .ceil()
        .clamp(0.0, height as f64) as usize;

    let mut acc = vec![0f32; width];
    let mut active: Vec<Edge> = Vec::new();
    let mut next = 0;
    let mut crossings: Vec<(f64, i32)> = Vec::new();
    let weight = 1.0 / SUBSAMPLES as f64;
    for y in top.min(height)..bottom {
        let row_top = y as f64;
        while next < edges.len() && edges[next].y0 < row_top + 1.0 {
            active.push(edges[next]);
            next += 1;
        }
        active.retain(|e| e.y1 > row_top);
        if active.is_empty() {
            continue;
        }
        let (mut lo, mut hi) = (width, 0);
        for s in 0..SUBSAMPLES {
            let ys = row_top + (s as f64 + 0.5) / SUBSAMPLES as f64;
            crossings.clear();
            for e in &active {
                if e.y0 <= ys && ys < e.y1 {
                    crossings.push((e.x0 + (ys - e.y0) * e.slope, e.dir));
                }
            }
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut winding, mut count, mut inside, mut start) = (0i32, 0usize, false, 0.0);
            for &(x, dir) in &crossings {
                winding += dir;
                count += 1;
                let now = match rule {
                    FillRule::NonZero => winding != 0,
                    FillRule::EvenOdd => count % 2 == 1,
                };
                if now && !inside {
                    start = x;
                } else if inside && !now {
                    add_span(&mut acc, start, x, weight, &mut lo, &mut hi);
                }
                inside = now;
            }
        }
        if lo < hi {
            emit(y, lo, &acc[lo..hi]);
            acc[lo..hi].fill(0.0);
        }
    }
}

/// Adds the coverage of the span `[xa, xb)` to `acc`, weighted, with exact fractions at the ends.
fn add_span(acc: &mut [f32], xa: f64, xb: f64, weight: f64, lo: &mut usize, hi: &mut usize) {
    let xa = xa.max(0.0);
    let xb = xb.min(acc.len() as f64);
    if xa >= xb {
        return;
    }
    let first = xa.floor() as usize;
    let end = (xb.ceil() as usize).min(acc.len());
    for (i, cell) in acc.iter_mut().enumerate().take(end).skip(first) {
        let l = xa.max(i as f64);
        let r = xb.min(i as f64 + 1.0);
        if r > l {
            *cell += ((r - l) * weight) as f32;
        }
    }
    *lo = (*lo).min(first);
    *hi = (*hi).max(end);
}

/// Pushes a polygon oriented counter-clockwise. Stroke parts are all oriented this way, so their
/// union is the non-zero fill.
fn push_oriented(out: &mut Vec<Vec<Point>>, mut poly: Vec<Point>) {
    let area = signed_area(&poly);
    if area.abs() < 1e-12 {
        return;
    }
    if area < 0.0 {
        poly.reverse();
    }
    out.push(poly);
}

fn signed_area(poly: &[Point]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0
}

fn dist(a: Point, b: Point) -> f64 {
    norm(sub(b, a))
}

fn norm(v: Point) -> f64 {
    v.0.hypot(v.1)
}

fn add(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}

fn scale(a: Point, s: f64) -> Point {
    (a.0 * s, a.1 * s)
}

fn unit_vector(a: Point, b: Point) -> Point {
    let len = dist(a, b);
    scale(sub(b, a), 1.0 / len)
}

/// The left normal of a unit direction.
fn perp(d: Point) -> Point {
    (-d.1, d.0)
}

/// Removes consecutive points that coincide.
fn dedupe(points: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(points.len());
    for &p in points {
        match out.last() {
            Some(&q) if dist(q, p) <= 1e-9 => {}
            _ => out.push(p),
        }
    }
    out
}

/// A polygon approximating a circle to within `FLATNESS`.
fn circle(c: Point, r: f64) -> Vec<Point> {
    let step = if r > FLATNESS {
        2.0 * (1.0 - FLATNESS / r).acos()
    } else {
        PI / 4.0
    };
    let n = ((2.0 * PI) / step).ceil().clamp(8.0, 256.0) as usize;
    (0..n)
        .map(|i| {
            let t = 2.0 * PI * i as f64 / n as f64;
            (c.0 + r * t.cos(), c.1 + r * t.sin())
        })
        .collect()
}

/// Appends the stroke outline of one polyline to `out`.
///
/// Each segment is a quad, each interior vertex a join, and each open end a cap. A polyline of one
/// point (after removing repeats) is a dot, drawn only by round and square caps.
fn stroke_polyline(points: &[Point], closed: bool, style: &StrokeStyle, out: &mut Vec<Vec<Point>>) {
    let mut pts = dedupe(points);
    if closed && pts.len() > 1 && dist(pts[0], pts[pts.len() - 1]) <= 1e-9 {
        pts.pop();
    }
    let h = style.half;
    let n = pts.len();
    if n == 0 {
        return;
    }
    if n == 1 {
        let p = pts[0];
        match style.cap {
            1 => out.push(circle(p, h)),
            2 => push_oriented(
                out,
                vec![
                    (p.0 - h, p.1 - h),
                    (p.0 + h, p.1 - h),
                    (p.0 + h, p.1 + h),
                    (p.0 - h, p.1 + h),
                ],
            ),
            _ => {}
        }
        return;
    }
    let m = if closed { n } else { n - 1 };
    let dirs: Vec<Point> = (0..m)
        .map(|i| unit_vector(pts[i], pts[(i + 1) % n]))
        .collect();
    for (i, &d) in dirs.iter().enumerate() {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let nrm = scale(perp(d), h);
        push_oriented(
            out,
            vec![add(a, nrm), add(b, nrm), sub(b, nrm), sub(a, nrm)],
        );
    }
    for (v, &p) in pts.iter().enumerate() {
        let (incoming, outgoing) = if closed {
            ((v + n - 1) % n, v)
        } else if v == 0 || v + 1 == n {
            continue;
        } else {
            (v - 1, v)
        };
        join(p, dirs[incoming], dirs[outgoing], style, out);
    }
    if !closed {
        cap(pts[0], scale(dirs[0], -1.0), style, out);
        cap(pts[n - 1], dirs[m - 1], style, out);
    }
}

/// The join at `p` between a segment with direction `d0` and one with direction `d1`.
fn join(p: Point, d0: Point, d1: Point, style: &StrokeStyle, out: &mut Vec<Vec<Point>>) {
    let cross = d0.0 * d1.1 - d0.1 * d1.0;
    let dot = d0.0 * d1.0 + d0.1 * d1.1;
    if cross.abs() < 1e-12 && dot > 0.0 {
        return;
    }
    if style.join == 1 {
        out.push(circle(p, style.half));
        return;
    }
    // The outer side of the turn: a left turn (positive cross) bends toward the right.
    let side = if cross > 0.0 { -1.0 } else { 1.0 };
    let n0 = scale(perp(d0), style.half * side);
    let n1 = scale(perp(d1), style.half * side);
    let miter_ok =
        style.join == 0 && 1.0 + dot > 1e-12 && (2.0 / (1.0 + dot)).sqrt() <= style.miter_limit;
    if miter_ok {
        let tip = add(p, scale(add(n0, n1), 1.0 / (1.0 + dot)));
        push_oriented(out, vec![p, add(p, n0), tip, add(p, n1)]);
    } else {
        push_oriented(out, vec![p, add(p, n0), add(p, n1)]);
    }
}

/// The cap at an open end `p`, extending in direction `outward` (a unit vector).
fn cap(p: Point, outward: Point, style: &StrokeStyle, out: &mut Vec<Vec<Point>>) {
    match style.cap {
        1 => out.push(circle(p, style.half)),
        2 => {
            let nrm = scale(perp(outward), style.half);
            let ext = scale(outward, style.half);
            push_oriented(
                out,
                vec![
                    add(p, nrm),
                    sub(p, nrm),
                    add(sub(p, nrm), ext),
                    add(add(p, nrm), ext),
                ],
            );
        }
        _ => {}
    }
}

/// Splits a polyline into its "on" dash pieces. `pattern` has an even, non-empty length and a
/// positive sum; `offset` is the phase at the start of the polyline.
fn dash_pieces(points: &[Point], closed: bool, pattern: &[f64], offset: f64) -> Vec<Vec<Point>> {
    let mut poly = dedupe(points);
    if poly.len() < 2 {
        return vec![poly];
    }
    if closed {
        poly.push(poly[0]);
    }
    let total: f64 = pattern.iter().sum();
    let mut phase = offset.rem_euclid(total);
    let mut idx = 0;
    let mut steps = 0;
    while steps < pattern.len() && phase >= pattern[idx] {
        phase -= pattern[idx];
        idx = (idx + 1) % pattern.len();
        steps += 1;
    }
    let mut on = idx % 2 == 0;
    let mut remaining = pattern[idx] - phase;
    let mut pieces = Vec::new();
    let mut cur: Vec<Point> = if on { vec![poly[0]] } else { Vec::new() };
    for seg in poly.windows(2) {
        let (a, b) = (seg[0], seg[1]);
        let len = dist(a, b);
        let mut pos = 0.0;
        loop {
            let room = len - pos;
            if remaining > room {
                remaining -= room;
                if on {
                    cur.push(b);
                }
                break;
            }
            pos += remaining;
            let t = if len > 0.0 { pos / len } else { 1.0 };
            let p = add(a, scale(sub(b, a), t));
            if on {
                cur.push(p);
                pieces.push(std::mem::take(&mut cur));
            } else {
                cur = vec![p];
            }
            on = !on;
            idx = (idx + 1) % pattern.len();
            remaining = pattern[idx];
        }
    }
    if on && cur.len() >= 2 {
        pieces.push(cur);
    }
    pieces
}

/// The number of line segments a cubic is flattened to within `FLATNESS`.
fn curve_segments(p0: Point, c1: Point, c2: Point, p3: Point) -> usize {
    let second = |a: Point, b: Point, c: Point| norm(add(sub(a, scale(b, 2.0)), c));
    let dd = second(p0, c1, c2).max(second(c1, c2, p3));
    let n = (0.75 * dd / FLATNESS).sqrt().ceil();
    (n as usize).clamp(1, MAX_CURVE_SEGMENTS)
}

fn cubic_point(p0: Point, c1: Point, c2: Point, p3: Point, t: f64) -> Point {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (
        a * p0.0 + b * c1.0 + c * c2.0 + d * p3.0,
        a * p0.1 + b * c1.1 + c * c2.1 + d * p3.1,
    )
}
