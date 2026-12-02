//! Image decoding (ISO 32000 §8.9): the samples of an image XObject or inline image, their filter
//! chain, conversion to RGB, and soft or explicit masks.
//!
//! [`decode_image`] returns 8-bit samples in one of three shapes:
//!
//! - Colour images: RGB, 3 components. When a `/SMask` or `/Mask` stream applies, or a colour key
//!   `/Mask` array does, the output is RGBA, 4 components.
//! - Stencil masks (`/ImageMask true`): 1 component, the alpha of the paint, 255 where the mask
//!   paints. [`DecodedImage::is_mask`] is set, and the caller fills the mask with its colour.
//!
//! Colour conversion follows the content interpreter. DeviceGray `v` becomes `(v, v, v)`.
//! DeviceCMYK uses the polynomial SWOP-to-sRGB approximation of `graphics::cmyk_to_rgb`, with no
//! ICC profile, and ICCBased uses its `/N` device space. Indexed looks each index up in the palette, converted
//! through its base space. `/Decode` is applied to every component, and a colour key `/Mask`
//! is tested on the raw samples.
//!
//! Filters: FlateDecode (with predictors), ASCIIHexDecode, ASCII85Decode, RunLengthDecode and
//! DCTDecode (see `jpeg`). JPXDecode, JBIG2Decode, CCITTFaxDecode and LZWDecode return an error
//! naming the filter, so a page with such an image still renders its other content. Samples are
//! 1, 2, 4, 8 or 16 bits; 16-bit samples keep their high byte. Images are not interpolated.

use std::borrow::Cow;
use std::rc::Rc;

use crate::display::ImageSource;
use crate::filter;
use crate::graphics::{cmyk_to_rgb, ColorSpace};
use crate::jpeg;
use crate::object::{Dict, Object, Stream};
use crate::{Document, Limits, PdfError};

/// The largest decoded image, in bytes of output, and the largest filter output for an image.
pub const MAX_IMAGE_BYTES: usize = 256 * 1024 * 1024;

/// Filters a single image may chain, as in `stream_data`.
const MAX_FILTERS: usize = 8;
/// Nesting of colour spaces that refer to other objects.
const MAX_SPACE_DEPTH: usize = 4;

/// A decoded image with 8-bit samples, row by row from the top row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Components per pixel: 3 for RGB, 4 for RGBA, and 1 for a stencil mask, whose data is alpha.
    pub components: u8,
    /// Bits per sample of the output. Always 8.
    pub bits: u8,
    /// `width * height * components` bytes.
    pub data: Vec<u8>,
    /// True for a stencil mask: `data` is alpha, and the fill colour applies.
    pub is_mask: bool,
}

/// The encoded bytes of an image: a stream object, or the data of an inline image.
#[derive(Clone, Copy, Debug)]
pub enum ImageBytes<'a> {
    /// An image XObject stream. Its own dictionary is passed as `dict` to [`decode_image`].
    Stream(&'a Stream),
    /// The data of an inline image, encoded as written in the content stream.
    Inline(&'a [u8]),
}

/// What a soft-mask or explicit-mask stream is decoded as.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// The image itself. Its `/SMask` or `/Mask` is decoded as an alpha source.
    Image,
    /// An `/SMask`: decoded as DeviceGray, and its own masks are not followed.
    Alpha,
    /// An explicit `/Mask` stencil, decoded as an image mask.
    Mask,
}

/// Decodes an image: its filter chain, samples, colour conversion, and alpha (`/SMask`, `/Mask`).
///
/// `dict` is the image dictionary, which for a stream is `stream.dict`. Dimensions, colour space,
/// `/Decode` and the other keys come from it, with their inline abbreviations. The image must be
/// at most `limits.max_image_pixels` pixels, and its output at most [`MAX_IMAGE_BYTES`].
///
/// Fails with `PdfError::Invalid` for a bad or unsupported image (the message names an
/// unsupported filter or colour space), and `PdfError::Limit` when the image is over a limit.
pub fn decode_image(
    doc: &Document<'_>,
    bytes: ImageBytes<'_>,
    dict: &Dict,
    limits: &Limits,
) -> Result<DecodedImage, PdfError> {
    decode_at(doc, bytes, dict, limits, Role::Image)
}

