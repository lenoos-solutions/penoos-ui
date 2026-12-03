//! The display list: the drawing operations of one page, built once and replayed at any zoom.
//!
//! [`display_list`] interprets the page content stream and its Form XObjects. Painting, clipping,
//! text and image operators become [`DisplayItem`]s in user space, each with the CTM that was
//! active when the operator ran. A target maps the list to pixels or to a canvas, so the same list
//! serves every zoom level and target. `Save` and `Restore` items keep the graphics-state stack
//! balanced for the replayer.
//!
//! Limits (see [`Limits`]): operators per page, display items, Form XObject nesting, graphics
//! state depth and marked-content depth fail the page with `PdfError::Limit`. A Form XObject that
//! draws itself is refused (counted in [`DisplayList::refused_forms`]), and an unknown operator
//! or a malformed operand list is skipped (counted), so neither fails the page.
//!
//! Optional content (layers) is applied while the page is interpreted: painting inside a hidden
//! `/OC` block is not recorded (see [`display_list_with_layers`]).

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use crate::content::{ContentLexer, Item, Operation};
use crate::doc_layers::OptionalContent;
use crate::font::Font;
use crate::graphics::{ColorSpace, ColorState, GState, LineStyle, Matrix, Rgb};
use crate::object::{Dict, ObjRef, Object, Stream};
use crate::outline::Outline;
use crate::{Document, Limits, PdfError};

/// A point in user space.
pub type Point = (f64, f64);

/// The rule that decides which points are inside a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRule {
    /// The non-zero winding rule.
    NonZero,
    /// The even-odd rule.
    EvenOdd,
}

/// One segment of a path.
#[derive(Clone, Debug, PartialEq)]
pub enum PathSegment {
    /// Starts a subpath.
    Move(Point),
    /// A straight line to a point.
    Line(Point),
    /// A cubic Bézier curve with two control points and an end point.
    Cubic {
        /// First control point.
        c1: Point,
        /// Second control point.
        c2: Point,
        /// End point.
        end: Point,
    },
    /// Closes the current subpath.
    Close,
}

/// Which painting operations apply to a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paint {
    /// Fill rule, used when `fill` is set.
    pub rule: FillRule,
    /// Whether the path is filled.
    pub fill: bool,
    /// Whether the path is stroked.
    pub stroke: bool,
}

/// One glyph of a text-showing operator.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    /// The character code in the string.
    pub code: u32,
    /// The Unicode text of the glyph, empty when unknown.
    pub unicode: String,
    /// Glyph origin in user space, before the CTM (after the text matrix and rise).
    pub x: f64,
    /// Glyph origin, vertical component.
    pub y: f64,
    /// Horizontal advance along the baseline, in user space, with spacing and scaling applied.
    pub advance: f64,
    /// Glyph height in user space (font size times the vertical scale of the text matrix).
    pub font_size: f64,
    /// Glyph width in user space, without character or word spacing.
    pub width: f64,
    /// Text rendering matrix in user space, excluding the CTM.
    pub matrix: Matrix,
    /// The glyph outline in font units (divide by `units_per_em` for em units), from the
    /// embedded font program. `None` for fonts without one.
    pub outline: Option<Arc<Outline>>,
}

/// Where an image's samples come from.
#[derive(Clone, Debug, PartialEq)]
pub enum ImageSource {
    /// An image XObject, by its resource name, and its object when it is an indirect object.
    XObject {
        /// Resource name, such as `Im0`.
        name: String,
        /// The image stream's object reference.
        object: Option<ObjRef>,
    },
    /// An inline image: its dictionary and its encoded data, as written in the content stream.
    Inline {
        /// The inline image dictionary.
        dict: Dict,
        /// The data exactly as in the content stream, encoded by the filters in the dictionary.
        data: Vec<u8>,
    },
}

/// One drawing operation of a page.
#[derive(Clone, Debug, PartialEq)]
pub enum DisplayItem {
    /// Pushes the graphics state (`q`).
    Save,
    /// Pops the graphics state (`Q`).
    Restore,
    /// A path painted by `S`, `f`, `B` and their variants.
    Path {
        /// The path segments in user space.
        segments: Vec<PathSegment>,
        /// Fill and stroke choices.
        paint: Paint,
        /// The fill colour in RGB, in effect when the path was painted.
        fill_color: Rgb,
        /// The stroke colour in RGB, in effect when the path was painted.
        stroke_color: Rgb,
        /// The line style, for stroked paths.
        line: LineStyle,
        /// The CTM at the time of painting.
        ctm: Matrix,
    },
    /// A clipping path, applied after the path operator that followed `W` or `W*`.
    Clip {
        /// The clipping path segments in user space.
        segments: Vec<PathSegment>,
        /// The rule that decides the clipped area.
        rule: FillRule,
        /// The CTM at the time of clipping.
        ctm: Matrix,
    },
    /// The glyphs of one text-showing operator (`Tj`, `TJ`, `'` or `"`).
    Text {
        /// The glyphs, in drawing order.
        glyphs: Vec<Glyph>,
        /// The resource name of the font.
        font: String,
        /// The fill colour in RGB.
        fill_color: Rgb,
        /// The stroke colour in RGB.
        stroke_color: Rgb,
        /// Text rendering mode, 0 to 7 (3 is invisible text).
        render_mode: u8,
        /// The CTM at the time of showing.
        ctm: Matrix,
    },
    /// An image, from an XObject or inline.
    Image {
        /// Where the samples come from.
        source: ImageSource,
        /// Width in samples, from the dictionary (0 when absent).
        width: u32,
        /// Height in samples, from the dictionary (0 when absent).
        height: u32,
        /// The colour space name, if it is a name (abbreviations are expanded for inline images).
        color_space: Option<String>,
        /// The CTM at the time of painting. The image covers the unit square.
        ctm: Matrix,
        /// The fill colour in RGB in effect when painted. A stencil mask is painted with it.
        fill_color: Rgb,
    },
}

impl DisplayItem {
    /// Whether the item draws pixels or glyphs. Clips and state changes are kept even inside hidden
    /// optional content, because they apply after the block ends.
    fn paints(&self) -> bool {
        matches!(
            self,
            Self::Path { .. } | Self::Text { .. } | Self::Image { .. }
        )
    }
}

