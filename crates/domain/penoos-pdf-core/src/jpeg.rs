//! A baseline JPEG decoder for `DCTDecode` (ISO/IEC 10918-1), with no external crates.
//!
//! Supported: 8-bit frames with Huffman coding, baseline (SOF0) and extended sequential (SOF1),
//! 1 to 4 components with sampling factors 1 to 4, restart intervals (DRI), and both interleaved
//! and single-component scans. Chroma is upsampled by nearest neighbour. Three components are
//! YCbCr, converted to RGB. Four components are CMYK, or YCCK (Adobe transform 2), converted to
//! CMYK. An Adobe APP14 marker means the CMYK samples are stored inverted, so the output inverts
//! them back, and 255 is always full ink.
//!
//! Not supported, with a clear error: progressive (SOF2), lossless and arithmetic-coded frames,
//! sample precision other than 8 bits, and a frame height given only by a DNL marker. Every read
//! is bounds-checked, and malformed input is an error, never a panic.

use crate::PdfError;

/// `ZIGZAG[k]` is the natural (row-major) index of the k-th coefficient in a scan.
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// A decoded image: 8-bit interleaved samples, one component (gray), three (RGB) or four (CMYK,
/// with 255 as full ink).
#[derive(Debug)]
pub(crate) struct JpegImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) components: u8,
    pub(crate) data: Vec<u8>,
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(format!("DCTDecode: {message}"))
}

fn slice(seg: &[u8], start: usize, len: usize) -> Result<&[u8], PdfError> {
    seg.get(start..start + len)
        .ok_or_else(|| invalid("truncated segment"))
}

fn ceil_div(a: usize, b: usize) -> usize {
    a.div_ceil(b)
}

/// Decodes a JPEG stream. `max_pixels` and `max_bytes` bound the frame before anything is
/// allocated. `color_transform` is the PDF `/ColorTransform` parameter, which overrides the
/// marker-based choice of YCbCr conversion when present.
pub(crate) fn decode(
    data: &[u8],
    max_pixels: usize,
    max_bytes: usize,
    color_transform: Option<bool>,
) -> Result<JpegImage, PdfError> {
    if data.get(..2) != Some(&[0xFF, 0xD8]) {
        return Err(invalid("missing SOI marker"));
    }
    let mut decoder = Decoder {
        tables: Tables {
            dc: std::array::from_fn(|_| None),
            ac: std::array::from_fn(|_| None),
            qt: [None; 4],
            idct: idct_table(),
        },
        frame: None,
        restart: 0,
        adobe: None,
        max_pixels,
        max_bytes,
    };
    let mut pos = 2;
    let mut scanned = false;
    while let Some(marker) = next_marker(data, &mut pos) {
        match marker {
            0xD9 => break,
            0x01 | 0xD0..=0xD8 => continue,
            _ => {}
        }
        let len = match data.get(pos..pos + 2) {
            Some(b) => usize::from(u16::from_be_bytes([b[0], b[1]])),
            None => return Err(invalid("truncated segment length")),
        };
        if len < 2 {
            return Err(invalid("bad segment length"));
        }
        let seg = data
            .get(pos + 2..pos + len)
            .ok_or_else(|| invalid("truncated segment"))?;
        pos += len;
        match marker {
            0xC0 | 0xC1 => decoder.frame_header(seg)?,
            0xC2 => return Err(invalid("progressive JPEG (SOF2) is not supported")),
            0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                return Err(invalid(
                    "lossless and arithmetic-coded JPEG is not supported",
                ));
            }
            0xC4 => decoder.huffman_tables(seg)?,
            0xDB => decoder.quant_tables(seg)?,
            0xDD => {
                let b = slice(seg, 0, 2)?;
                decoder.restart = usize::from(u16::from_be_bytes([b[0], b[1]]));
            }
            0xDA => {
                let bits = BitReader {
                    data,
                    pos,
                    acc: 0,
                    left: 0,
                };
                let frame = decoder
                    .frame
                    .as_mut()
                    .ok_or_else(|| invalid("scan before frame header"))?;
                pos = decode_scan(bits, seg, frame, &decoder.tables, decoder.restart)?;
                scanned = true;
            }
            0xEE if seg.starts_with(b"Adobe") && seg.len() >= 12 => {
                decoder.adobe = Some(seg[11]);
            }
            _ => {}
        }
    }
    if !scanned {
        return Err(invalid("no scan data"));
    }
    decoder.finish(color_transform)
}

