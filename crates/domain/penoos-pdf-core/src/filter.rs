//! Stream filters: FlateDecode with PNG predictors, ASCIIHexDecode, ASCII85Decode and
//! RunLengthDecode. Every filter stops at `max_out` bytes. Unknown filters are an error.

use crate::flate::flate_decode;
use crate::object::Dict;
use crate::PdfError;

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

fn over_limit() -> PdfError {
    PdfError::Limit("decoded stream exceeds the size limit".to_owned())
}

/// Applies one named filter with its optional `/DecodeParms` dictionary.
pub(crate) fn apply(
    name: &[u8],
    parms: Option<&Dict>,
    input: &[u8],
    max_out: usize,
) -> Result<Vec<u8>, PdfError> {
    match name {
        b"FlateDecode" | b"Fl" => {
            let out = flate_decode(input, max_out)?;
            match int_parm(parms, "Predictor", 1) {
                1 => Ok(out),
                predictor if predictor >= 10 => png_predict(&out, parms, max_out),
                _ => Err(invalid("unsupported predictor")),
            }
        }
        b"ASCIIHexDecode" | b"AHx" => ascii_hex(input, max_out),
        b"ASCII85Decode" | b"A85" => ascii85(input, max_out),
        b"RunLengthDecode" | b"RL" => run_length(input, max_out),
        other => Err(PdfError::Invalid(format!(
            "unsupported stream filter /{}",
            String::from_utf8_lossy(other)
        ))),
    }
}

fn int_parm(parms: Option<&Dict>, key: &str, default: i64) -> i64 {
    parms
        .and_then(|d| d.get(key))
        .and_then(|o| o.as_int())
        .unwrap_or(default)
}