/// The display list of one page, with counts of what was skipped.
#[derive(Clone, Debug, PartialEq)]
pub struct DisplayList {
    /// Drawing items in painting order.
    pub items: Vec<DisplayItem>,
    /// The page media box `[x0, y0, x1, y1]`, in default user space.
    pub media_box: [f64; 4],
    /// Operators interpreted, including those in Form XObjects and inline images.
    pub operators: usize,
    /// Operators this crate does not implement (for example `sh` or `BX`-scoped unknowns).
    pub unknown_operators: usize,
    /// Operators skipped for a wrong or malformed operand list, or for a missing resource.
    pub skipped_operations: usize,
    /// Form XObjects refused because they were already being drawn (a reference cycle).
    pub refused_forms: usize,
}

/// Resolves an object: a reference is followed, anything else is copied.
pub(crate) fn resolve(doc: &Document<'_>, object: &Object) -> Option<Rc<Object>> {
    match object {
        Object::Ref(r) => doc.object(*r).ok(),
        other => Some(Rc::new(other.clone())),
    }
}

fn limit(what: &str, max: usize) -> PdfError {
    PdfError::Limit(format!("{what} exceeds the limit of {max}"))
}

/// Builds the display list of page `page` (zero-based), with each layer at its default visibility
/// from `/D`.
///
/// Fails with `PdfError::Limit` when the page exceeds `limits.max_ops_per_page`,
/// `limits.max_display_items`, `limits.max_form_depth`, `limits.max_gstate_depth`, or the
/// marked-content depth `limits.max_depth`. Malformed content is skipped rather than rejected.
pub fn display_list(
    doc: &Document<'_>,
    page: usize,
    limits: &Limits,
) -> Result<DisplayList, PdfError> {
    display_list_with_layers(doc, page, limits, &[])
}

/// Builds the display list of page `page` with the layer visibility `layer_visible`.
///
/// `layer_visible[i]` is the visibility of layer `i` in the order of [`Document::layers`]. Layers
/// past the end of the slice keep their default from `/D`. Marked content in `/OC` blocks and
/// Form XObjects with an `/OC` entry are not drawn while their group is off, and their text is not
/// extracted. Their state changes still apply. The layers are ignored when
/// `Limits::honor_optional_content` is false.
///
/// Fails as [`display_list`] does.
pub fn display_list_with_layers(
    doc: &Document<'_>,
    page: usize,
    limits: &Limits,
    layer_visible: &[bool],
) -> Result<DisplayList, PdfError> {
    let info = doc.page(page)?;
    let resources = info
        .resources
        .as_ref()
        .and_then(|r| resolve(doc, r))
        .unwrap_or_else(|| Rc::new(Object::Dict(Dict::new())));
    let content = page_content(doc, &info.dict, limits.max_stream_bytes)?;
    let oc = OptionalContent::new(doc, limits, layer_visible);
    let mut builder = Builder::new(doc, *limits, oc);
    builder.run(&content, &resources, 0)?;
    builder.close_saves()?;
    Ok(DisplayList {
        items: builder.items,
        media_box: info.media_box,
        operators: builder.operators,
        unknown_operators: builder.unknown_operators,
        skipped_operations: builder.skipped_operations,
        refused_forms: builder.refused_forms,
    })
}

/// The decoded page content: the `/Contents` stream, or the streams of its array, joined by
/// newlines.
fn page_content(doc: &Document<'_>, page: &Dict, max: usize) -> Result<Vec<u8>, PdfError> {
    let Some(contents) = page.get("Contents").and_then(|o| resolve(doc, o)) else {
        return Ok(Vec::new());
    };
    let streams: Vec<Rc<Object>> = match contents.as_array() {
        Some(items) => items.iter().filter_map(|item| resolve(doc, item)).collect(),
        None => vec![contents.clone()],
    };
    let mut out = Vec::new();
    for object in &streams {
        let Some(stream) = object.as_stream() else {
            continue;
        };
        let data = doc.stream_data(stream)?;
        if !out.is_empty() {
            out.push(b'\n');
        }
        if out.len() + data.len() > max {
            return Err(limit("page content bytes", max));
        }
        out.extend_from_slice(&data);
    }
    Ok(out)
}

/// The state a Form XObject must restore when it ends.
struct FormState {
    base: usize,
    path: Vec<PathSegment>,
    current: Option<Point>,
    start: Option<Point>,
    clip: Option<FillRule>,
    tm: Matrix,
    tlm: Matrix,
}

/// The interpreter state for one page.
struct Builder<'d, 'a> {
    doc: &'d Document<'a>,
    limits: Limits,
    items: Vec<DisplayItem>,
    gs: GState,
    stack: Vec<GState>,
    /// Stack depth at the start of the innermost Form XObject; `Q` never pops below it.
    base: usize,
    path: Vec<PathSegment>,
    current: Option<Point>,
    start: Option<Point>,
    pending_clip: Option<FillRule>,
    tm: Matrix,
    tlm: Matrix,
    marked: Vec<bool>,
    /// Number of open marked-content blocks that hide their content.
    hidden: usize,
    oc: OptionalContent,
    fonts: HashMap<u32, Rc<Font>>,
    fallback: Rc<Font>,
    forms: Vec<u32>,
    operators: usize,
    unknown_operators: usize,
    skipped_operations: usize,
    refused_forms: usize,
}

impl<'d, 'a> Builder<'d, 'a> {
    fn new(doc: &'d Document<'a>, limits: Limits, oc: OptionalContent) -> Self {
        Self {
            doc,
            limits,
            items: Vec::new(),
            gs: GState::default(),
            stack: Vec::new(),
            base: 0,
            path: Vec::new(),
            current: None,
            start: None,
            pending_clip: None,
            tm: Matrix::IDENTITY,
            tlm: Matrix::IDENTITY,
            marked: Vec::new(),
            hidden: 0,
            oc,
            fonts: HashMap::new(),
            fallback: Rc::new(Font::standard("Helvetica")),
            forms: Vec::new(),
            operators: 0,
            unknown_operators: 0,
            skipped_operations: 0,
            refused_forms: 0,
        }
    }

    fn run(&mut self, data: &[u8], res: &Rc<Object>, depth: usize) -> Result<(), PdfError> {
        let mut lexer = ContentLexer::new(data);
        while let Some(item) = lexer.next_item() {
            self.operators += 1;
            if self.operators > self.limits.max_ops_per_page {
                return Err(limit("operators per page", self.limits.max_ops_per_page));
            }
            match item {
                Item::InlineImage { dict, data } => self.inline_image(dict, data)?,
                Item::Op(op) => self.operator(op, res, depth)?,
            }
        }
        self.skipped_operations += lexer.skipped;
        Ok(())
    }

