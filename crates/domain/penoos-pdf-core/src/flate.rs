//! FlateDecode: a zlib stream (RFC 1950) of DEFLATE data (RFC 1951), decoded with a hard output
//! limit.
//!
//! The decoder is written here so the core keeps no dependencies. Every read is bounds-checked,
//! and bad input is a `PdfError`, never a panic. The output limit stops decompression bombs before
//! they fill memory. A trailing Adler-32 is checked when present. A stream that ends before its
//! trailer is accepted, because PDF producers often truncate it.

use crate::PdfError;

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

/// Decodes a zlib stream and returns at most `max_out` bytes.
///
/// Fails with [`PdfError::Limit`] when the output would exceed `max_out`, and with
/// [`PdfError::Invalid`] for a bad header, bad data, or a checksum mismatch.
pub fn flate_decode(data: &[u8], max_out: usize) -> Result<Vec<u8>, PdfError> {
    let [cmf, flg, rest @ ..] = data else {
        return Err(invalid("zlib header is truncated"));
    };
    let (cmf, flg) = (*cmf, *flg);
    if cmf & 0x0f != 8 || cmf >> 4 > 7 {
        return Err(invalid("not a DEFLATE zlib stream"));
    }
    if (u16::from(cmf) << 8 | u16::from(flg)) % 31 != 0 {
        return Err(invalid("bad zlib header check"));
    }
    if flg & 0x20 != 0 {
        return Err(invalid("zlib preset dictionaries are not supported"));
    }
    let (out, used) = inflate(rest, max_out)?;
    if let [a, b, c, d, ..] = &rest[used..] {
        if u32::from_be_bytes([*a, *b, *c, *d]) != adler32(&out) {
            return Err(invalid("zlib checksum mismatch"));
        }
    }
    Ok(out)
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

fn over_limit() -> PdfError {
    PdfError::Limit("decoded stream exceeds the output limit".to_owned())
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    b << 16 | a
}

/// Inflates raw DEFLATE data. Returns the output and the number of input bytes used.
fn inflate(data: &[u8], max_out: usize) -> Result<(Vec<u8>, usize), PdfError> {
    let mut bits = Bits::new(data);
    let mut out = Vec::new();
    loop {
        let last = bits.bits(1)? == 1;
        match bits.bits(2)? {
            0 => stored(&mut bits, &mut out, max_out)?,
            1 => {
                let (literals, distances) = fixed_tables()?;
                codes(&mut bits, &mut out, &literals, &distances, max_out)?;
            }
            2 => {
                let (literals, distances) = dynamic_tables(&mut bits)?;
                codes(&mut bits, &mut out, &literals, &distances, max_out)?;
            }
            _ => return Err(invalid("reserved DEFLATE block type")),
        }
        if last {
            return Ok((out, bits.pos));
        }
    }
}

/// Reads bits least-significant first, as DEFLATE packs them.
struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
    buffer: u32,
    count: u32,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            buffer: 0,
            count: 0,
        }
    }

    fn bit(&mut self) -> Result<u32, PdfError> {
        if self.count == 0 {
            let byte = *self
                .data
                .get(self.pos)
                .ok_or_else(|| invalid("DEFLATE data is truncated"))?;
            self.pos += 1;
            self.buffer = u32::from(byte);
            self.count = 8;
        }
        let bit = self.buffer & 1;
        self.buffer >>= 1;
        self.count -= 1;
        Ok(bit)
    }

    fn bits(&mut self, count: u32) -> Result<u32, PdfError> {
        let mut value = 0;
        for i in 0..count {
            value |= self.bit()? << i;
        }
        Ok(value)
    }

    /// Drops the bits left in the current byte, so the next read starts on a byte boundary.
    fn align(&mut self) {
        self.buffer = 0;
        self.count = 0;
    }

    fn take_bytes(&mut self, count: usize) -> Result<&'a [u8], PdfError> {
        let data = self.data;
        let end = self
            .pos
            .checked_add(count)
            .filter(|end| *end <= data.len())
            .ok_or_else(|| invalid("DEFLATE data is truncated"))?;
        let slice = &data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }
}

/// A canonical Huffman code, decoded one bit at a time.
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Result<Self, PdfError> {
        let mut counts = [0u16; 16];
        for &length in lengths {
            counts[usize::from(length)] += 1;
        }
        counts[0] = 0;
        let mut left: i32 = 1;
        for &count in &counts[1..] {
            left = (left << 1) - i32::from(count);
            if left < 0 {
                return Err(invalid("over-subscribed Huffman code"));
            }
        }
        let mut offsets = [0usize; 16];
        for len in 1..15 {
            offsets[len + 1] = offsets[len] + usize::from(counts[len]);
        }
        let coded = lengths.iter().filter(|&&length| length != 0).count();
        let mut symbols = vec![0u16; coded];
        for (symbol, &length) in lengths.iter().enumerate() {
            if length != 0 {
                let slot = &mut offsets[usize::from(length)];
                symbols[*slot] = symbol as u16;
                *slot += 1;
            }
        }
        Ok(Self { counts, symbols })
    }

    fn decode(&self, bits: &mut Bits) -> Result<u16, PdfError> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16 {
            code |= bits.bit()? as i32;
            let count = i32::from(self.counts[len]);
            if code - count < first {
                let position = index + (code - first);
                return self
                    .symbols
                    .get(position as usize)
                    .copied()
                    .ok_or_else(|| invalid("bad Huffman code"));
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err(invalid("bad Huffman code"))
    }
}