/// Advances to the next marker, returning its code and leaving `pos` after it.
fn next_marker(data: &[u8], pos: &mut usize) -> Option<u8> {
    while *pos + 1 < data.len() {
        if data[*pos] == 0xFF && data[*pos + 1] != 0 && data[*pos + 1] != 0xFF {
            let marker = data[*pos + 1];
            *pos += 2;
            return Some(marker);
        }
        *pos += 1;
    }
    None
}

/// A canonical Huffman table, decoded bit by bit (Annex F.2.2.3).
struct Huffman {
    /// Largest code of each length, or -1 when the length has no codes.
    maxcode: [i32; 17],
    /// Smallest code of each length.
    mincode: [i32; 17],
    /// Index in `values` of the first code of each length.
    valptr: [usize; 17],
    values: Vec<u8>,
}

impl Huffman {
    fn new(counts: &[u8; 16], values: Vec<u8>) -> Result<Self, PdfError> {
        let total: usize = counts.iter().map(|&c| usize::from(c)).sum();
        if total != values.len() {
            return Err(invalid("bad Huffman table"));
        }
        let mut table = Huffman {
            maxcode: [-1; 17],
            mincode: [0; 17],
            valptr: [0; 17],
            values,
        };
        let mut code: i32 = 0;
        let mut index = 0usize;
        for (i, &count) in counts.iter().enumerate() {
            let len = i + 1;
            let n = i32::from(count);
            table.valptr[len] = index;
            table.mincode[len] = code;
            code += n;
            if n > 0 {
                table.maxcode[len] = code - 1;
            }
            if code > 1 << len {
                return Err(invalid("bad Huffman table"));
            }
            index += n as usize;
            code <<= 1;
        }
        Ok(table)
    }

    fn decode(&self, bits: &mut BitReader<'_>) -> Result<u8, PdfError> {
        let mut code = 0i32;
        for len in 1..=16 {
            code = (code << 1) | bits.bit() as i32;
            if self.maxcode[len] >= 0 && code >= self.mincode[len] && code <= self.maxcode[len] {
                let index = self.valptr[len] + (code - self.mincode[len]) as usize;
                return self
                    .values
                    .get(index)
                    .copied()
                    .ok_or_else(|| invalid("bad Huffman code"));
            }
        }
        Err(invalid("bad Huffman code"))
    }
}

/// Reads entropy-coded bits, undoing byte stuffing. Past the end of the data, and at a marker,
/// it returns zero bits without consuming the marker.
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    acc: u32,
    left: u32,
}

impl BitReader<'_> {
    fn byte(&mut self) -> u8 {
        loop {
            let Some(&b) = self.data.get(self.pos) else {
                return 0;
            };
            if b != 0xFF {
                self.pos += 1;
                return b;
            }
            match self.data.get(self.pos + 1) {
                Some(0) => {
                    self.pos += 2;
                    return 0xFF;
                }
                Some(0xFF) => self.pos += 1,
                _ => return 0,
            }
        }
    }

    fn bit(&mut self) -> u32 {
        if self.left == 0 {
            self.acc = u32::from(self.byte());
            self.left = 8;
        }
        self.left -= 1;
        (self.acc >> self.left) & 1
    }

    fn bits(&mut self, n: u32) -> u32 {
        (0..n).fold(0, |v, _| (v << 1) | self.bit())
    }

    /// Discards the partial byte and skips to the next RSTn marker.
    fn restart(&mut self) -> Result<(), PdfError> {
        self.acc = 0;
        self.left = 0;
        let mut i = self.pos;
        while i + 1 < self.data.len() {
            if self.data[i] == 0xFF {
                let marker = self.data[i + 1];
                if (0xD0..=0xD7).contains(&marker) {
                    self.pos = i + 2;
                    return Ok(());
                }
                if marker != 0 && marker != 0xFF {
                    break;
                }
            }
            i += 1;
        }
        Err(invalid("missing restart marker"))
    }
}

#[derive(Clone, Copy)]
struct Component {
    id: u8,
    h: usize,
    v: usize,
    tq: usize,
}

/// One component's samples at full frame size, padded to whole MCUs.
struct Plane {
    stride: usize,
    data: Vec<u8>,
}

struct Frame {
    width: usize,
    height: usize,
    comps: Vec<Component>,
    hmax: usize,
    vmax: usize,
    mcux: usize,
    mcuy: usize,
    planes: Vec<Plane>,
}