    fn close_saves(&mut self) -> Result<(), PdfError> {
        while !self.stack.is_empty() {
            self.stack.pop();
            self.push_item(DisplayItem::Restore)?;
        }
        Ok(())
    }

    fn push_item(&mut self, item: DisplayItem) -> Result<(), PdfError> {
        if self.hidden > 0 && item.paints() {
            return Ok(());
        }
        if self.items.len() >= self.limits.max_display_items {
            return Err(limit("display items", self.limits.max_display_items));
        }
        self.items.push(item);
        Ok(())
    }

    fn skip(&mut self) {
        self.skipped_operations += 1;
    }

    fn operator(
        &mut self,
        op: Operation<'_>,
        res: &Rc<Object>,
        depth: usize,
    ) -> Result<(), PdfError> {
        let ops = op.operands.as_slice();
        match op.name {
            b"q" => self.save()?,
            b"Q" => self.restore()?,
            b"cm" => match nums::<6>(ops) {
                Some(m) => {
                    self.gs.ctm = Matrix::new(m[0], m[1], m[2], m[3], m[4], m[5]).then(self.gs.ctm)
                }
                None => self.skip(),
            },
            b"w" => match one(ops) {
                Some(v) => self.gs.line.width = v,
                None => self.skip(),
            },
            b"J" => match one(ops) {
                Some(v) => self.gs.line.cap = v.clamp(0.0, 2.0) as u8,
                None => self.skip(),
            },
            b"j" => match one(ops) {
                Some(v) => self.gs.line.join = v.clamp(0.0, 2.0) as u8,
                None => self.skip(),
            },
            b"M" => match one(ops) {
                Some(v) => self.gs.line.miter_limit = v,
                None => self.skip(),
            },
            b"d" => match dash(ops) {
                Some((pattern, phase)) => {
                    self.gs.line.dash = pattern;
                    self.gs.line.dash_phase = phase;
                }
                None => self.skip(),
            },
            b"ri" | b"i" | b"BX" | b"EX" | b"d0" | b"d1" => {}
            b"gs" => self.ext_gstate(ops, res),
            b"m" => match nums::<2>(ops) {
                Some([x, y]) => self.move_to((x, y)),
                None => self.skip(),
            },
            b"l" => match nums::<2>(ops) {
                Some([x, y]) => self.line_to((x, y)),
                None => self.skip(),
            },
            b"c" => match nums::<6>(ops) {
                Some(v) => self.curve((v[0], v[1]), (v[2], v[3]), (v[4], v[5])),
                None => self.skip(),
            },
            b"v" => match nums::<4>(ops) {
                Some(v) => {
                    let c1 = self.current.unwrap_or((v[0], v[1]));
                    self.curve(c1, (v[0], v[1]), (v[2], v[3]));
                }
                None => self.skip(),
            },
            b"y" => match nums::<4>(ops) {
                Some(v) => self.curve((v[0], v[1]), (v[2], v[3]), (v[2], v[3])),
                None => self.skip(),
            },
            b"h" => self.close_path(),
            b"re" => match nums::<4>(ops) {
                Some([x, y, w, h]) => {
                    self.move_to((x, y));
                    self.line_to((x + w, y));
                    self.line_to((x + w, y + h));
                    self.line_to((x, y + h));
                    self.close_path();
                }
                None => self.skip(),
            },
            b"S" => self.paint(false, FillRule::NonZero, false, true)?,
            b"s" => self.paint(true, FillRule::NonZero, false, true)?,
            b"f" | b"F" => self.paint(false, FillRule::NonZero, true, false)?,
            b"f*" => self.paint(false, FillRule::EvenOdd, true, false)?,
            b"B" => self.paint(false, FillRule::NonZero, true, true)?,
            b"B*" => self.paint(false, FillRule::EvenOdd, true, true)?,
            b"b" => self.paint(true, FillRule::NonZero, true, true)?,
            b"b*" => self.paint(true, FillRule::EvenOdd, true, true)?,
            b"n" => self.paint(false, FillRule::NonZero, false, false)?,
            b"W" => self.pending_clip = Some(FillRule::NonZero),
            b"W*" => self.pending_clip = Some(FillRule::EvenOdd),
            b"g" => match one(ops) {
                Some(g) => self.set_color(false, ColorSpace::Gray, vec![g]),
                None => self.skip(),
            },
            b"G" => match one(ops) {
                Some(g) => self.set_color(true, ColorSpace::Gray, vec![g]),
                None => self.skip(),
            },
            b"rg" => match nums::<3>(ops) {
                Some(c) => self.set_color(false, ColorSpace::Rgb, c.to_vec()),
                None => self.skip(),
            },
            b"RG" => match nums::<3>(ops) {
                Some(c) => self.set_color(true, ColorSpace::Rgb, c.to_vec()),
                None => self.skip(),
            },
            b"k" => match nums::<4>(ops) {
                Some(c) => self.set_color(false, ColorSpace::Cmyk, c.to_vec()),
                None => self.skip(),
            },
            b"K" => match nums::<4>(ops) {
                Some(c) => self.set_color(true, ColorSpace::Cmyk, c.to_vec()),
                None => self.skip(),
            },
            b"cs" | b"CS" => match ops.first().and_then(Object::as_name) {
                Some(name) if ops.len() == 1 => {
                    let space = self.space_of(&Object::Name(name.to_vec()), res, 0);
                    let comps = space.initial();
                    self.set_color(op.name == b"CS", space, comps);
                }
                _ => self.skip(),
            },
            b"sc" | b"scn" => self.set_components(false, ops),
            b"SC" | b"SCN" => self.set_components(true, ops),
            b"BT" => {
                self.tm = Matrix::IDENTITY;
                self.tlm = Matrix::IDENTITY;
            }
            b"ET" => {}
            b"Tc" => match one(ops) {
                Some(v) => self.gs.text.char_spacing = v,
                None => self.skip(),
            },
            b"Tw" => match one(ops) {
                Some(v) => self.gs.text.word_spacing = v,
                None => self.skip(),
            },
            b"Tz" => match one(ops) {
                Some(v) => self.gs.text.scale = v / 100.0,
                None => self.skip(),
            },
            b"TL" => match one(ops) {
                Some(v) => self.gs.text.leading = v,
                None => self.skip(),
            },
            b"Ts" => match one(ops) {
                Some(v) => self.gs.text.rise = v,
                None => self.skip(),
            },
            b"Tr" => match one(ops) {
                Some(v) if (0.0..=7.0).contains(&v) => self.gs.text.render_mode = v as u8,
                _ => self.skip(),
            },
            b"Tf" => self.set_font(ops, res),
            b"Td" => match nums::<2>(ops) {
                Some([x, y]) => self.move_text(x, y),
                None => self.skip(),
            },
            b"TD" => match nums::<2>(ops) {
                Some([x, y]) => {
                    self.gs.text.leading = -y;
                    self.move_text(x, y);
                }
                None => self.skip(),
            },
            b"Tm" => match nums::<6>(ops) {
                Some(m) => {
                    self.tlm = Matrix::new(m[0], m[1], m[2], m[3], m[4], m[5]);
                    self.tm = self.tlm;
                }
                None => self.skip(),
            },
            b"T*" => self.next_line(),
            b"Tj" => match ops {
                [Object::Str(s)] => self.show(s)?,
                _ => self.skip(),
            },
            b"TJ" => match ops {
                [Object::Array(items)] => self.show_array(items)?,
                _ => self.skip(),
            },
            b"'" => match ops {
                [Object::Str(s)] => {
                    self.next_line();
                    self.show(s)?;
                }
                _ => self.skip(),
            },
            b"\"" => match ops {
                [aw, ac, Object::Str(s)] => match (aw.as_number(), ac.as_number()) {
                    (Some(aw), Some(ac)) => {
                        self.gs.text.word_spacing = aw;
                        self.gs.text.char_spacing = ac;
                        self.next_line();
                        self.show(s)?;
                    }
                    _ => self.skip(),
                },
                _ => self.skip(),
            },
            b"Do" => match ops.first().and_then(Object::as_name) {
                Some(name) if ops.len() == 1 => self.do_xobject(name, res, depth)?,
                _ => self.skip(),
            },
            b"BMC" => self.begin_marked(false)?,
            b"BDC" => {
                let hides = ops
                    .first()
                    .and_then(Object::as_name)
                    .is_some_and(|tag| tag == b"OC")
                    && self.hides_property(ops.get(1), res);
                self.begin_marked(hides)?;
            }
            b"EMC" => self.end_marked(),
            _ => self.unknown_operators += 1,
        }
        Ok(())
    }