/// Reverses PNG row filters (predictors 10 to 15). Each row starts with its filter-type byte.
fn png_predict(data: &[u8], parms: Option<&Dict>, max_out: usize) -> Result<Vec<u8>, PdfError> {
    let colors = int_parm(parms, "Colors", 1);
    let bpc = int_parm(parms, "BitsPerComponent", 8);
    let columns = int_parm(parms, "Columns", 1);
    if !(1..=32).contains(&colors) || !matches!(bpc, 1 | 2 | 4 | 8 | 16) || columns < 1 {
        return Err(invalid("bad predictor parameters"));
    }
    let bits_per_pixel = (colors * bpc) as usize;
    let row_len = (bits_per_pixel * columns as usize).div_ceil(8);
    let bpp = (bits_per_pixel / 8).max(1);
    if row_len > max_out {
        return Err(over_limit());
    }

    let mut out: Vec<u8> = Vec::new();
    let mut prev: Vec<u8> = vec![0; row_len];
    for chunk in data.chunks(row_len + 1) {
        let (&tag, raw) = chunk
            .split_first()
            .ok_or_else(|| invalid("empty predictor row"))?;
        let mut row = vec![0u8; raw.len()];
        for i in 0..raw.len() {
            let left = if i >= bpp { row[i - bpp] } else { 0 };
            let up = prev.get(i).copied().unwrap_or(0);
            let up_left = if i >= bpp {
                prev.get(i - bpp).copied().unwrap_or(0)
            } else {
                0
            };
            let predicted = match tag {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => paeth(left, up, up_left),
                _ => return Err(invalid("unknown PNG row filter")),
            };
            row[i] = raw[i].wrapping_add(predicted);
        }
        if out.len() + row.len() > max_out {
            return Err(over_limit());
        }
        out.extend_from_slice(&row);
        prev = row;
    }
    Ok(out)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let (ia, ib, ic) = (i16::from(a), i16::from(b), i16::from(c));
    let p = ia + ib - ic;
    let (pa, pb, pc) = ((p - ia).abs(), (p - ib).abs(), (p - ic).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

fn push_checked(out: &mut Vec<u8>, byte: u8, max_out: usize) -> Result<(), PdfError> {
    if out.len() >= max_out {
        return Err(over_limit());
    }
    out.push(byte);
    Ok(())
}

fn ascii_hex(input: &[u8], max_out: usize) -> Result<Vec<u8>, PdfError> {
    let mut out = Vec::new();
    let mut high: Option<u8> = None;
    for &c in input {
        if c == b'>' {
            break;
        }
        if crate::lexer::is_ws(c) {
            continue;
        }
        let v = match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => return Err(invalid("bad digit in ASCIIHex stream")),
        };
        match high.take() {
            Some(h) => push_checked(&mut out, h << 4 | v, max_out)?,
            None => high = Some(v),
        }
    }
    if let Some(h) = high {
        push_checked(&mut out, h << 4, max_out)?;
    }
    Ok(out)
}

fn ascii85(input: &[u8], max_out: usize) -> Result<Vec<u8>, PdfError> {
    let mut out = Vec::new();
    let mut group = [0u8; 5];
    let mut count = 0usize;
    for &c in input {
        if crate::lexer::is_ws(c) {
            continue;
        }
        if c == b'~' {
            break;
        }
        if c == b'z' && count == 0 {
            for _ in 0..4 {
                push_checked(&mut out, 0, max_out)?;
            }
            continue;
        }
        if !(b'!'..=b'u').contains(&c) {
            return Err(invalid("bad character in ASCII85 stream"));
        }
        group[count] = c - b'!';
        count += 1;
        if count == 5 {
            ascii85_group(&group, 4, &mut out, max_out)?;
            count = 0;
        }
    }
    match count {
        0 => {}
        1 => return Err(invalid("truncated ASCII85 group")),
        n => {
            for slot in group.iter_mut().skip(n) {
                *slot = 84;
            }
            ascii85_group(&group, n - 1, &mut out, max_out)?;
        }
    }
    Ok(out)
}

/// Decodes one base-85 group of five digits into `bytes` big-endian bytes.
fn ascii85_group(
    digits: &[u8; 5],
    bytes: usize,
    out: &mut Vec<u8>,
    max_out: usize,
) -> Result<(), PdfError> {
    let mut value: u64 = 0;
    for &d in digits {
        value = value * 85 + u64::from(d);
    }
    let value = u32::try_from(value).map_err(|_| invalid("ASCII85 group overflows 32 bits"))?;
    for &b in value.to_be_bytes().iter().take(bytes) {
        push_checked(out, b, max_out)?;
    }
    Ok(())
}

fn run_length(input: &[u8], max_out: usize) -> Result<Vec<u8>, PdfError> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(&n) = input.get(pos) {
        pos += 1;
        match n {
            128 => break,
            0..=127 => {
                let end = pos + usize::from(n) + 1;
                let run = input
                    .get(pos..end)
                    .ok_or_else(|| invalid("truncated RunLength literal"))?;
                if out.len() + run.len() > max_out {
                    return Err(over_limit());
                }
                out.extend_from_slice(run);
                pos = end;
            }
            _ => {
                let &byte = input
                    .get(pos)
                    .ok_or_else(|| invalid("truncated RunLength repeat"))?;
                pos += 1;
                for _ in 0..(257 - usize::from(n)) {
                    push_checked(&mut out, byte, max_out)?;
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Object;

    #[test]
    fn ascii_hex_and_ascii85_decode() {
        assert_eq!(
            apply(b"ASCIIHexDecode", None, b"48 69>", 16).unwrap(),
            b"Hi"
        );
        assert_eq!(apply(b"ASCIIHexDecode", None, b"414", 16).unwrap(), b"A@");
        assert_eq!(
            apply(b"ASCII85Decode", None, b"87cURDZ~>", 16).unwrap(),
            b"Hello"
        );
        assert_eq!(
            apply(b"ASCII85Decode", None, b"87cUR~>", 16).unwrap(),
            b"Hell"
        );
        assert!(apply(b"ASCII85Decode", None, b"87cURD~>", 16).is_err());
        assert_eq!(
            apply(b"ASCII85Decode", None, b"z~>", 16).unwrap(),
            [0, 0, 0, 0]
        );
    }

    #[test]
    fn run_length_decodes_literals_and_repeats() {
        let encoded = [2, b'a', b'b', b'c', 254, b'x', 128];
        assert_eq!(
            apply(b"RunLengthDecode", None, &encoded, 16).unwrap(),
            b"abcxxx"
        );
        assert!(apply(b"RunLengthDecode", None, &[5, b'a'], 16).is_err());
    }

    #[test]
    fn png_up_predictor_restores_rows() {
        let mut parms = Dict::new();
        parms.insert(b"Predictor".to_vec(), Object::Int(12));
        parms.insert(b"Columns".to_vec(), Object::Int(2));
        // Rows [1,2] and [2,2] encoded with the Up filter: [2,1,2] and [2,1,0].
        let rows = [2, 1, 2, 2, 1, 0];
        let out = png_predict(&rows, Some(&parms), 64).unwrap();
        assert_eq!(out, [1, 2, 2, 2]);
    }

    #[test]
    fn unknown_filters_are_errors() {
        assert!(matches!(
            apply(b"LZWDecode", None, b"", 16),
            Err(PdfError::Invalid(_))
        ));
        assert!(matches!(
            apply(b"ASCIIHexDecode", None, b"4141", 1),
            Err(PdfError::Limit(_))
        ));
    }
}