struct Tables {
    dc: [Option<Huffman>; 4],
    ac: [Option<Huffman>; 4],
    qt: [Option<[u16; 64]>; 4],
    /// `idct[x][u] = c(u) / 2 * cos((2x + 1) u pi / 16)`, so a 2-D IDCT is two 8-point passes.
    idct: [[f32; 8]; 8],
}

struct Decoder {
    tables: Tables,
    frame: Option<Frame>,
    restart: usize,
    adobe: Option<u8>,
    max_pixels: usize,
    max_bytes: usize,
}

fn idct_table() -> [[f32; 8]; 8] {
    let mut t = [[0f32; 8]; 8];
    for (x, row) in t.iter_mut().enumerate() {
        for (u, cell) in row.iter_mut().enumerate() {
            let c = if u == 0 {
                std::f32::consts::FRAC_1_SQRT_2
            } else {
                1.0
            };
            let angle = ((2 * x + 1) * u) as f32 * std::f32::consts::PI / 16.0;
            *cell = 0.5 * c * angle.cos();
        }
    }
    t
}

impl Decoder {
    fn frame_header(&mut self, seg: &[u8]) -> Result<(), PdfError> {
        if self.frame.is_some() {
            return Err(invalid("more than one frame header"));
        }
        let head = slice(seg, 0, 6)?;
        if head[0] != 8 {
            return Err(invalid("only 8-bit samples are supported"));
        }
        let height = usize::from(u16::from_be_bytes([head[1], head[2]]));
        let width = usize::from(u16::from_be_bytes([head[3], head[4]]));
        let count = usize::from(head[5]);
        if !(1..=4).contains(&count) {
            return Err(invalid("bad component count"));
        }
        let mut comps = Vec::with_capacity(count);
        let specs = slice(seg, 6, 3 * count)?;
        for i in 0..count {
            let spec = &specs[3 * i..3 * i + 3];
            let h = usize::from(spec[1] >> 4);
            let v = usize::from(spec[1] & 15);
            let tq = usize::from(spec[2]);
            if !(1..=4).contains(&h) || !(1..=4).contains(&v) || tq > 3 {
                return Err(invalid("bad sampling factors or quantization table"));
            }
            comps.push(Component {
                id: spec[0],
                h,
                v,
                tq,
            });
        }
        if width == 0 {
            return Err(invalid("zero width"));
        }
        if height == 0 {
            return Err(invalid("zero height (DNL is not supported)"));
        }
        let pixels = width
            .checked_mul(height)
            .filter(|&p| p <= self.max_pixels)
            .ok_or_else(|| {
                PdfError::Limit(format!(
                    "DCTDecode: {width} x {height} pixels exceed the image limit"
                ))
            })?;
        if pixels.checked_mul(count).is_none_or(|b| b > self.max_bytes) {
            return Err(PdfError::Limit(
                "DCTDecode: decoded image exceeds the byte limit".to_owned(),
            ));
        }
        let hmax = comps.iter().map(|c| c.h).max().unwrap_or(1);
        let vmax = comps.iter().map(|c| c.v).max().unwrap_or(1);
        let mcux = ceil_div(width, 8 * hmax);
        let mcuy = ceil_div(height, 8 * vmax);
        let planes = comps
            .iter()
            .map(|c| {
                let stride = mcux * c.h * 8;
                Plane {
                    stride,
                    data: vec![0; stride * mcuy * c.v * 8],
                }
            })
            .collect();
        self.frame = Some(Frame {
            width,
            height,
            comps,
            hmax,
            vmax,
            mcux,
            mcuy,
            planes,
        });
        Ok(())
    }

    fn huffman_tables(&mut self, seg: &[u8]) -> Result<(), PdfError> {
        let mut rest = seg;
        while let Some(&head) = rest.first() {
            let class = head >> 4;
            let id = usize::from(head & 15);
            if class > 1 || id > 3 {
                return Err(invalid("bad Huffman table selector"));
            }
            let counts: [u8; 16] = slice(rest, 1, 16)?
                .try_into()
                .map_err(|_| invalid("truncated Huffman table"))?;
            let total: usize = counts.iter().map(|&c| usize::from(c)).sum();
            let values = slice(rest, 17, total)?.to_vec();
            let table = Huffman::new(&counts, values)?;
            if class == 0 {
                self.tables.dc[id] = Some(table);
            } else {
                self.tables.ac[id] = Some(table);
            }
            rest = rest.get(17 + total..).unwrap_or(&[]);
        }
        Ok(())
    }