    /// Opens a marked-content block. A block that hides its content counts towards `hidden`.
    fn begin_marked(&mut self, hides: bool) -> Result<(), PdfError> {
        if self.marked.len() >= self.limits.max_depth {
            return Err(limit("marked-content nesting", self.limits.max_depth));
        }
        self.marked.push(hides);
        if hides {
            self.hidden += 1;
        }
        Ok(())
    }

    fn end_marked(&mut self) {
        if self.marked.pop() == Some(true) {
            self.hidden -= 1;
        }
    }

    /// Whether the `/OC` operand of a `BDC` hides its content. The operand is a name in the
    /// `/Properties` resources, or a dictionary.
    fn hides_property(&self, target: Option<&Object>, res: &Rc<Object>) -> bool {
        match target {
            Some(Object::Name(name)) => match self.named(res, "Properties", name) {
                Some((Some(r), _)) => self.oc.hides(self.doc, &Object::Ref(r)),
                Some((None, value)) => self.oc.hides(self.doc, &value),
                None => false,
            },
            Some(direct @ Object::Dict(_)) => self.oc.hides(self.doc, direct),
            _ => false,
        }
    }

    fn save(&mut self) -> Result<(), PdfError> {
        if self.stack.len() >= self.limits.max_gstate_depth {
            return Err(limit(
                "graphics state nesting",
                self.limits.max_gstate_depth,
            ));
        }
        self.stack.push(self.gs.clone());
        self.push_item(DisplayItem::Save)
    }

    fn restore(&mut self) -> Result<(), PdfError> {
        if self.stack.len() <= self.base {
            return Ok(());
        }
        if let Some(previous) = self.stack.pop() {
            self.gs = previous;
            self.push_item(DisplayItem::Restore)?;
        }
        Ok(())
    }

    fn move_to(&mut self, p: Point) {
        self.path.push(PathSegment::Move(p));
        self.current = Some(p);
        self.start = Some(p);
    }

    fn line_to(&mut self, p: Point) {
        if self.current.is_none() {
            self.move_to(p);
            return;
        }
        self.path.push(PathSegment::Line(p));
        self.current = Some(p);
    }

    fn curve(&mut self, c1: Point, c2: Point, end: Point) {
        if self.current.is_none() {
            self.move_to(c1);
        }
        self.path.push(PathSegment::Cubic { c1, c2, end });
        self.current = Some(end);
    }

    fn close_path(&mut self) {
        if !self.path.is_empty() {
            self.path.push(PathSegment::Close);
        }
        self.current = self.start;
    }

    /// Ends the current path with the given painting and applies a pending clip.
    fn paint(
        &mut self,
        close: bool,
        rule: FillRule,
        fill: bool,
        stroke: bool,
    ) -> Result<(), PdfError> {
        if close {
            self.close_path();
        }
        let segments = std::mem::take(&mut self.path);
        self.current = None;
        self.start = None;
        let clip = self.pending_clip.take();
        if segments.is_empty() {
            return Ok(());
        }
        let clip_copy = clip.map(|rule| (rule, segments.clone()));
        if fill || stroke {
            let item = DisplayItem::Path {
                segments,
                paint: Paint { rule, fill, stroke },
                fill_color: self.gs.fill.rgb,
                stroke_color: self.gs.stroke.rgb,
                line: self.gs.line.clone(),
                ctm: self.gs.ctm,
            };
            self.push_item(item)?;
        }
        if let Some((rule, segments)) = clip_copy {
            self.push_item(DisplayItem::Clip {
                segments,
                rule,
                ctm: self.gs.ctm,
            })?;
        }
        Ok(())
    }

