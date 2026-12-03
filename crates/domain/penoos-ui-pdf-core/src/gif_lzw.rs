//! GIF LZW decoding: variable-width codes read least significant bit first, with a table of up to
//! 4096 entries.

use crate::PdfError;

/// Table size of GIF LZW.
const TABLE_SIZE: usize = 4096;
/// Marks a table entry with no prefix: a single-byte literal.
const NONE: u16 = u16::MAX;

/// Decodes GIF LZW data into palette indices, stopping after `max_out` bytes.
///
/// Data that ends early, or an end-of-information code that comes first, yields the indices decoded
/// so far, and the caller pads the rest. A code past the end of the table is an error.
pub(crate) fn decode_lzw(
    data: &[u8],
    min_code_size: u8,
    max_out: usize,
) -> Result<Vec<u8>, PdfError> {
    if !(2..=8).contains(&min_code_size) {
        return Err(invalid("GIF LZW minimum code size is not between 2 and 8"));
    }
    let clear = 1u16 << min_code_size;
    let end = clear + 1;
    let mut prefix = vec![NONE; TABLE_SIZE];
    let mut suffix = vec![0u8; TABLE_SIZE];
    let mut first = vec![0u8; TABLE_SIZE];
    let mut length = vec![0usize; TABLE_SIZE];
    for code in 0..clear {
        suffix[usize::from(code)] = code as u8;
        first[usize::from(code)] = code as u8;
        length[usize::from(code)] = 1;
    }

    let mut out = Vec::with_capacity(max_out.min(1 << 20));
    let mut bits = BitReader::new(data);
    let mut next = end + 1;
    let mut width = u32::from(min_code_size) + 1;
    let mut prev: Option<u16> = None;
    while let Some(code) = bits.read(width) {
        if code == clear {
            next = end + 1;
            width = u32::from(min_code_size) + 1;
            prev = None;
            continue;
        }
        if code == end {
            break;
        }
        let Some(p) = prev else {
            if code >= clear {
                return Err(invalid("GIF LZW data does not start with a literal code"));
            }
            if out.len() >= max_out {
                break;
            }
            out.push(code as u8);
            prev = Some(code);
            continue;
        };
        if code > next {
            return Err(invalid("GIF LZW code is past the end of the table"));
        }
        let new = usize::from(next);
        if new < TABLE_SIZE {
            // A known code adds the first byte of its string. The code just past the table
            // (`code == next`) repeats the first byte of the previous string.
            let added = if code < next {
                first[usize::from(code)]
            } else {
                first[usize::from(p)]
            };
            prefix[new] = p;
            suffix[new] = added;
            first[new] = first[usize::from(p)];
            length[new] = length[usize::from(p)] + 1;
            next += 1;
            if usize::from(next) == 1 << width && width < 12 {
                width += 1;
            }
        }
        let code_len = length[usize::from(code)];
        if out.len() + code_len > max_out {
            break;
        }
        let start = out.len();
        out.resize(start + code_len, 0);
        let mut c = usize::from(code);
        for slot in (0..code_len).rev() {
            out[start + slot] = suffix[c];
            if slot > 0 {
                c = usize::from(prefix[c]);
            }
        }
        prev = Some(code);
    }
    Ok(out)
}

/// Reads codes of a given width, least significant bit first.
struct BitReader<'a> {
    data: &'a [u8],
    bit: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, bit: 0 }
    }

    /// The next `width` bits as a code, or `None` when the data has fewer bits left.
    fn read(&mut self, width: u32) -> Option<u16> {
        if self.bit + width as usize > self.data.len() * 8 {
            return None;
        }
        let mut value = 0u16;
        for i in 0..width {
            let byte = self.data[self.bit / 8];
            let bit = (byte >> (self.bit % 8)) & 1;
            value |= u16::from(bit) << i;
            self.bit += 1;
        }
        Some(value)
    }
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_a_repeated_code_that_refers_to_the_entry_being_added() {
        // Codes 4 (clear), 2, 6, 2, 5 (end) at widths 3, 3, 3, 3, 4 give the indices 2, 2, 2, 2.
        assert_eq!(decode_lzw(&[0x94, 0x55], 2, 4).unwrap(), vec![2, 2, 2, 2]);
    }

    #[test]
    fn stops_at_the_output_limit_and_rejects_a_bad_code_size() {
        assert_eq!(decode_lzw(&[0x94, 0x55], 2, 3).unwrap(), vec![2, 2, 2]);
        assert!(decode_lzw(&[0x94, 0x55], 1, 4).is_err());
    }
}