    fn quant_tables(&mut self, seg: &[u8]) -> Result<(), PdfError> {
        let mut rest = seg;
        while let Some(&head) = rest.first() {
            let precision = head >> 4;
            let id = usize::from(head & 15);
            if precision > 1 || id > 3 {
                return Err(invalid("bad quantization table selector"));
            }
            let width = if precision == 0 { 1 } else { 2 };
            let body = slice(rest, 1, 64 * width)?;
            let mut table = [0u16; 64];
            for (k, &n) in ZIGZAG.iter().enumerate() {
                table[n] = if width == 1 {
                    u16::from(body[k])
                } else {
                    u16::from_be_bytes([body[2 * k], body[2 * k + 1]])
                };
            }
            self.tables.qt[id] = Some(table);
            rest = rest.get(1 + 64 * width..).unwrap_or(&[]);
        }
        Ok(())
    }

    /// Converts the decoded planes to output samples, applying colour transforms and upsampling.
    fn finish(self, color_transform: Option<bool>) -> Result<JpegImage, PdfError> {
        let frame = self.frame.ok_or_else(|| invalid("no frame header"))?;
        let count = frame.comps.len();
        let rgb_ids = count == 3 && frame.comps.iter().map(|c| c.id).eq(*b"RGB");
        let ycc = match color_transform {
            Some(flag) => flag,
            None => match self.adobe {
                Some(transform) => transform != 0,
                None => count == 3 && !rgb_ids,
            },
        };
        let invert = count == 4 && self.adobe.is_some();
        let mut out = Vec::with_capacity(frame.width * frame.height * count);
        for y in 0..frame.height {
            for x in 0..frame.width {
                let mut px = [0u8; 4];
                for (c, comp) in frame.comps.iter().enumerate() {
                    let plane = &frame.planes[c];
                    let sx = x * comp.h / frame.hmax;
                    let sy = y * comp.v / frame.vmax;
                    px[c] = plane.data.get(sy * plane.stride + sx).copied().unwrap_or(0);
                }
                if ycc && count == 3 {
                    let rgb = ycc_to_rgb(px[0], px[1], px[2]);
                    px[..3].copy_from_slice(&rgb);
                } else if ycc && count == 4 {
                    let rgb = ycc_to_rgb(px[0], px[1], px[2]);
                    px[0] = 255 - rgb[0];
                    px[1] = 255 - rgb[1];
                    px[2] = 255 - rgb[2];
                }
                if invert {
                    for v in &mut px[..count] {
                        *v = 255 - *v;
                    }
                }
                out.extend_from_slice(&px[..count]);
            }
        }
        Ok(JpegImage {
            width: frame.width as u32,
            height: frame.height as u32,
            components: count as u8,
            data: out,
        })
    }
}

fn ycc_to_rgb(y: u8, cb: u8, cr: u8) -> [u8; 3] {
    let (y, cb, cr) = (f32::from(y), f32::from(cb) - 128.0, f32::from(cr) - 128.0);
    let clamp = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    [
        clamp(y + 1.402 * cr),
        clamp(y - 0.344_136 * cb - 0.714_136 * cr),
        clamp(y + 1.772 * cb),
    ]
}

/// Decodes one scan starting at `bits.pos`, returning the position after its entropy-coded data.
fn decode_scan(
    mut bits: BitReader<'_>,
    seg: &[u8],
    frame: &mut Frame,
    tables: &Tables,
    restart: usize,
) -> Result<usize, PdfError> {
    let count = usize::from(
        *seg.first()
            .ok_or_else(|| invalid("truncated scan header"))?,
    );
    if !(1..=4).contains(&count) || seg.len() < 1 + 2 * count + 3 {
        return Err(invalid("bad scan header"));
    }
    // Each unit is (component index, DC table, AC table).
    let mut units = Vec::with_capacity(count);
    for i in 0..count {
        let id = seg[1 + 2 * i];
        let selectors = seg[2 + 2 * i];
        let ci = frame
            .comps
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| invalid("scan refers to an unknown component"))?;
        let (td, ta) = (usize::from(selectors >> 4), usize::from(selectors & 15));
        if td > 3 || ta > 3 || tables.dc[td].is_none() || tables.ac[ta].is_none() {
            return Err(invalid("missing Huffman table"));
        }
        if tables.qt[frame.comps[ci].tq].is_none() {
            return Err(invalid("missing quantization table"));
        }
        units.push((ci, td, ta));
    }

    let mut preds = [0i32; 4];
    let mut done = 0usize;
    if count == 1 {
        let (ci, ..) = units[0];
        let c = frame.comps[ci];
        let cols = ceil_div(ceil_div(frame.width * c.h, frame.hmax), 8);
        let rows = ceil_div(ceil_div(frame.height * c.v, frame.vmax), 8);
        for by in 0..rows {
            for bx in 0..cols {
                if restart > 0 && done == restart {
                    bits.restart()?;
                    preds = [0; 4];
                    done = 0;
                }
                decode_block(&mut bits, frame, tables, units[0], &mut preds[ci], (bx, by))?;
                done += 1;
            }
        }
    } else {
        for my in 0..frame.mcuy {
            for mx in 0..frame.mcux {
                if restart > 0 && done == restart {
                    bits.restart()?;
                    preds = [0; 4];
                    done = 0;
                }
                for &unit in &units {
                    let c = frame.comps[unit.0];
                    for v in 0..c.v {
                        for h in 0..c.h {
                            let at = (mx * c.h + h, my * c.v + v);
                            decode_block(&mut bits, frame, tables, unit, &mut preds[unit.0], at)?;
                        }
                    }
                }
                done += 1;
            }
        }
    }
    Ok(bits.pos)
}