    fn ext_gstate(&mut self, ops: &[Object], res: &Rc<Object>) {
        let Some(name) = ops
            .first()
            .and_then(Object::as_name)
            .filter(|_| ops.len() == 1)
        else {
            return self.skip();
        };
        let Some((_, state)) = self.named(res, "ExtGState", name) else {
            return self.skip();
        };
        let Some(dict) = state.as_dict() else {
            return self.skip();
        };
        for (key, value) in dict.iter() {
            match key {
                b"LW" => {
                    if let Some(v) = value.as_number() {
                        self.gs.line.width = v;
                    }
                }
                b"LC" => {
                    if let Some(v) = value.as_number() {
                        self.gs.line.cap = v.clamp(0.0, 2.0) as u8;
                    }
                }
                b"LJ" => {
                    if let Some(v) = value.as_number() {
                        self.gs.line.join = v.clamp(0.0, 2.0) as u8;
                    }
                }
                b"ML" => {
                    if let Some(v) = value.as_number() {
                        self.gs.line.miter_limit = v;
                    }
                }
                b"D" => {
                    if let Some((pattern, phase)) = value.as_array().and_then(dash) {
                        self.gs.line.dash = pattern;
                        self.gs.line.dash_phase = phase;
                    }
                }
                _ => {}
            }
        }
    }

    fn set_color(&mut self, stroke: bool, space: ColorSpace, comps: Vec<f64>) {
        let state = ColorState::new(space, comps);
        if stroke {
            self.gs.stroke = state;
        } else {
            self.gs.fill = state;
        }
    }

    fn set_components(&mut self, stroke: bool, ops: &[Object]) {
        let space = if stroke {
            self.gs.stroke.space.clone()
        } else {
            self.gs.fill.space.clone()
        };
        let comps: Option<Vec<f64>> = ops.iter().map(Object::as_number).collect();
        match comps {
            Some(c) if c.len() == space.components() => self.set_color(stroke, space, c),
            _ if space == ColorSpace::Unsupported => self.set_color(stroke, space, Vec::new()),
            _ => self.skip(),
        }
    }

    fn set_font(&mut self, ops: &[Object], res: &Rc<Object>) {
        let (Some(name), Some(size), 2) = (
            ops.first().and_then(Object::as_name),
            ops.get(1).and_then(Object::as_number),
            ops.len(),
        ) else {
            return self.skip();
        };
        let font = self.font(res, name);
        self.gs.text.font = Some(font);
        self.gs.text.font_name = String::from_utf8_lossy(name).into_owned();
        self.gs.text.size = size;
    }

    fn move_text(&mut self, tx: f64, ty: f64) {
        self.tlm = Matrix::translate(tx, ty).then(self.tlm);
        self.tm = self.tlm;
    }

    fn next_line(&mut self) {
        let leading = self.gs.text.leading;
        self.move_text(0.0, -leading);
    }

    /// Shows one string: places each glyph with the text matrix, then advances the text matrix.
    fn show(&mut self, bytes: &[u8]) -> Result<(), PdfError> {
        let font = self
            .gs
            .text
            .font
            .clone()
            .unwrap_or_else(|| self.fallback.clone());
        let size = self.gs.text.size;
        let scale = self.gs.text.scale;
        let rise = self.gs.text.rise;
        let mut glyphs = Vec::new();
        for (code, len) in font.codes(bytes) {
            let trm = Matrix::new(size * scale, 0.0, 0.0, size, 0.0, rise).then(self.tm);
            let unit = self.tm.a.hypot(self.tm.b);
            let w0 = font.width(code) / 1000.0;
            let word = if len == 1 && code == 32 {
                self.gs.text.word_spacing
            } else {
                0.0
            };
            let tx = (w0 * size + self.gs.text.char_spacing + word) * scale;
            glyphs.push(Glyph {
                code,
                unicode: font.unicode(code),
                x: trm.e,
                y: trm.f,
                advance: tx * unit,
                font_size: trm.c.hypot(trm.d),
                width: w0 * size * scale * unit,
                matrix: trm,
                outline: font.glyph_outline(code),
            });
            self.tm = Matrix::translate(tx, 0.0).then(self.tm);
        }
        if glyphs.is_empty() {
            return Ok(());
        }
        self.push_item(DisplayItem::Text {
            glyphs,
            font: self.gs.text.font_name.clone(),
            fill_color: self.gs.fill.rgb,
            stroke_color: self.gs.stroke.rgb,
            render_mode: self.gs.text.render_mode,
            ctm: self.gs.ctm,
        })
    }

    /// `TJ`: strings are shown, numbers move the text matrix by `-n / 1000` text-space units.
    fn show_array(&mut self, items: &[Object]) -> Result<(), PdfError> {
        for item in items {
            match item {
                Object::Str(s) => self.show(s)?,
                other => {
                    if let Some(n) = other.as_number() {
                        let tx = -n / 1000.0 * self.gs.text.size * self.gs.text.scale;
                        self.tm = Matrix::translate(tx, 0.0).then(self.tm);
                    }
                }
            }
        }
        Ok(())
    }

    fn do_xobject(&mut self, name: &[u8], res: &Rc<Object>, depth: usize) -> Result<(), PdfError> {
        let Some((object, value)) = self.named(res, "XObject", name) else {
            self.skip();
            return Ok(());
        };
        let Some(stream) = value.as_stream() else {
            self.skip();
            return Ok(());
        };
        if stream
            .dict
            .get("OC")
            .is_some_and(|oc| self.oc.hides(self.doc, oc))
        {
            return Ok(());
        }
        match stream.dict.get("Subtype").and_then(Object::as_name) {
            Some(b"Image") => {
                let source = ImageSource::XObject {
                    name: String::from_utf8_lossy(name).into_owned(),
                    object,
                };
                let color_space = stream
                    .dict
                    .get("ColorSpace")
                    .and_then(Object::as_name)
                    .map(|n| String::from_utf8_lossy(n).into_owned());
                let item = DisplayItem::Image {
                    source,
                    width: dimension(&stream.dict, "Width", "W"),
                    height: dimension(&stream.dict, "Height", "H"),
                    color_space,
                    ctm: self.gs.ctm,
                    fill_color: self.gs.fill.rgb,
                };
                self.push_item(item)
            }
            Some(b"Form") => self.form(object, stream, res, depth),
            _ => {
                self.skip();
                Ok(())
            }
        }
    }

    fn inline_image(&mut self, dict: Dict, data: Vec<u8>) -> Result<(), PdfError> {
        let width = dimension(&dict, "Width", "W");
        let height = dimension(&dict, "Height", "H");
        let color_space = dict
            .get("ColorSpace")
            .or_else(|| dict.get("CS"))
            .and_then(Object::as_name)
            .map(abbreviated_space);
        let ctm = self.gs.ctm;
        self.push_item(DisplayItem::Image {
            source: ImageSource::Inline { dict, data },
            width,
            height,
            color_space,
            ctm,
            fill_color: self.gs.fill.rgb,
        })
    }