/// Decodes the image behind a display-list image source: an indirect image stream, or the data
/// of an inline image.
pub fn decode_source(
    doc: &Document<'_>,
    source: &ImageSource,
    limits: &Limits,
) -> Result<DecodedImage, PdfError> {
    match source {
        ImageSource::XObject {
            object: Some(object),
            ..
        } => {
            let value = doc.object(*object)?;
            let stream = value
                .as_stream()
                .ok_or_else(|| PdfError::Invalid("image XObject is not a stream".to_owned()))?;
            decode_image(doc, ImageBytes::Stream(stream), &stream.dict, limits)
        }
        ImageSource::XObject { name, .. } => Err(PdfError::Invalid(format!(
            "image XObject /{name} is not an indirect stream"
        ))),
        ImageSource::Inline { dict, data } => {
            decode_image(doc, ImageBytes::Inline(data), dict, limits)
        }
    }
}

fn invalid(message: impl Into<String>) -> PdfError {
    PdfError::Invalid(message.into())
}

fn unsupported_filter(name: &str) -> PdfError {
    invalid(format!("unsupported image filter /{name}"))
}

/// A key with its long name, or its inline abbreviation.
fn entry<'d>(dict: &'d Dict, long: &str, short: &str) -> Option<&'d Object> {
    dict.get(long).or_else(|| dict.get(short))
}

fn flag(dict: &Dict, long: &str, short: &str) -> bool {
    entry(dict, long, short)
        .and_then(Object::as_bool)
        .unwrap_or(false)
}

fn dimension(dict: &Dict, long: &str, short: &str) -> Result<usize, PdfError> {
    entry(dict, long, short)
        .and_then(Object::as_int)
        .filter(|&n| (1..=i64::from(u32::MAX)).contains(&n))
        .map(|n| n as usize)
        .ok_or_else(|| invalid(format!("image /{long} is missing or not positive")))
}

/// Follows an indirect reference, or copies a direct object.
fn resolve(doc: &Document<'_>, object: &Object) -> Result<Rc<Object>, PdfError> {
    match object {
        Object::Ref(r) => doc.object(*r),
        other => Ok(Rc::new(other.clone())),
    }
}

/// The filtered data of an image, or the output of a JPEG decoder.
enum Source<'a> {
    Samples(Cow<'a, [u8]>),
    Jpeg(jpeg::JpegImage),
}

/// Applies the `/Filter` chain of an image dictionary to `input`.
fn run_filters<'a>(
    doc: &Document<'_>,
    input: &'a [u8],
    dict: &Dict,
    limits: &Limits,
) -> Result<Source<'a>, PdfError> {
    let names = doc.filter_names(entry(dict, "Filter", "F"))?;
    if names.len() > MAX_FILTERS {
        return Err(PdfError::Limit("too many stream filters".to_owned()));
    }
    let parms = doc.decode_parms(entry(dict, "DecodeParms", "DP"))?;
    let mut current: Option<Vec<u8>> = None;
    let mut jpeg_out = None;
    for (i, name) in names.iter().enumerate() {
        if name.as_slice() == b"Crypt" {
            continue;
        }
        let parm = parms.get(i).and_then(Option::as_ref);
        let source: &[u8] = current.as_deref().unwrap_or(input);
        match name.as_slice() {
            b"DCTDecode" | b"DCT" => {
                if i + 1 != names.len() {
                    return Err(invalid("DCTDecode must be the last image filter"));
                }
                let transform = parm
                    .and_then(|p| p.get("ColorTransform"))
                    .and_then(Object::as_int)
                    .map(|v| v != 0);
                jpeg_out = Some(jpeg::decode(
                    source,
                    limits.max_image_pixels,
                    MAX_IMAGE_BYTES,
                    transform,
                )?);
            }
            b"JPXDecode" => {
                return Err(unsupported_filter(
                    "JPXDecode (JPEG 2000 is not supported yet)",
                ))
            }
            b"JBIG2Decode" => return Err(unsupported_filter("JBIG2Decode is not supported yet")),
            b"CCITTFaxDecode" | b"CCF" => {
                return Err(unsupported_filter("CCITTFaxDecode is not supported yet"))
            }
            b"LZWDecode" | b"LZW" => {
                return Err(unsupported_filter("LZWDecode is not supported yet"))
            }
            _ => {
                let next = filter::apply(name, parm, source, MAX_IMAGE_BYTES)?;
                current = Some(next);
            }
        }
    }
    if let Some(out) = jpeg_out {
        return Ok(Source::Jpeg(out));
    }
    Ok(Source::Samples(match current {
        Some(data) => Cow::Owned(data),
        None => Cow::Borrowed(input),
    }))
}

