//! GIF decoding: every frame of a still or animated GIF, composed on the logical screen, with its
//! delay.
//!
//! Frames are returned as full-screen RGBA images. Transparent palette entries leave the frame
//! below them. Disposal methods 2 and 3 are applied after a frame is shown, as the GIF format
//! describes. Delays come from the graphic control extensions, in hundredths of a second, with a
//! floor of 20 ms, so a delay of 0 or 1 is shown at the floor.

use crate::gif_lzw::decode_lzw;
use crate::image::DecodedImage;
use crate::{Limits, PdfError};

/// Most frames decoded from one GIF. More frames fail with `PdfError::Limit`.
pub const MAX_GIF_FRAMES: usize = 500;
/// The shortest delay a frame is shown for, in milliseconds.
const MIN_FRAME_DELAY_MS: u32 = 20;

/// One frame of a GIF, composed on the logical screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GifFrame {
    /// The whole logical screen after this frame, as RGBA8 with 4 components.
    pub image: DecodedImage,
    /// How long the frame is shown, in milliseconds, at least 20.
    pub delay_ms: u32,
}

/// The graphic control extension that applies to the next image.
#[derive(Clone, Copy, Default)]
struct Control {
    disposal: u8,
    transparent: Option<u8>,
    delay_cs: u16,
}

/// One image block, decoded to RGBA in image-row order.
struct Frame {
    pixels: Vec<u8>,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    control: Control,
}

/// The part of the screen a frame left behind, for its disposal.
struct Pending {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    disposal: u8,
    /// The screen before the frame was drawn, kept for disposal 3.
    before: Option<Vec<u8>>,
}

/// Decodes every frame of a GIF file.
///
/// Fails with `PdfError::Invalid` for a file that is not a GIF, a screen with no pixels, or a
/// first frame that cannot be decoded. A file that ends early keeps the frames decoded so far.
/// Fails with `PdfError::Limit` when the screen is over `limits.max_image_pixels`, there are more
/// than [`MAX_GIF_FRAMES`] frames, or the composed frames total more than `limits.max_bytes`.
pub fn decode_gif(bytes: &[u8], limits: Limits) -> Result<Vec<GifFrame>, PdfError> {
    let mut reader = Reader {
        data: bytes,
        pos: 0,
    };
    let header = reader.take(6)?;
    if header != b"GIF87a" && header != b"GIF89a" {
        return Err(invalid("not a GIF file"));
    }
    let width = usize::from(reader.u16()?);
    let height = usize::from(reader.u16()?);
    if width == 0 || height == 0 {
        return Err(invalid("GIF screen has no pixels"));
    }
    if width * height > limits.max_image_pixels {
        return Err(PdfError::Limit(format!(
            "GIF screen is {width} x {height} pixels, over the limit of {}",
            limits.max_image_pixels
        )));
    }
    let flags = reader.byte()?;
    reader.skip(2)?;
    let global = palette(&mut reader, flags)?;

    let mut screen = Screen {
        width,
        height,
        canvas: vec![0u8; width * height * 4],
        frames: Vec::new(),
        total: 0,
        pending: None,
        limits,
    };
    match screen.read_blocks(&mut reader, &global) {
        Ok(()) => {}
        Err(err @ PdfError::Limit(_)) => return Err(err),
        Err(err) if screen.frames.is_empty() => return Err(err),
        Err(_) => {}
    }
    Ok(screen.frames)
}

/// Reads a colour table when the packed flags say there is one. Its size is `2^(n+1)` entries
/// for `n` in the low three bits.
fn palette(reader: &mut Reader<'_>, flags: u8) -> Result<Vec<u8>, PdfError> {
    if flags & 0x80 == 0 {
        return Ok(Vec::new());
    }
    Ok(reader.take(3 << ((flags & 7) + 1))?.to_vec())
}

/// The logical screen and the frames composed on it so far.
struct Screen {
    width: usize,
    height: usize,
    canvas: Vec<u8>,
    frames: Vec<GifFrame>,
    total: usize,
    pending: Option<Pending>,
    limits: Limits,
}

impl Screen {
    /// Reads blocks up to the trailer, and composes each image block as a frame.
    fn read_blocks(&mut self, reader: &mut Reader<'_>, global: &[u8]) -> Result<(), PdfError> {
        let mut control = Control::default();
        loop {
            match reader.byte()? {
                0x21 => {
                    if reader.byte()? == 0xF9 {
                        control = graphic_control(reader)?;
                    } else {
                        reader.sub_blocks()?;
                    }
                }
                0x2C => {
                    let frame = read_image(reader, global, control)?;
                    control = Control::default();
                    self.push(frame)?;
                }
                0x3B => return Ok(()),
                _ => return Err(invalid("unknown GIF block")),
            }
        }
    }

    /// Composes `frame` on the screen and records the result with its delay.
    fn push(&mut self, frame: Frame) -> Result<(), PdfError> {
        if self.frames.len() >= MAX_GIF_FRAMES {
            return Err(PdfError::Limit(format!(
                "GIF has more than {MAX_GIF_FRAMES} frames"
            )));
        }
        if let Some(previous) = self.pending.take() {
            self.dispose(previous);
        }
        let before = (frame.control.disposal == 3).then(|| self.canvas.clone());
        self.draw(&frame);
        self.total += self.canvas.len();
        if self.total > self.limits.max_bytes {
            return Err(PdfError::Limit(format!(
                "GIF frames total more than {} bytes",
                self.limits.max_bytes
            )));
        }
        let delay_ms = (u32::from(frame.control.delay_cs) * 10).max(MIN_FRAME_DELAY_MS);
        self.frames.push(GifFrame {
            image: DecodedImage {
                width: self.width as u32,
                height: self.height as u32,
                components: 4,
                bits: 8,
                data: self.canvas.clone(),
                is_mask: false,
            },
            delay_ms,
        });
        self.pending = Some(Pending {
            x0: frame.left.min(self.width),
            y0: frame.top.min(self.height),
            x1: (frame.left + frame.width).min(self.width),
            y1: (frame.top + frame.height).min(self.height),
            disposal: frame.control.disposal,
            before,
        });
        Ok(())
    }