    /// Draws a Form XObject: its matrix and BBox apply inside a save and restore pair.
    fn form(
        &mut self,
        object: Option<ObjRef>,
        stream: &Stream,
        res: &Rc<Object>,
        depth: usize,
    ) -> Result<(), PdfError> {
        if depth >= self.limits.max_form_depth {
            return Err(limit("Form XObject nesting", self.limits.max_form_depth));
        }
        if object.is_some_and(|r| self.forms.contains(&r.num)) {
            self.refused_forms += 1;
            return Ok(());
        }
        let data = match self.doc.stream_data(stream) {
            Ok(data) => data,
            Err(err @ PdfError::Limit(_)) => return Err(err),
            Err(_) => {
                self.skip();
                return Ok(());
            }
        };
        let matrix = stream
            .dict
            .get("Matrix")
            .and_then(number_array)
            .and_then(|v| Matrix::from_array(&v))
            .unwrap_or(Matrix::IDENTITY);
        let bbox = stream
            .dict
            .get("BBox")
            .and_then(number_array)
            .and_then(|v| <[f64; 4]>::try_from(v).ok());
        let resources = stream
            .dict
            .get("Resources")
            .and_then(|o| resolve(self.doc, o))
            .unwrap_or_else(|| res.clone());

        self.save()?;
        let saved = FormState {
            base: std::mem::replace(&mut self.base, self.stack.len()),
            path: std::mem::take(&mut self.path),
            current: self.current.take(),
            start: self.start.take(),
            clip: self.pending_clip.take(),
            tm: self.tm,
            tlm: self.tlm,
        };
        self.gs.ctm = matrix.then(self.gs.ctm);
        if let Some(num) = object.map(|r| r.num) {
            self.forms.push(num);
        }
        let result = self.form_body(&data, &resources, bbox, depth + 1);
        if object.is_some() {
            self.forms.pop();
        }
        let unwound = self.unwind_form(saved);
        result.and(unwound)
    }

    fn form_body(
        &mut self,
        data: &[u8],
        resources: &Rc<Object>,
        bbox: Option<[f64; 4]>,
        depth: usize,
    ) -> Result<(), PdfError> {
        if let Some([x0, y0, x1, y1]) = bbox {
            let segments = vec![
                PathSegment::Move((x0, y0)),
                PathSegment::Line((x1, y0)),
                PathSegment::Line((x1, y1)),
                PathSegment::Line((x0, y1)),
                PathSegment::Close,
            ];
            self.push_item(DisplayItem::Clip {
                segments,
                rule: FillRule::NonZero,
                ctm: self.gs.ctm,
            })?;
        }
        self.run(data, resources, depth)
    }

    /// Closes any saves the form left open, pops the form's own save, and restores the caller's
    /// path, text and clip state.
    fn unwind_form(&mut self, saved: FormState) -> Result<(), PdfError> {
        let mut result = Ok(());
        while self.stack.len() > self.base {
            self.stack.pop();
            result = result.and(self.push_item(DisplayItem::Restore));
        }
        if let Some(previous) = self.stack.pop() {
            self.gs = previous;
            result = result.and(self.push_item(DisplayItem::Restore));
        }
        self.base = saved.base;
        self.path = saved.path;
        self.current = saved.current;
        self.start = saved.start;
        self.pending_clip = saved.clip;
        self.tm = saved.tm;
        self.tlm = saved.tlm;
        result
    }

    /// Looks up `name` in the resource category `category` of `res`. Returns the object
    /// reference when the entry is indirect, and the resolved value.
    fn named(
        &self,
        res: &Rc<Object>,
        category: &str,
        name: &[u8],
    ) -> Option<(Option<ObjRef>, Rc<Object>)> {
        let categories = self.deref(res.get(category)?)?;
        let dict = categories.as_dict()?;
        let key = std::str::from_utf8(name).ok()?;
        match dict.get(key)? {
            Object::Ref(r) => {
                let object = self.doc.object(*r).ok()?;
                Some((Some(*r), object))
            }
            other => Some((None, Rc::new(other.clone()))),
        }
    }

    fn deref(&self, object: &Object) -> Option<Rc<Object>> {
        resolve(self.doc, object)
    }

    /// The font for resource `name`, loaded once per font object. Missing fonts fall back to
    /// Helvetica rather than failing the page.
    fn font(&mut self, res: &Rc<Object>, name: &[u8]) -> Rc<Font> {
        let (num, object) = match self.named(res, "Font", name) {
            Some((Some(r), object)) => {
                if let Some(font) = self.fonts.get(&r.num) {
                    return font.clone();
                }
                (Some(r.num), object)
            }
            Some((None, object)) => (None, object),
            None => return self.fallback.clone(),
        };
        let font = Rc::new(match object.as_dict() {
            Some(dict) => Font::load(self.doc, dict),
            None => Font::standard("Helvetica"),
        });
        if let Some(num) = num {
            self.fonts.insert(num, font.clone());
        }
        font
    }

    /// Resolves a colour space operand. Device names are direct; other names are looked up in
    /// the `/ColorSpace` resources.
    fn space_of(&self, object: &Object, res: &Rc<Object>, depth: usize) -> ColorSpace {
        if depth > 3 {
            return ColorSpace::Unsupported;
        }
        match object {
            Object::Name(name) => match device_space(name) {
                Some(space) => space,
                None => match self.named(res, "ColorSpace", name) {
                    Some((_, value)) => self.space_of(&value, res, depth + 1),
                    None => ColorSpace::Unsupported,
                },
            },
            Object::Ref(r) => match self.doc.object(*r) {
                Ok(value) => self.space_of(&value, res, depth + 1),
                Err(_) => ColorSpace::Unsupported,
            },
            Object::Array(items) => self.array_space(items, res, depth),
            _ => ColorSpace::Unsupported,
        }
    }