fn stored(bits: &mut Bits, out: &mut Vec<u8>, max_out: usize) -> Result<(), PdfError> {
    bits.align();
    let header = bits.take_bytes(4)?;
    let length = u16::from_le_bytes([header[0], header[1]]);
    let inverse = u16::from_le_bytes([header[2], header[3]]);
    if length != !inverse {
        return Err(invalid("stored block length check failed"));
    }
    if out.len() + usize::from(length) > max_out {
        return Err(over_limit());
    }
    out.extend_from_slice(bits.take_bytes(usize::from(length))?);
    Ok(())
}

fn fixed_tables() -> Result<(Huffman, Huffman), PdfError> {
    let mut lengths = [0u8; 288];
    lengths[..144].fill(8);
    lengths[144..256].fill(9);
    lengths[256..280].fill(7);
    lengths[280..].fill(8);
    Ok((Huffman::new(&lengths)?, Huffman::new(&[5u8; 30])?))
}

fn dynamic_tables(bits: &mut Bits) -> Result<(Huffman, Huffman), PdfError> {
    let literal_count = bits.bits(5)? as usize + 257;
    let distance_count = bits.bits(5)? as usize + 1;
    let code_length_count = bits.bits(4)? as usize + 4;
    if literal_count > 286 || distance_count > 30 {
        return Err(invalid("too many DEFLATE codes"));
    }
    let mut code_lengths = [0u8; 19];
    for &index in &CODE_LENGTH_ORDER[..code_length_count] {
        code_lengths[index] = bits.bits(3)? as u8;
    }
    let code_length_code = Huffman::new(&code_lengths)?;

    let total = literal_count + distance_count;
    let mut lengths: Vec<u8> = Vec::with_capacity(total);
    while lengths.len() < total {
        let symbol = code_length_code.decode(bits)?;
        match symbol {
            0..=15 => lengths.push(symbol as u8),
            16 => {
                let previous = *lengths
                    .last()
                    .ok_or_else(|| invalid("repeat code with no previous length"))?;
                let repeat = 3 + bits.bits(2)? as usize;
                lengths.extend(std::iter::repeat_n(previous, repeat));
            }
            17 => {
                let repeat = 3 + bits.bits(3)? as usize;
                lengths.extend(std::iter::repeat_n(0, repeat));
            }
            18 => {
                let repeat = 11 + bits.bits(7)? as usize;
                lengths.extend(std::iter::repeat_n(0, repeat));
            }
            _ => return Err(invalid("bad code length symbol")),
        }
        if lengths.len() > total {
            return Err(invalid("code lengths overflow their block"));
        }
    }
    if lengths[256] == 0 {
        return Err(invalid("DEFLATE block has no end-of-block code"));
    }
    Ok((
        Huffman::new(&lengths[..literal_count])?,
        Huffman::new(&lengths[literal_count..])?,
    ))
}

fn codes(
    bits: &mut Bits,
    out: &mut Vec<u8>,
    literals: &Huffman,
    distances: &Huffman,
    max_out: usize,
) -> Result<(), PdfError> {
    loop {
        let symbol = literals.decode(bits)?;
        match symbol {
            0..=255 => {
                if out.len() >= max_out {
                    return Err(over_limit());
                }
                out.push(symbol as u8);
            }
            256 => return Ok(()),
            _ => {
                let length_index = usize::from(symbol - 257);
                if length_index >= LENGTH_BASE.len() {
                    return Err(invalid("bad length code"));
                }
                let length = usize::from(LENGTH_BASE[length_index])
                    + bits.bits(u32::from(LENGTH_EXTRA[length_index]))? as usize;
                let distance_index = usize::from(distances.decode(bits)?);
                if distance_index >= DIST_BASE.len() {
                    return Err(invalid("bad distance code"));
                }
                let distance = usize::from(DIST_BASE[distance_index])
                    + bits.bits(u32::from(DIST_EXTRA[distance_index]))? as usize;
                if distance > out.len() {
                    return Err(invalid("distance reaches before the start of the output"));
                }
                if out.len() + length > max_out {
                    return Err(over_limit());
                }
                let start = out.len() - distance;
                for offset in 0..length {
                    let byte = out[start + offset];
                    out.push(byte);
                }
            }
        }
    }
}