fn decode_at(
    doc: &Document<'_>,
    bytes: ImageBytes<'_>,
    dict: &Dict,
    limits: &Limits,
    role: Role,
) -> Result<DecodedImage, PdfError> {
    let input: &[u8] = match bytes {
        ImageBytes::Stream(stream) => &stream.data,
        ImageBytes::Inline(data) => data,
    };
    let source = run_filters(doc, input, dict, limits)?;
    let is_mask = role == Role::Mask || (role == Role::Image && flag(dict, "ImageMask", "IM"));

    let (width, height, bpc, jpeg_comps, samples) = match source {
        Source::Jpeg(img) => (
            img.width as usize,
            img.height as usize,
            8u8,
            Some(img.components),
            Cow::Owned(img.data),
        ),
        Source::Samples(data) => {
            let width = dimension(dict, "Width", "W")?;
            let height = dimension(dict, "Height", "H")?;
            let bpc = if is_mask {
                1
            } else {
                entry(dict, "BitsPerComponent", "BPC")
                    .and_then(Object::as_int)
                    .unwrap_or(8)
            };
            if !matches!(bpc, 1 | 2 | 4 | 8 | 16) {
                return Err(invalid(format!("unsupported BitsPerComponent {bpc}")));
            }
            (width, height, bpc as u8, None, data)
        }
    };
    let pixels = (width as u64) * (height as u64);
    if pixels > limits.max_image_pixels as u64 {
        return Err(PdfError::Limit(format!(
            "image of {width} x {height} pixels exceeds the limit of {} pixels",
            limits.max_image_pixels
        )));
    }

    let (space, ncomp) = if is_mask {
        (ColorSpace::Gray, 1)
    } else {
        let space = match role {
            Role::Alpha => ColorSpace::Gray,
            _ => colour_space(doc, dict, jpeg_comps, 0)?,
        };
        let ncomp = space.components();
        if ncomp == 0 {
            return Err(invalid("unsupported image colour space"));
        }
        (space, ncomp)
    };
    if jpeg_comps.is_some_and(|n| usize::from(n) != ncomp) {
        return Err(invalid("JPEG components do not match the colour space"));
    }

    let out_comps = if is_mask {
        1
    } else if role == Role::Image && (dict.get("SMask").is_some() || dict.get("Mask").is_some()) {
        4
    } else {
        3
    };
    let count = pixels as usize;
    if count * out_comps > MAX_IMAGE_BYTES {
        return Err(PdfError::Limit(format!(
            "decoded image exceeds the limit of {MAX_IMAGE_BYTES} bytes"
        )));
    }

    let maxv: u32 = if bpc == 16 { 255 } else { (1u32 << bpc) - 1 };
    let row_bytes = (width as u64 * ncomp as u64 * u64::from(bpc)).div_ceil(8) as usize;
    let needed = row_bytes as u64 * height as u64;
    if needed > samples.len() as u64 {
        return Err(invalid(format!(
            "image data is {} bytes, but {width} x {height} needs {needed}",
            samples.len()
        )));
    }

    let (tables, palette) = if is_mask {
        let pair = decode_pairs(dict, 1, (0.0, 1.0))[0];
        (vec![build_table(pair, 1, Kind::Mask)], None)
    } else {
        let default = match space {
            ColorSpace::Indexed { .. } => (0.0, f64::from(maxv)),
            _ => (0.0, 1.0),
        };
        let kind = if matches!(space, ColorSpace::Indexed { .. }) {
            Kind::Index
        } else {
            Kind::Device
        };
        let tables = decode_pairs(dict, ncomp, default)
            .into_iter()
            .map(|pair| build_table(pair, maxv, kind))
            .collect();
        let palette = match space {
            ColorSpace::Indexed { .. } => Some(
                (0..256)
                    .map(|i| rgb8(space.to_rgb(&[i as f64])))
                    .collect::<Vec<[u8; 3]>>(),
            ),
            _ => None,
        };
        (tables, palette)
    };

    let (alpha, key) = if is_mask {
        (None, None)
    } else if role == Role::Image {
        (
            soft_alpha(doc, dict, limits, width, height)?,
            colour_key(dict, ncomp, bpc),
        )
    } else {
        (None, None)
    };
    let plan = Plan {
        width,
        height,
        bpc,
        ncomp,
        row_bytes,
        is_mask,
        space,
        tables,
        palette,
        alpha,
        key,
    };
    Ok(assemble(&samples, &plan, out_comps))
}