    fn array_space(&self, items: &[Object], res: &Rc<Object>, depth: usize) -> ColorSpace {
        let Some(kind) = items.first().and_then(Object::as_name) else {
            return ColorSpace::Unsupported;
        };
        match kind {
            b"ICCBased" => {
                let n = items.get(1).and_then(|o| self.deref(o)).and_then(|s| {
                    s.as_stream()
                        .and_then(|st| st.dict.get("N").and_then(Object::as_int))
                });
                match n {
                    Some(1) => ColorSpace::Gray,
                    Some(3) => ColorSpace::Rgb,
                    Some(4) => ColorSpace::Cmyk,
                    _ => ColorSpace::Unsupported,
                }
            }
            b"Indexed" | b"I" => {
                let Some(base_object) = items.get(1) else {
                    return ColorSpace::Unsupported;
                };
                let base = self.space_of(base_object, res, depth + 1);
                if matches!(base, ColorSpace::Indexed { .. } | ColorSpace::Unsupported) {
                    return ColorSpace::Unsupported;
                }
                let hival = items
                    .get(2)
                    .and_then(Object::as_int)
                    .map_or(0, |n| n.clamp(0, 255) as usize);
                let lookup = match items.get(3) {
                    Some(Object::Str(s)) => s.clone(),
                    Some(other) => self
                        .deref(other)
                        .and_then(|o| o.as_stream().and_then(|st| self.doc.stream_data(st).ok()))
                        .unwrap_or_default(),
                    None => return ColorSpace::Unsupported,
                };
                ColorSpace::Indexed {
                    base: Box::new(base),
                    hival,
                    lookup,
                }
            }
            other => device_space(other).unwrap_or(ColorSpace::Unsupported),
        }
    }
}

fn device_space(name: &[u8]) -> Option<ColorSpace> {
    match name {
        b"DeviceGray" | b"G" => Some(ColorSpace::Gray),
        b"DeviceRGB" | b"RGB" => Some(ColorSpace::Rgb),
        b"DeviceCMYK" | b"CMYK" => Some(ColorSpace::Cmyk),
        _ => None,
    }
}

fn abbreviated_space(name: &[u8]) -> String {
    match name {
        b"G" => "DeviceGray".to_owned(),
        b"RGB" => "DeviceRGB".to_owned(),
        b"CMYK" => "DeviceCMYK".to_owned(),
        b"I" => "Indexed".to_owned(),
        other => String::from_utf8_lossy(other).into_owned(),
    }
}