/// Decodes one 8x8 block of component `unit.0` at block coordinates `(bx, by)` into its plane.
fn decode_block(
    bits: &mut BitReader<'_>,
    frame: &mut Frame,
    tables: &Tables,
    unit: (usize, usize, usize),
    pred: &mut i32,
    (bx, by): (usize, usize),
) -> Result<(), PdfError> {
    let (ci, td, ta) = unit;
    let (Some(dc), Some(ac), Some(q)) = (
        tables.dc[td].as_ref(),
        tables.ac[ta].as_ref(),
        tables.qt[frame.comps[ci].tq].as_ref(),
    ) else {
        return Err(invalid("missing Huffman or quantization table"));
    };
    let coef = read_block(bits, dc, ac, pred, q)?;
    let plane = &mut frame.planes[ci];
    let stride = plane.stride;
    idct_into(
        &coef,
        &tables.idct,
        &mut plane.data,
        stride,
        (bx * 8, by * 8),
    );
    Ok(())
}

/// Reads the Huffman-coded coefficients of one block and dequantizes them, in natural order.
fn read_block(
    bits: &mut BitReader<'_>,
    dc: &Huffman,
    ac: &Huffman,
    pred: &mut i32,
    q: &[u16; 64],
) -> Result<[f32; 64], PdfError> {
    let mut coef = [0f32; 64];
    let category = dc.decode(bits)?;
    if category > 15 {
        return Err(invalid("bad DC category"));
    }
    let diff = extend(bits.bits(u32::from(category)), u32::from(category));
    *pred = pred.saturating_add(diff);
    coef[0] = *pred as f32 * f32::from(q[0]);
    let mut k = 1;
    while k < 64 {
        let rs = ac.decode(bits)?;
        let (run, size) = (usize::from(rs >> 4), u32::from(rs & 15));
        if size == 0 {
            if run == 15 {
                k += 16;
                continue;
            }
            break;
        }
        k += run;
        if k > 63 {
            return Err(invalid("bad AC coefficient index"));
        }
        let value = extend(bits.bits(size), size);
        let n = ZIGZAG[k];
        coef[n] = value as f32 * f32::from(q[n]);
        k += 1;
    }
    Ok(coef)
}

/// Sign-extends a `size`-bit magnitude (F.2.2.1).
fn extend(v: u32, size: u32) -> i32 {
    if size == 0 {
        0
    } else if v < 1 << (size - 1) {
        v as i32 - (1 << size) + 1
    } else {
        v as i32
    }
}