/// The colour space of an image: `/ColorSpace`, or the device space of a JPEG's components.
fn colour_space(
    doc: &Document<'_>,
    dict: &Dict,
    jpeg_comps: Option<u8>,
    depth: usize,
) -> Result<ColorSpace, PdfError> {
    let device = match jpeg_comps {
        Some(1) => Some(ColorSpace::Gray),
        Some(3) => Some(ColorSpace::Rgb),
        Some(4) => Some(ColorSpace::Cmyk),
        _ => None,
    };
    match entry(dict, "ColorSpace", "CS") {
        Some(object) => {
            let space = parse_space(doc, object, depth)?;
            match (jpeg_comps, device) {
                (Some(_), Some(device)) if space.components() != device.components() => Ok(device),
                _ => Ok(space),
            }
        }
        None => device.ok_or_else(|| invalid("image has no /ColorSpace")),
    }
}

/// Parses a colour space object. Named spaces the renderer does not convert are `Unsupported`.
fn parse_space(doc: &Document<'_>, object: &Object, depth: usize) -> Result<ColorSpace, PdfError> {
    if depth > MAX_SPACE_DEPTH {
        return Ok(ColorSpace::Unsupported);
    }
    match object {
        Object::Name(name) => Ok(device_space(name).unwrap_or(ColorSpace::Unsupported)),
        Object::Ref(_) => {
            let value = resolve(doc, object)?;
            parse_space(doc, &value, depth + 1)
        }
        Object::Array(items) => {
            let Some(kind) = items.first().and_then(Object::as_name) else {
                return Ok(ColorSpace::Unsupported);
            };
            match kind {
                b"ICCBased" => {
                    let profile = match items.get(1) {
                        Some(obj) => resolve(doc, obj)?,
                        None => return Ok(ColorSpace::Unsupported),
                    };
                    let n = profile
                        .as_stream()
                        .and_then(|s| s.dict.get("N"))
                        .and_then(Object::as_int);
                    Ok(match n {
                        Some(1) => ColorSpace::Gray,
                        Some(3) => ColorSpace::Rgb,
                        Some(4) => ColorSpace::Cmyk,
                        _ => ColorSpace::Unsupported,
                    })
                }
                b"Indexed" | b"I" => {
                    let (Some(base), Some(hival), Some(lookup)) =
                        (items.get(1), items.get(2), items.get(3))
                    else {
                        return Ok(ColorSpace::Unsupported);
                    };
                    let base = parse_space(doc, base, depth + 1)?;
                    if matches!(base, ColorSpace::Indexed { .. } | ColorSpace::Unsupported) {
                        return Ok(ColorSpace::Unsupported);
                    }
                    let hival = hival.as_int().unwrap_or(0).clamp(0, 255) as usize;
                    let lookup_value = resolve(doc, lookup)?;
                    let lookup = match &*lookup_value {
                        Object::Str(bytes) => bytes.clone(),
                        Object::Stream(stream) => doc.stream_data(stream)?,
                        _ => return Ok(ColorSpace::Unsupported),
                    };
                    Ok(ColorSpace::Indexed {
                        base: Box::new(base),
                        hival,
                        lookup,
                    })
                }
                other => Ok(device_space(other).unwrap_or(ColorSpace::Unsupported)),
            }
        }
        _ => Ok(ColorSpace::Unsupported),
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

/// How a component's table value is used.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A device component in `0..=1`, stored as `0..=255`.
    Device,
    /// An index into an Indexed palette, stored as the index.
    Index,
    /// A stencil mask: 255 where the sample paints (decoded value below one half).
    Mask,
}

/// The `/Decode` pairs for `count` components, or `default` when the array is missing or of the
/// wrong length.
fn decode_pairs(dict: &Dict, count: usize, default: (f64, f64)) -> Vec<(f64, f64)> {
    let values: Option<Vec<f64>> = entry(dict, "Decode", "D")
        .and_then(Object::as_array)
        .map(|items| items.iter().filter_map(Object::as_number).collect());
    match values {
        Some(v) if v.len() == 2 * count => (0..count).map(|i| (v[2 * i], v[2 * i + 1])).collect(),
        _ => vec![default; count],
    }
}

/// The table from a raw sample (`0..=maxv`) to its output value, through the `/Decode` pair.
fn build_table((lo, hi): (f64, f64), maxv: u32, kind: Kind) -> [u8; 256] {
    let mut table = [0u8; 256];
    for (s, out) in table.iter_mut().enumerate().take(maxv as usize + 1) {
        let t = lo + s as f64 * (hi - lo) / f64::from(maxv.max(1));
        *out = match kind {
            Kind::Device => (t.clamp(0.0, 1.0) * 255.0).round() as u8,
            Kind::Index => t.round().clamp(0.0, 255.0) as u8,
            Kind::Mask => {
                if t < 0.5 {
                    255
                } else {
                    0
                }
            }
        };
    }
    table
}

fn rgb8(c: crate::graphics::Rgb) -> [u8; 3] {
    let to = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [to(c.r), to(c.g), to(c.b)]
}

/// The colour key `/Mask` array: a `[min max]` range per component, on raw samples.
fn colour_key(dict: &Dict, ncomp: usize, bpc: u8) -> Option<Vec<(u8, u8)>> {
    let values: Vec<i64> = dict
        .get("Mask")
        .and_then(Object::as_array)?
        .iter()
        .filter_map(Object::as_int)
        .collect();
    if values.len() != 2 * ncomp {
        return None;
    }
    let shift = if bpc == 16 { 8 } else { 0 };
    let scale = |v: i64| (v >> shift).clamp(0, 255) as u8;
    Some(
        (0..ncomp)
            .map(|i| (scale(values[2 * i]), scale(values[2 * i + 1])))
            .collect(),
    )
}

/// The alpha of an image from its `/SMask`, or from an explicit `/Mask` stream, resampled to the
/// image size. Explicit masks are only read when the image has no soft mask.
fn soft_alpha(
    doc: &Document<'_>,
    dict: &Dict,
    limits: &Limits,
    width: usize,
    height: usize,
) -> Result<Option<Vec<u8>>, PdfError> {
    for (key, role) in [("SMask", Role::Alpha), ("Mask", Role::Mask)] {
        let Some(object) = dict.get(key) else {
            continue;
        };
        let value = resolve(doc, object)?;
        if let Some(stream) = value.as_stream() {
            let mask = decode_at(doc, ImageBytes::Stream(stream), &stream.dict, limits, role)?;
            let plane = alpha_plane(&mask);
            return Ok(Some(resample(
                &plane,
                (mask.width as usize, mask.height as usize),
                (width, height),
            )));
        }
    }
    Ok(None)
}

/// The alpha values of a decoded mask: the data of a stencil, or the red channel of a gray image.
fn alpha_plane(mask: &DecodedImage) -> Vec<u8> {
    if mask.is_mask {
        mask.data.clone()
    } else {
        mask.data
            .iter()
            .step_by(usize::from(mask.components))
            .copied()
            .collect()
    }
}

/// Nearest-neighbour resampling of one byte per pixel from `src` (`sw` by `sh`) to `dst`.
fn resample(src: &[u8], (sw, sh): (usize, usize), (dw, dh): (usize, usize)) -> Vec<u8> {
    if (sw, sh) == (dw, dh) {
        return src.to_vec();
    }
    let mut out = Vec::with_capacity(dw * dh);
    for y in 0..dh {
        let sy = y * sh / dh;
        for x in 0..dw {
            let sx = x * sw / dw;
            out.push(src.get(sy * sw + sx).copied().unwrap_or(0));
        }
    }
    out
}

/// Everything `assemble` needs to turn samples into output pixels.
struct Plan {
    width: usize,
    height: usize,
    bpc: u8,
    ncomp: usize,
    row_bytes: usize,
    is_mask: bool,
    space: ColorSpace,
    /// One table per component (one for a mask).
    tables: Vec<[u8; 256]>,
    palette: Option<Vec<[u8; 3]>>,
    alpha: Option<Vec<u8>>,
    key: Option<Vec<(u8, u8)>>,
}

/// The raw sample `index` in a row of `bpc`-bit samples, reduced to 8 bits for 16-bit samples.
fn sample_at(row: &[u8], index: usize, bpc: u8) -> u8 {
    match bpc {
        16 => row.get(index * 2).copied().unwrap_or(0),
        8 => row.get(index).copied().unwrap_or(0),
        _ => {
            let bit = index * usize::from(bpc);
            let byte = row.get(bit / 8).copied().unwrap_or(0);
            let shift = 8 - u32::from(bpc) - (bit % 8) as u32;
            (byte >> shift) & ((1u8 << bpc) - 1)
        }
    }
}

fn assemble(samples: &[u8], plan: &Plan, out_comps: usize) -> DecodedImage {
    let mut data = Vec::with_capacity(plan.width * plan.height * out_comps);
    for y in 0..plan.height {
        let row = samples
            .get(y * plan.row_bytes..(y + 1) * plan.row_bytes)
            .unwrap_or(&[]);
        for x in 0..plan.width {
            let i = y * plan.width + x;
            let raw = |c: usize| sample_at(row, x * plan.ncomp + c, plan.bpc);
            let t = |c: usize| plan.tables[c][usize::from(raw(c))];
            if plan.is_mask {
                data.push(t(0));
                continue;
            }
            let rgb = match &plan.space {
                ColorSpace::Rgb => [t(0), t(1), t(2)],
                ColorSpace::Cmyk => {
                    let ink = |c: usize| f64::from(t(c)) / 255.0;
                    let rgb = cmyk_to_rgb(ink(0), ink(1), ink(2), ink(3));
                    [rgb.r, rgb.g, rgb.b].map(|v| (v * 255.0).round() as u8)
                }
                ColorSpace::Indexed { .. } => match &plan.palette {
                    Some(palette) => palette[usize::from(t(0))],
                    None => [0; 3],
                },
                _ => [t(0); 3],
            };
            data.extend_from_slice(&rgb);
            if out_comps == 4 {
                let alpha = match (&plan.alpha, &plan.key) {
                    (Some(alpha), _) => alpha[i],
                    (None, Some(key)) => {
                        let inside = key
                            .iter()
                            .enumerate()
                            .all(|(c, &(lo, hi))| (lo..=hi).contains(&raw(c)));
                        if inside {
                            0
                        } else {
                            255
                        }
                    }
                    (None, None) => 255,
                };
                data.push(alpha);
            }
        }
    }
    DecodedImage {
        width: plan.width as u32,
        height: plan.height as u32,
        components: if plan.is_mask { 1 } else { out_comps as u8 },
        bits: 8,
        data,
        is_mask: plan.is_mask,
    }
}