fn dimension(dict: &Dict, long: &str, short: &str) -> u32 {
    dict.get(long)
        .or_else(|| dict.get(short))
        .and_then(Object::as_int)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

fn number_array(object: &Object) -> Option<Vec<f64>> {
    object.as_array()?.iter().map(Object::as_number).collect()
}

/// The dash pattern and phase of a `d` operand list or an `/D` entry: `[pattern] phase`.
fn dash(items: &[Object]) -> Option<(Vec<f64>, f64)> {
    match items {
        [Object::Array(pattern), phase] => {
            let pattern: Vec<f64> = pattern
                .iter()
                .map(Object::as_number)
                .collect::<Option<_>>()?;
            if pattern.iter().any(|&v| v < 0.0) {
                return None;
            }
            Some((pattern, phase.as_number()?))
        }
        _ => None,
    }
}

/// Exactly `N` numeric operands.
fn nums<const N: usize>(ops: &[Object]) -> Option<[f64; N]> {
    if ops.len() != N {
        return None;
    }
    let mut out = [0.0; N];
    for (slot, op) in out.iter_mut().zip(ops) {
        *slot = op.as_number()?;
    }
    Some(out)
}

fn one(ops: &[Object]) -> Option<f64> {
    nums::<1>(ops).map(|[v]| v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{page_pdf, stream_body};

    fn list(content: &[u8], resources: &str, extra: &[Vec<u8>]) -> Result<DisplayList, PdfError> {
        let pdf = page_pdf(content, resources, extra);
        let doc = Document::open(&pdf, Limits::default())?;
        display_list(&doc, 0, &Limits::default())
    }

    #[test]
    fn a_path_records_points_colour_and_the_ctm_after_cm() {
        let content = b"1 0 0 1 10 20 cm 0 0 1 rg 1 0 0 RG 2 w 5 5 m 50 5 l 50 40 l h B";
        let out = list(content, "<< >>", &[]).unwrap();
        let DisplayItem::Path {
            segments,
            paint,
            fill_color,
            stroke_color,
            line,
            ctm,
        } = &out.items[0]
        else {
            panic!("expected a path, got {:?}", out.items[0]);
        };
        assert_eq!(
            segments,
            &vec![
                PathSegment::Move((5.0, 5.0)),
                PathSegment::Line((50.0, 5.0)),
                PathSegment::Line((50.0, 40.0)),
                PathSegment::Close,
            ]
        );
        assert_eq!(
            *paint,
            Paint {
                rule: FillRule::NonZero,
                fill: true,
                stroke: true
            }
        );
        assert_eq!(
            *fill_color,
            Rgb {
                r: 0.0,
                g: 0.0,
                b: 1.0
            }
        );
        assert_eq!(
            *stroke_color,
            Rgb {
                r: 1.0,
                g: 0.0,
                b: 0.0
            }
        );
        assert_eq!(line.width, 2.0);
        assert_eq!(*ctm, Matrix::new(1.0, 0.0, 0.0, 1.0, 10.0, 20.0));
    }

    #[test]
    fn q_and_big_q_restore_the_colour() {
        let out = list(b"q 1 0 0 rg Q 0 0 0 1 k 0 0 10 10 re f", "<< >>", &[]).unwrap();
        let DisplayItem::Path { fill_color, .. } = out.items.last().unwrap() else {
            panic!("expected a path");
        };
        assert_eq!(
            *fill_color,
            crate::graphics::cmyk_to_rgb(0.0, 0.0, 0.0, 1.0)
        );
        assert_eq!(out.items[0], DisplayItem::Save);
        assert_eq!(out.items[1], DisplayItem::Restore);
    }

    #[test]
    fn tj_and_tj_arrays_advance_by_widths_and_kerning() {
        let resources = "<< /Font << /F1 5 0 R >> >>";
        let font = b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".to_vec();
        let content = b"BT /F1 10 Tf 50 100 Td (AB) Tj [(A) 500 (B)] TJ ET";
        let out = list(content, resources, &[font]).unwrap();
        let DisplayItem::Text { glyphs, font, .. } = &out.items[0] else {
            panic!("expected text");
        };
        assert_eq!(font, "F1");
        assert_eq!(glyphs[0].unicode, "A");
        assert_eq!(glyphs[0].x, 50.0);
        assert_eq!(glyphs[0].advance, 6.0);
        assert_eq!(glyphs[1].x, 56.0);
        // "AB" moved the text matrix by 12. The TJ number 500 then moves it back by 5 (500 / 1000
        // at 10 points), so the last glyph starts at 62 + 6 - 5 = 63.
        let DisplayItem::Text { glyphs, .. } = &out.items[1] else {
            panic!("expected text");
        };
        assert_eq!(glyphs[0].x, 62.0);
        let DisplayItem::Text { glyphs, .. } = &out.items[2] else {
            panic!("expected text");
        };
        assert_eq!(glyphs[0].x, 63.0);
    }

    #[test]
    fn widths_array_sets_the_advances_of_a_tj() {
        let font = b"<< /Type /Font /Subtype /Type1 /BaseFont /Mystery /FirstChar 65 /LastChar 66 /Widths [500 600] >>".to_vec();
        let content = b"BT /F1 10 Tf 0 0 Td (AB) Tj ET";
        let out = list(content, "<< /Font << /F1 5 0 R >> >>", &[font]).unwrap();
        let DisplayItem::Text { glyphs, .. } = &out.items[0] else {
            panic!("expected text");
        };
        assert_eq!(glyphs[0].advance, 5.0);
        assert_eq!(glyphs[1].x, 5.0);
        assert_eq!(glyphs[1].advance, 6.0);
    }

    #[test]
    fn td_and_tm_position_glyphs() {
        let font = b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".to_vec();
        let content = b"BT /F1 12 Tf 100 200 Td (x) Tj 2 0 0 2 30 40 Tm (y) Tj ET";
        let out = list(content, "<< /Font << /F1 5 0 R >> >>", &[font]).unwrap();
        let DisplayItem::Text { glyphs, .. } = &out.items[0] else {
            panic!("expected text");
        };
        assert_eq!((glyphs[0].x, glyphs[0].y), (100.0, 200.0));
        assert_eq!(glyphs[0].font_size, 12.0);
        let DisplayItem::Text { glyphs, .. } = &out.items[1] else {
            panic!("expected text");
        };
        assert_eq!((glyphs[0].x, glyphs[0].y), (30.0, 40.0));
        assert_eq!(glyphs[0].font_size, 24.0);
    }

    #[test]
    fn a_form_xobject_draws_with_its_matrix_inside_a_save_pair() {
        let form = stream_body(
            "/Type /XObject /Subtype /Form /BBox [0 0 10 10] /Matrix [2 0 0 2 5 5]",
            b"0 0 1 rg 0 0 1 1 re f",
        );
        let resources = "<< /XObject << /Fm1 5 0 R >> >>";
        let out = list(b"q 1 0 0 1 100 0 cm /Fm1 Do Q", resources, &[form]).unwrap();
        let path = out
            .items
            .iter()
            .find_map(|item| match item {
                DisplayItem::Path { ctm, .. } => Some(*ctm),
                _ => None,
            })
            .expect("form path");
        assert_eq!(path, Matrix::new(2.0, 0.0, 0.0, 2.0, 105.0, 5.0));
        assert!(
            out.items
                .iter()
                .any(|i| matches!(i, DisplayItem::Clip { .. }))
        );
        let saves = out
            .items
            .iter()
            .filter(|i| **i == DisplayItem::Save)
            .count();
        let restores = out
            .items
            .iter()
            .filter(|i| **i == DisplayItem::Restore)
            .count();
        assert_eq!(saves, restores);
    }

    #[test]
    fn a_form_that_references_itself_is_refused_without_a_panic() {
        let form = stream_body(
            "/Type /XObject /Subtype /Form /BBox [0 0 10 10] /Resources << /XObject << /Self 5 0 R >> >>",
            b"/Self Do 0 0 1 1 re f",
        );
        let out = list(b"/Fm Do", "<< /XObject << /Fm 5 0 R >> >>", &[form]).unwrap();
        assert_eq!(out.refused_forms, 1);
        assert!(
            out.items
                .iter()
                .any(|i| matches!(i, DisplayItem::Path { .. }))
        );
    }

    #[test]
    fn an_inline_image_is_recorded_with_its_data() {
        let out = list(
            b"q 4 0 0 2 0 0 cm BI /W 2 /H 1 /BPC 8 /CS /RGB ID \x01\x02\x03\x04\x05\x06 EI Q",
            "<< >>",
            &[],
        )
        .unwrap();
        let image = out
            .items
            .iter()
            .find_map(|item| match item {
                DisplayItem::Image {
                    source: ImageSource::Inline { data, .. },
                    width,
                    height,
                    color_space,
                    ctm,
                    ..
                } => Some((data.clone(), *width, *height, color_space.clone(), *ctm)),
                _ => None,
            })
            .expect("inline image");
        assert_eq!(image.0.len(), 6);
        assert_eq!((image.1, image.2), (2, 1));
        assert_eq!(image.3.as_deref(), Some("DeviceRGB"));
        assert_eq!(image.4, Matrix::new(4.0, 0.0, 0.0, 2.0, 0.0, 0.0));
    }

    #[test]
    fn an_unknown_operator_and_a_bad_operand_list_do_not_fail_the_page() {
        let out = list(b"1 2 3 XYZ 0 0 m 1 0 l 1 1 l f zz", "<< >>", &[]).unwrap();
        assert_eq!(out.unknown_operators, 2);
        assert_eq!(out.skipped_operations, 0);
        let out = list(b"1 0 0 rg 0.5 cm 0 0 m 5 5 l S", "<< >>", &[]).unwrap();
        assert_eq!(out.skipped_operations, 1);
        assert!(
            out.items
                .iter()
                .any(|i| matches!(i, DisplayItem::Path { .. }))
        );
    }

    #[test]
    fn more_operators_than_the_limit_fail_the_page() {
        let content = "q ".repeat(50);
        let pdf = page_pdf(content.as_bytes(), "<< >>", &[]);
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let limits = Limits {
            max_ops_per_page: 10,
            ..Limits::default()
        };
        assert!(matches!(
            display_list(&doc, 0, &limits),
            Err(PdfError::Limit(_))
        ));
    }

    #[test]
    fn clip_and_gstate_depth_limits_are_enforced() {
        let pdf = page_pdf(b"q q q q", "<< >>", &[]);
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let limits = Limits {
            max_gstate_depth: 2,
            ..Limits::default()
        };
        assert!(matches!(
            display_list(&doc, 0, &limits),
            Err(PdfError::Limit(_))
        ));
        let pdf = page_pdf(b"0 0 1 1 re W n", "<< >>", &[]);
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let out = display_list(&doc, 0, &Limits::default()).unwrap();
        assert!(matches!(out.items.as_slice(), [DisplayItem::Clip { .. }]));
    }
}