    /// Copies the frame's opaque pixels onto the screen.
    fn draw(&mut self, frame: &Frame) {
        for row in 0..frame.height {
            let y = frame.top + row;
            if y >= self.height {
                break;
            }
            for col in 0..frame.width {
                let x = frame.left + col;
                if x >= self.width {
                    break;
                }
                let src = (row * frame.width + col) * 4;
                if frame.pixels[src + 3] == 0 {
                    continue;
                }
                let dst = (y * self.width + x) * 4;
                self.canvas[dst..dst + 4].copy_from_slice(&frame.pixels[src..src + 4]);
            }
        }
    }

    /// Applies the disposal of a frame that has been shown: 2 clears its rectangle to transparent,
    /// and 3 restores the screen from before it was drawn.
    fn dispose(&mut self, previous: Pending) {
        match previous.disposal {
            2 => {
                for y in previous.y0..previous.y1 {
                    let start = (y * self.width + previous.x0) * 4;
                    let end = (y * self.width + previous.x1) * 4;
                    self.canvas[start..end].fill(0);
                }
            }
            3 => {
                if let Some(before) = previous.before {
                    self.canvas = before;
                }
            }
            _ => {}
        }
    }
}

/// Reads a graphic control extension after its label.
fn graphic_control(reader: &mut Reader<'_>) -> Result<Control, PdfError> {
    if reader.byte()? != 4 {
        return Err(invalid("graphic control extension has the wrong size"));
    }
    let packed = reader.byte()?;
    let delay_cs = reader.u16()?;
    let transparent = reader.byte()?;
    reader.byte()?;
    Ok(Control {
        disposal: (packed >> 2) & 7,
        transparent: (packed & 1 != 0).then_some(transparent),
        delay_cs,
    })
}

/// Reads an image descriptor, its palette and its LZW data, and decodes it to RGBA.
fn read_image(reader: &mut Reader<'_>, global: &[u8], control: Control) -> Result<Frame, PdfError> {
    let left = usize::from(reader.u16()?);
    let top = usize::from(reader.u16()?);
    let width = usize::from(reader.u16()?);
    let height = usize::from(reader.u16()?);
    let packed = reader.byte()?;
    if width == 0 || height == 0 {
        return Err(invalid("GIF frame has no pixels"));
    }
    let local = palette(reader, packed)?;
    let table: &[u8] = if local.is_empty() { global } else { &local };
    let min_code_size = reader.byte()?;
    let data = reader.sub_blocks()?;
    let indices = decode_lzw(&data, min_code_size, width * height)?;
    let rows = if packed & 0x40 != 0 {
        interlaced_rows(height)
    } else {
        (0..height).collect()
    };
    let pixels = colours(&indices, width, &rows, table, control.transparent);
    Ok(Frame {
        pixels,
        left,
        top,
        width,
        height,
        control,
    })
}

/// The image row of each stored row of an interlaced image, in storage order.
fn interlaced_rows(height: usize) -> Vec<usize> {
    let passes = [(0, 8), (4, 8), (2, 4), (1, 2)];
    let mut rows = Vec::with_capacity(height);
    for (start, step) in passes {
        rows.extend((start..height).step_by(step));
    }
    rows
}

/// Maps palette indices to RGBA pixels in image-row order. Stored row `s` of the indices is image
/// row `rows[s]`. The transparent index keeps alpha 0, and an index past the palette is black.
fn colours(
    indices: &[u8],
    width: usize,
    rows: &[usize],
    table: &[u8],
    transparent: Option<u8>,
) -> Vec<u8> {
    let mut out = vec![0u8; width * rows.len() * 4];
    for (stored, &row) in rows.iter().enumerate() {
        for col in 0..width {
            let index = indices.get(stored * width + col).copied().unwrap_or(0);
            if transparent == Some(index) {
                continue;
            }
            let base = usize::from(index) * 3;
            let rgb = table.get(base..base + 3).unwrap_or(&[0, 0, 0][..]);
            let at = (row * width + col) * 4;
            out[at..at + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    out
}

/// A cursor over the GIF bytes that fails with `PdfError::Invalid` at the end.
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], PdfError> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|&end| end <= self.data.len())
            .ok_or_else(|| invalid("GIF data ends early"))?;
        let out = &self.data[self.pos..end];
        self.pos = end;
        Ok(out)
    }

    fn skip(&mut self, n: usize) -> Result<(), PdfError> {
        self.take(n).map(|_| ())
    }

    fn byte(&mut self) -> Result<u8, PdfError> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, PdfError> {
        let bytes = self.take(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// Reads data sub-blocks up to the empty terminator, and returns their bytes.
    fn sub_blocks(&mut self) -> Result<Vec<u8>, PdfError> {
        let mut out = Vec::new();
        loop {
            let size = usize::from(self.byte()?);
            if size == 0 {
                return Ok(out);
            }
            out.extend_from_slice(self.take(size)?);
        }
    }
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

#[cfg(test)]
mod tests {
    use super::interlaced_rows;

    #[test]
    fn interlaced_rows_are_stored_in_four_passes() {
        assert_eq!(interlaced_rows(8), vec![0, 4, 2, 6, 1, 3, 5, 7]);
        assert_eq!(interlaced_rows(3), vec![0, 2, 1]);
    }
}