/// The 2-D inverse DCT of `coef`, level-shifted and clamped into the plane at `(x0, y0)`.
fn idct_into(
    coef: &[f32; 64],
    table: &[[f32; 8]; 8],
    out: &mut [u8],
    stride: usize,
    (x0, y0): (usize, usize),
) {
    let mut tmp = [0f32; 64];
    for (y, row) in table.iter().enumerate() {
        for u in 0..8 {
            tmp[y * 8 + u] = (0..8).map(|v| row[v] * coef[v * 8 + u]).sum();
        }
    }
    for y in 0..8 {
        let row_tmp = &tmp[y * 8..y * 8 + 8];
        for (x, trow) in table.iter().enumerate() {
            let s: f32 = trow.iter().zip(row_tmp).map(|(t, v)| t * v).sum();
            if let Some(cell) = out.get_mut((y0 + y) * stride + x0 + x) {
                *cell = (s + 128.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: &[u8] = include_bytes!("../tests/fixtures/red16.jpg");
    const GRADIENT: &[u8] = include_bytes!("../tests/fixtures/gradient32.jpg");

    fn decode_ok(data: &[u8]) -> JpegImage {
        decode(data, 1 << 20, 1 << 24, None).expect("valid JPEG")
    }

    fn max_diff(img: &JpegImage, expected: impl Fn(usize, usize) -> [u8; 3]) -> i32 {
        let mut worst = 0;
        for y in 0..img.height as usize {
            for x in 0..img.width as usize {
                let i = (y * img.width as usize + x) * 3;
                let want = expected(x, y);
                for c in 0..3 {
                    let d = (i32::from(img.data[i + c]) - i32::from(want[c])).abs();
                    worst = worst.max(d);
                }
            }
        }
        worst
    }

    #[test]
    fn solid_red_fixture_decodes_to_red() {
        let img = decode_ok(RED);
        assert_eq!((img.width, img.height, img.components), (16, 16, 3));
        assert!(max_diff(&img, |_, _| [255, 0, 0]) <= 6);
    }

    #[test]
    fn gradient_fixture_tracks_its_source_colours() {
        let img = decode_ok(GRADIENT);
        assert_eq!((img.width, img.height), (32, 32));
        // The source is (8x, 8y, 128). Chroma is subsampled, so allow for the gradient's slope.
        assert!(max_diff(&img, |x, y| [(8 * x) as u8, (8 * y) as u8, 128]) <= 16);
    }

    #[test]
    fn progressive_jpeg_is_refused_with_a_clear_error() {
        let mut data = RED.to_vec();
        let at = data
            .windows(2)
            .position(|w| w == [0xFF, 0xC0])
            .expect("baseline marker");
        data[at + 1] = 0xC2;
        let err = decode(&data, 1 << 20, 1 << 24, None).unwrap_err();
        assert!(err.to_string().contains("progressive"), "{err}");
    }

    #[test]
    fn frame_over_the_limits_is_refused_before_decoding() {
        assert!(matches!(
            decode(RED, 255, 1 << 24, None),
            Err(PdfError::Limit(_))
        ));
        assert!(matches!(
            decode(RED, 1 << 20, 256 * 3 - 1, None),
            Err(PdfError::Limit(_))
        ));
    }

    #[test]
    fn truncated_prefixes_never_panic() {
        for fixture in [RED, GRADIENT] {
            for len in 0..fixture.len() {
                let _ = decode(&fixture[..len], 1 << 20, 1 << 24, None);
            }
        }
    }

    /// A small xorshift generator, so the fuzz cases are reproducible.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
    }

    #[test]
    fn seeded_mutations_never_panic() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let solid = solid_jpeg(
            24,
            20,
            &[(2, 2), (1, 1), (1, 1)],
            &[120, 90, 170],
            Opts {
                restart: 2,
                ..Opts::default()
            },
        );
        for seed in [RED, GRADIENT, solid.as_slice()] {
            for _ in 0..1500 {
                let mut data = seed.to_vec();
                for _ in 0..1 + rng.below(4) {
                    let at = rng.below(data.len());
                    data[at] = rng.next() as u8;
                }
                if rng.below(4) == 0 {
                    let cut = rng.below(data.len());
                    data.truncate(cut);
                }
                let _ = decode(&data, 1 << 16, 1 << 22, None);
            }
        }
    }

    /// Options for the test writer.
    #[derive(Clone, Copy, Default)]
    struct Opts {
        adobe: Option<u8>,
        restart: u16,
        separate_scans: bool,
    }

    /// Appends a marker segment with its two-byte length.
    fn segment(out: &mut Vec<u8>, marker: u8, body: &[u8]) {
        out.extend([0xFF, marker]);
        out.extend(((body.len() + 2) as u16).to_be_bytes());
        out.extend_from_slice(body);
    }

    /// Writes Huffman codes MSB first, stuffing a zero after each 0xFF byte.
    struct BitSink<'a> {
        out: &'a mut Vec<u8>,
        acc: u32,
        n: u32,
    }

    impl BitSink<'_> {
        fn put(&mut self, value: u32, count: u32) {
            for i in (0..count).rev() {
                self.acc = (self.acc << 1) | ((value >> i) & 1);
                self.n += 1;
                if self.n == 8 {
                    let byte = self.acc as u8;
                    self.out.push(byte);
                    if byte == 0xFF {
                        self.out.push(0);
                    }
                    self.acc = 0;
                    self.n = 0;
                }
            }
        }

        fn flush(&mut self) {
            while self.n != 0 {
                self.put(1, 1);
            }
        }
    }

    /// A JPEG of one solid colour: `values[c]` is the sample of component `c`. Quantization is
    /// all ones, so each block's DC coefficient is exact. Restart markers and one scan per
    /// component are optional.
    fn solid_jpeg(
        width: u16,
        height: u16,
        sampling: &[(u8, u8)],
        values: &[u8],
        opts: Opts,
    ) -> Vec<u8> {
        let (w, h) = (usize::from(width), usize::from(height));
        let mut out = vec![0xFF, 0xD8];
        if let Some(transform) = opts.adobe {
            let mut app = b"Adobe".to_vec();
            app.extend([0, 100, 0, 0, 0, 0, transform]);
            segment(&mut out, 0xEE, &app);
        }
        segment(&mut out, 0xDB, &[&[0u8][..], &[1u8; 64][..]].concat());
        let mut sof = vec![8];
        sof.extend(height.to_be_bytes());
        sof.extend(width.to_be_bytes());
        sof.push(sampling.len() as u8);
        for (i, &(hf, vf)) in sampling.iter().enumerate() {
            sof.extend([i as u8 + 1, hf << 4 | vf, 0]);
        }
        segment(&mut out, 0xC0, &sof);
        let mut dc = vec![0x00, 0, 0, 0, 13];
        dc.extend([0u8; 12]);
        dc.extend(0..=12u8);
        segment(&mut out, 0xC4, &dc);
        let mut ac = vec![0x10, 1];
        ac.extend([0u8; 15]);
        ac.push(0x00);
        segment(&mut out, 0xC4, &ac);
        if opts.restart > 0 {
            segment(&mut out, 0xDD, &opts.restart.to_be_bytes());
        }

        let hmax = sampling.iter().map(|s| usize::from(s.0)).max().unwrap_or(1);
        let vmax = sampling.iter().map(|s| usize::from(s.1)).max().unwrap_or(1);
        let mcus = (w.div_ceil(8 * hmax), h.div_ceil(8 * vmax));
        let mut scans: Vec<(Vec<usize>, Vec<Vec<usize>>)> = Vec::new();
        if opts.separate_scans {
            for (i, &(hf, vf)) in sampling.iter().enumerate() {
                let cols = (w * usize::from(hf)).div_ceil(hmax).div_ceil(8);
                let rows = (h * usize::from(vf)).div_ceil(vmax).div_ceil(8);
                scans.push((vec![i], vec![vec![i]; cols * rows]));
            }
        } else {
            let mut units = Vec::new();
            for _ in 0..mcus.0 * mcus.1 {
                let mut unit = Vec::new();
                for (i, &(hf, vf)) in sampling.iter().enumerate() {
                    unit.extend(std::iter::repeat_n(i, usize::from(hf) * usize::from(vf)));
                }
                units.push(unit);
            }
            scans.push(((0..sampling.len()).collect(), units));
        }
        for (comps, units) in scans {
            let mut header = vec![comps.len() as u8];
            for &c in &comps {
                header.extend([c as u8 + 1, 0]);
            }
            header.extend([0, 63, 0]);
            segment(&mut out, 0xDA, &header);
            let mut sink = BitSink {
                out: &mut out,
                acc: 0,
                n: 0,
            };
            let mut preds = [0i32; 4];
            for (n, unit) in units.iter().enumerate() {
                if opts.restart > 0 && n > 0 && n % usize::from(opts.restart) == 0 {
                    sink.flush();
                    let k = n / usize::from(opts.restart);
                    sink.out.extend([0xFF, 0xD0 + ((k - 1) % 8) as u8]);
                    preds = [0; 4];
                }
                for &c in unit {
                    let coef = 8 * (i32::from(values[c]) - 128);
                    let diff = coef - preds[c];
                    preds[c] = coef;
                    let size = 32 - diff.unsigned_abs().leading_zeros();
                    sink.put(size, 4);
                    if size > 0 {
                        let bits = if diff > 0 {
                            diff
                        } else {
                            diff + (1 << size) - 1
                        };
                        sink.put(bits as u32, size);
                    }
                    sink.put(0, 1);
                }
            }
            sink.flush();
        }
        out.extend([0xFF, 0xD9]);
        out
    }

    fn ycc(r: u8, g: u8, b: u8) -> [u8; 3] {
        let (r, g, b) = (f32::from(r), f32::from(g), f32::from(b));
        [
            (0.299 * r + 0.587 * g + 0.114 * b).round() as u8,
            (-0.168_736 * r - 0.331_264 * g + 0.5 * b + 128.0).round() as u8,
            (0.5 * r - 0.418_688 * g - 0.081_312 * b + 128.0).round() as u8,
        ]
    }

    fn all_pixels(img: &JpegImage, want: &[u8], tolerance: i32) {
        let nc = usize::from(img.components);
        assert_eq!(want.len(), nc);
        for px in img.data.chunks_exact(nc) {
            for (got, exp) in px.iter().zip(want) {
                assert!(
                    (i32::from(*got) - i32::from(*exp)).abs() <= tolerance,
                    "pixel {px:?} != {want:?}"
                );
            }
        }
    }

    #[test]
    fn ycbcr_solid_colour_converts_back_to_rgb() {
        let [y, cb, cr] = ycc(200, 100, 50);
        let jpeg = solid_jpeg(
            40,
            24,
            &[(2, 2), (1, 1), (1, 1)],
            &[y, cb, cr],
            Opts::default(),
        );
        let img = decode_ok(&jpeg);
        assert_eq!((img.width, img.height, img.components), (40, 24, 3));
        all_pixels(&img, &[200, 100, 50], 3);
    }

    #[test]
    fn adobe_transform_zero_leaves_rgb_alone() {
        let jpeg = solid_jpeg(
            16,
            8,
            &[(1, 1), (1, 1), (1, 1)],
            &[200, 100, 50],
            Opts {
                adobe: Some(0),
                ..Opts::default()
            },
        );
        all_pixels(&decode_ok(&jpeg), &[200, 100, 50], 1);
    }

    #[test]
    fn adobe_cmyk_samples_are_inverted_back_to_ink() {
        // Ink (0, 128, 255, 0) is stored inverted, as Adobe writers do.
        let jpeg = solid_jpeg(
            16,
            16,
            &[(1, 1), (1, 1), (1, 1), (1, 1)],
            &[255, 127, 0, 255],
            Opts {
                adobe: Some(0),
                ..Opts::default()
            },
        );
        let img = decode_ok(&jpeg);
        assert_eq!(img.components, 4);
        all_pixels(&img, &[0, 128, 255, 0], 1);
    }

    #[test]
    fn ycck_is_converted_then_inverted() {
        // libjpeg's YCCK: R = 255 - stored C, and K is stored as it is. Here the ink is
        // (0, 128, 255, 0), so R = ink C, G = ink M, B = ink Y, and K is stored as 255 - ink K.
        let [y, cb, cr] = ycc(0, 128, 255);
        let jpeg = solid_jpeg(
            16,
            16,
            &[(1, 1), (1, 1), (1, 1), (1, 1)],
            &[y, cb, cr, 255],
            Opts {
                adobe: Some(2),
                ..Opts::default()
            },
        );
        all_pixels(&decode_ok(&jpeg), &[0, 128, 255, 0], 3);
    }

    #[test]
    fn restart_markers_and_separate_scans_decode_partial_mcus() {
        let [y, cb, cr] = ycc(10, 200, 90);
        for separate_scans in [false, true] {
            let jpeg = solid_jpeg(
                41,
                27,
                &[(2, 2), (1, 1), (1, 1)],
                &[y, cb, cr],
                Opts {
                    restart: 3,
                    separate_scans,
                    ..Opts::default()
                },
            );
            let img = decode_ok(&jpeg);
            assert_eq!((img.width, img.height), (41, 27));
            all_pixels(&img, &[10, 200, 90], 3);
        }
    }

    #[test]
    fn grayscale_solid_is_one_component() {
        let jpeg = solid_jpeg(9, 9, &[(1, 1)], &[77], Opts::default());
        let img = decode_ok(&jpeg);
        assert_eq!(img.components, 1);
        all_pixels(&img, &[77], 0);
    }

    #[test]
    fn a_missing_restart_marker_is_an_error() {
        let jpeg = solid_jpeg(
            32,
            8,
            &[(1, 1)],
            &[50],
            Opts {
                restart: 1,
                ..Opts::default()
            },
        );
        let at = jpeg
            .windows(2)
            .position(|w| w == [0xFF, 0xD0])
            .expect("restart marker");
        let mut broken = jpeg.clone();
        broken[at + 1] = 0xD9;
        assert!(decode(&broken, 1 << 16, 1 << 20, None).is_err());
    }
}
