//! The Type 2 charstring interpreter used by CFF fonts.
//!
//! Path operators are run in full, including the alternating and flex forms. Stem and hint-mask
//! operators are counted for their mask bytes and otherwise ignored. A width operand is dropped
//! from the first stack-clearing operator. `endchar` with four operands is a seac composite, and
//! the caller resolves it.

use super::cff::Index;
use super::{bytes, invalid, u8_at, CharGlyph, Path, Seac, MAX_CHARSTRING_OPS, MAX_SUBR_DEPTH};
use crate::{PathSegment, PdfError};

/// The operand stack limit. The format allows 48; the extra room only tolerates slack.
const MAX_STACK: usize = 513;

/// The subroutine tables a charstring can call, and the font data that holds them.
pub(crate) struct Subrs<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) global: &'a Index,
    pub(crate) local: &'a Index,
}

/// Runs one charstring. Subroutines are resolved through `subrs`.
pub(crate) fn run(charstring: &[u8], subrs: &Subrs<'_>) -> Result<CharGlyph, PdfError> {
    let mut interp = Interp {
        subrs,
        stack: Vec::new(),
        x: 0.0,
        y: 0.0,
        path: Path::default(),
        open: false,
        stems: 0,
        width_seen: false,
        ops: 0,
        seac: None,
    };
    interp.exec(charstring, 0)?;
    interp.close()?;
    Ok(CharGlyph {
        segments: interp.path.into_segments(),
        seac: interp.seac,
    })
}

/// How a run of charstring bytes ended.
enum Flow {
    /// The bytes ran out, or a `return` ended a subroutine.
    Next,
    /// `endchar` ended the glyph.
    End,
}

struct Interp<'a> {
    subrs: &'a Subrs<'a>,
    stack: Vec<f64>,
    x: f64,
    y: f64,
    path: Path,
    /// Whether a subpath is open, so that a drawing operator need not start one.
    open: bool,
    stems: usize,
    width_seen: bool,
    ops: usize,
    seac: Option<Seac>,
}

impl Interp<'_> {
    fn exec(&mut self, code: &[u8], depth: usize) -> Result<Flow, PdfError> {
        if depth > MAX_SUBR_DEPTH {
            return Err(PdfError::Limit(
                "charstring subroutines nest too deeply".to_string(),
            ));
        }
        let mut at = 0;
        while let Some(&b) = code.get(at) {
            at += 1;
            match b {
                28 => {
                    let v = super::i16_at(code, at)?;
                    at += 2;
                    self.push(f64::from(v))?;
                }
                32..=246 => self.push(f64::from(b) - 139.0)?,
                247..=250 => {
                    let w = u8_at(code, at)?;
                    at += 1;
                    self.push((f64::from(b) - 247.0) * 256.0 + f64::from(w) + 108.0)?;
                }
                251..=254 => {
                    let w = u8_at(code, at)?;
                    at += 1;
                    self.push(-(f64::from(b) - 251.0) * 256.0 - f64::from(w) - 108.0)?;
                }
                255 => {
                    let v = super::i32_at(code, at)?;
                    at += 4;
                    self.push(f64::from(v) / 65536.0)?;
                }
                12 => {
                    let op = u8_at(code, at)?;
                    at += 1;
                    self.count_op()?;
                    self.escape(op)?;
                }
                19 | 20 => {
                    // hintmask and cntrmask: operands are implicit vstems, then the mask bytes.
                    self.count_op()?;
                    let args = self.take(|n| n % 2 == 1);
                    self.stems += args.len() / 2;
                    let mask = self.stems.div_ceil(8);
                    bytes(code, at, mask)?;
                    at += mask;
                }
                _ => {
                    self.count_op()?;
                    if b == 11 {
                        return Ok(Flow::Next);
                    }
                    if let Flow::End = self.operator(b, depth)? {
                        return Ok(Flow::End);
                    }
                }
            }
        }
        Ok(Flow::Next)
    }

    fn count_op(&mut self) -> Result<(), PdfError> {
        self.ops += 1;
        if self.ops > MAX_CHARSTRING_OPS {
            return Err(PdfError::Limit(format!(
                "charstring runs more than {MAX_CHARSTRING_OPS} operators"
            )));
        }
        Ok(())
    }

    fn push(&mut self, v: f64) -> Result<(), PdfError> {
        if self.stack.len() >= MAX_STACK {
            return Err(invalid("charstring operand stack overflows"));
        }
        self.stack.push(v);
        Ok(())
    }

    /// Takes the operands of a stack-clearing operator. The first one is a width when this is the
    /// first such operator and `has_width` says the count implies one.
    fn take(&mut self, has_width: impl Fn(usize) -> bool) -> Vec<f64> {
        let mut args = std::mem::take(&mut self.stack);
        if !self.width_seen {
            self.width_seen = true;
            if !args.is_empty() && has_width(args.len()) {
                args.remove(0);
            }
        }
        args
    }

    fn operator(&mut self, op: u8, depth: usize) -> Result<Flow, PdfError> {
        match op {
            1 | 3 | 18 | 23 => {
                let args = self.take(|n| n % 2 == 1);
                self.stems += args.len() / 2;
            }
            4 => {
                let args = self.take(|n| n > 1);
                let a = need(&args, 1)?;
                self.move_rel(0.0, a[0])?;
            }
            5 => {
                let args = std::mem::take(&mut self.stack);
                for pair in need_even(&args)?.as_chunks::<2>().0 {
                    self.line_rel(pair[0], pair[1])?;
                }
            }
            6 | 7 => {
                let args = std::mem::take(&mut self.stack);
                let mut horizontal = op == 6;
                for &d in &args {
                    if horizontal {
                        self.line_rel(d, 0.0)?;
                    } else {
                        self.line_rel(0.0, d)?;
                    }
                    horizontal = !horizontal;
                }
            }
            8 => {
                let args = std::mem::take(&mut self.stack);
                for c in need_multiple(&args, 6)?.as_chunks::<6>().0 {
                    self.curve_rel([(c[0], c[1]), (c[2], c[3]), (c[4], c[5])])?;
                }
            }
            10 | 29 => {
                let index = self.pop()?;
                let subrs = self.subrs;
                let table = if op == 10 { subrs.local } else { subrs.global };
                let biased = index + bias(table.len());
                let code = usize::try_from(biased as i64)
                    .ok()
                    .and_then(|i| table.get(subrs.data, i))
                    .ok_or_else(|| invalid("call to a missing subroutine"))?;
                if let Flow::End = self.exec(code, depth + 1)? {
                    return Ok(Flow::End);
                }
            }
            14 => {
                let args = self.take(|n| n == 1 || n == 5);
                if let [adx, ady, bchar, achar] = args[..] {
                    if let (Some(base), Some(accent)) = (standard_code(bchar), standard_code(achar))
                    {
                        self.seac = Some(Seac {
                            dx: adx,
                            dy: ady,
                            base,
                            accent,
                        });
                    }
                }
                self.close()?;
                return Ok(Flow::End);
            }
            21 => {
                let args = self.take(|n| n > 2);
                let a = need(&args, 2)?;
                self.move_rel(a[0], a[1])?;
            }
            22 => {
                let args = self.take(|n| n > 1);
                let a = need(&args, 1)?;
                self.move_rel(a[0], 0.0)?;
            }
            24 => {
                // rcurveline: {dxa dya dxb dyb dxc dyc}+ dxd dyd
                let args = std::mem::take(&mut self.stack);
                if args.len() < 8 || !(args.len() - 2).is_multiple_of(6) {
                    return Err(invalid("rcurveline has a bad operand count"));
                }
                let (curves, line) = args.split_at(args.len() - 2);
                for c in curves.as_chunks::<6>().0 {
                    self.curve_rel([(c[0], c[1]), (c[2], c[3]), (c[4], c[5])])?;
                }
                self.line_rel(line[0], line[1])?;
            }
            25 => {
                // rlinecurve: {dxa dya}+ dxb dyb dxc dyc dxd dyd
                let args = std::mem::take(&mut self.stack);
                if args.len() < 6 || !(args.len() - 6).is_multiple_of(2) {
                    return Err(invalid("rlinecurve has a bad operand count"));
                }
                let (lines, curve) = args.split_at(args.len() - 6);
                for pair in lines.as_chunks::<2>().0 {
                    self.line_rel(pair[0], pair[1])?;
                }
                self.curve_rel([
                    (curve[0], curve[1]),
                    (curve[2], curve[3]),
                    (curve[4], curve[5]),
                ])?;
            }
            26 => {
                // vvcurveto: dx1? {dya dxb dyb dyc}+
                let args = std::mem::take(&mut self.stack);
                let (dx1, rest) = leading(&args);
                for (k, c) in need_multiple(rest, 4)?
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .enumerate()
                {
                    let dx = if k == 0 { dx1 } else { 0.0 };
                    self.curve_rel([(dx, c[0]), (c[1], c[2]), (0.0, c[3])])?;
                }
            }
            27 => {
                // hhcurveto: dy1? {dxa dxb dyb dxc}+
                let args = std::mem::take(&mut self.stack);
                let (dy1, rest) = leading(&args);
                for (k, c) in need_multiple(rest, 4)?
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .enumerate()
                {
                    let dy = if k == 0 { dy1 } else { 0.0 };
                    self.curve_rel([(c[0], dy), (c[1], c[2]), (c[3], 0.0)])?;
                }
            }
            30 => {
                let args = std::mem::take(&mut self.stack);
                self.alternating_curves(&args, false)?;
            }
            31 => {
                let args = std::mem::take(&mut self.stack);
                self.alternating_curves(&args, true)?;
            }
            _ => {
                // Unknown and reserved operators clear the stack.
                self.stack.clear();
            }
        }
        Ok(Flow::Next)
    }

    /// The escape operators `12 x`.
    fn escape(&mut self, op: u8) -> Result<(), PdfError> {
        match op {
            34 => {
                // hflex: dx1 dx2 dy2 dx3 dx4 dx5 dx6
                let args = std::mem::take(&mut self.stack);
                let a = need(&args, 7)?;
                self.curve_rel([(a[0], 0.0), (a[1], a[2]), (a[3], 0.0)])?;
                self.curve_rel([(a[4], 0.0), (a[5], -a[2]), (a[6], 0.0)])?;
            }
            35 => {
                // flex: dx1 dy1 .. dx6 dy6 fd
                let args = std::mem::take(&mut self.stack);
                let a = need(&args, 13)?;
                self.curve_rel([(a[0], a[1]), (a[2], a[3]), (a[4], a[5])])?;
                self.curve_rel([(a[6], a[7]), (a[8], a[9]), (a[10], a[11])])?;
            }
            36 => {
                // hflex1: dx1 dy1 dx2 dy2 dx3 dx4 dx5 dy5 dx6
                let args = std::mem::take(&mut self.stack);
                let a = need(&args, 9)?;
                self.curve_rel([(a[0], a[1]), (a[2], a[3]), (a[4], 0.0)])?;
                self.curve_rel([(a[5], 0.0), (a[6], a[7]), (a[8], -(a[1] + a[3] + a[7]))])?;
            }
            37 => {
                // flex1: dx1 dy1 .. dx5 dy5 d6. The last point returns to the start on the axis
                // the sum of the first five deltas leans away from.
                let args = std::mem::take(&mut self.stack);
                let a = need(&args, 11)?;
                let sx: f64 = [a[0], a[2], a[4], a[6], a[8]].iter().sum();
                let sy: f64 = [a[1], a[3], a[5], a[7], a[9]].iter().sum();
                let (dx6, dy6) = if sx.abs() > sy.abs() {
                    (a[10], -sy)
                } else {
                    (-sx, a[10])
                };
                self.curve_rel([(a[0], a[1]), (a[2], a[3]), (a[4], a[5])])?;
                self.curve_rel([(a[6], a[7]), (a[8], a[9]), (dx6, dy6)])?;
            }
            12 => {
                let b = self.pop()?;
                let a = self.pop()?;
                self.push(if b == 0.0 { 0.0 } else { a / b })?;
            }
            _ => self.stack.clear(),
        }
        Ok(())
    }

    fn pop(&mut self) -> Result<f64, PdfError> {
        self.stack
            .pop()
            .ok_or_else(|| invalid("charstring operand stack underflows"))
    }

    /// Alternating horizontal and vertical curves. Each group of four is one curve, and a fifth
    /// operand, on the last group, is the offset of its end point on the other axis.
    fn alternating_curves(&mut self, args: &[f64], mut horizontal: bool) -> Result<(), PdfError> {
        let mut at = 0;
        while args.len() - at >= 4 {
            let extra = if args.len() - at == 5 {
                args[at + 4]
            } else {
                0.0
            };
            let a = &args[at..at + 4];
            if horizontal {
                self.curve_rel([(a[0], 0.0), (a[1], a[2]), (extra, a[3])])?;
            } else {
                self.curve_rel([(0.0, a[0]), (a[1], a[2]), (a[3], extra)])?;
            }
            at += 4 + usize::from(args.len() - at == 5);
            horizontal = !horizontal;
        }
        Ok(())
    }

    fn close(&mut self) -> Result<(), PdfError> {
        if self.open {
            self.path.push(PathSegment::Close)?;
            self.open = false;
        }
        Ok(())
    }

    fn ensure_open(&mut self) -> Result<(), PdfError> {
        if !self.open {
            self.path.push(PathSegment::Move((self.x, self.y)))?;
            self.open = true;
        }
        Ok(())
    }

    fn move_rel(&mut self, dx: f64, dy: f64) -> Result<(), PdfError> {
        self.close()?;
        self.x += dx;
        self.y += dy;
        self.path.push(PathSegment::Move((self.x, self.y)))?;
        self.open = true;
        Ok(())
    }

    fn line_rel(&mut self, dx: f64, dy: f64) -> Result<(), PdfError> {
        self.ensure_open()?;
        self.x += dx;
        self.y += dy;
        self.path.push(PathSegment::Line((self.x, self.y)))
    }

    /// A cubic curve whose three control and end points are relative to the previous point.
    fn curve_rel(&mut self, deltas: [(f64, f64); 3]) -> Result<(), PdfError> {
        self.ensure_open()?;
        let c1 = (self.x + deltas[0].0, self.y + deltas[0].1);
        let c2 = (c1.0 + deltas[1].0, c1.1 + deltas[1].1);
        let end = (c2.0 + deltas[2].0, c2.1 + deltas[2].1);
        self.path.push(PathSegment::Cubic { c1, c2, end })?;
        (self.x, self.y) = end;
        Ok(())
    }
}

/// The subroutine number bias of a table with `count` entries.
fn bias(count: usize) -> f64 {
    if count < 1240 {
        107.0
    } else if count < 33900 {
        1131.0
    } else {
        32768.0
    }
}

/// A StandardEncoding code from a seac operand.
fn standard_code(v: f64) -> Option<u8> {
    (0.0..256.0).contains(&v).then_some(v as u8)
}

/// The first `n` operands, or an error when there are fewer.
fn need(args: &[f64], n: usize) -> Result<&[f64], PdfError> {
    args.get(..n)
        .ok_or_else(|| invalid("charstring operator has too few operands"))
}

/// All operands, when there are at least `n` and their count is a multiple of `n`.
fn need_multiple(args: &[f64], n: usize) -> Result<&[f64], PdfError> {
    if args.len() >= n && args.len().is_multiple_of(n) {
        Ok(args)
    } else {
        Err(invalid("charstring operator has a bad operand count"))
    }
}

fn need_even(args: &[f64]) -> Result<&[f64], PdfError> {
    if args.len().is_multiple_of(2) {
        Ok(args)
    } else {
        Err(invalid("charstring operator has an odd operand count"))
    }
}

/// Splits off a leading operand when the count is one more than a multiple of four.
fn leading(args: &[f64]) -> (f64, &[f64]) {
    if args.len() % 4 == 1 {
        (args[0], &args[1..])
    } else {
        (0.0, args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::fixtures::t2_num;

    /// Runs `code` with no subroutines.
    fn glyph(code: &[u8]) -> Result<CharGlyph, PdfError> {
        let empty = Index::default();
        run(
            code,
            &Subrs {
                data: &[],
                global: &empty,
                local: &empty,
            },
        )
    }

    /// The operands as Type 2 numbers, then `op`.
    fn op(values: &[i32], op: u8) -> Vec<u8> {
        let mut out: Vec<u8> = values.iter().flat_map(|&v| t2_num(v)).collect();
        out.push(op);
        out
    }

    fn end_points(segments: &[PathSegment]) -> Vec<(f64, f64)> {
        segments
            .iter()
            .filter_map(|s| match s {
                PathSegment::Cubic { end, .. } => Some(*end),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn rmoveto_and_rlineto_draw_a_square() {
        let mut code = op(&[10, 20], 21);
        code.extend(op(&[100, 0], 5));
        code.extend(op(&[0, 100], 5));
        code.push(14);
        assert_eq!(
            glyph(&code).unwrap().segments,
            vec![
                PathSegment::Move((10.0, 20.0)),
                PathSegment::Line((110.0, 20.0)),
                PathSegment::Line((110.0, 120.0)),
                PathSegment::Close,
            ]
        );
    }

    #[test]
    fn a_leading_width_is_dropped_from_the_first_move() {
        let mut code = op(&[500, 1, 2], 21);
        code.push(14);
        assert_eq!(
            glyph(&code).unwrap().segments,
            vec![PathSegment::Move((1.0, 2.0)), PathSegment::Close]
        );
    }

    #[test]
    fn hv_and_vh_curves_alternate_and_take_an_extra_end_offset() {
        // hvcurveto: horizontal start, so c1 = (10, 0), c2 = (30, 30), end = (30, 70).
        // vhcurveto with the extra 9: c1 = (30, 75), c2 = (36, 82), end = (44, 91).
        let mut code = op(&[10, 20, 30, 40], 31);
        code.extend(op(&[5, 6, 7, 8, 9], 30));
        code.push(14);
        let glyph = glyph(&code).unwrap();
        assert_eq!(
            end_points(&glyph.segments),
            vec![(30.0, 70.0), (44.0, 91.0)]
        );
    }

    #[test]
    fn hflex_draws_two_curves_that_return_to_the_axis() {
        // dx1 dx2 dy2 dx3 dx4 dx5 dx6 = 10 20 30 40 50 60 70, escape 12 34.
        let mut code: Vec<u8> = [10, 20, 30, 40, 50, 60, 70]
            .iter()
            .flat_map(|&v| t2_num(v))
            .collect();
        code.extend([12, 34, 14]);
        let glyph = glyph(&code).unwrap();
        let ends = end_points(&glyph.segments);
        assert_eq!(ends, vec![(70.0, 30.0), (250.0, 0.0)]);
        assert!(matches!(glyph.segments[0], PathSegment::Move((0.0, 0.0))));
    }

    #[test]
    fn an_operator_past_the_limit_fails_the_glyph() {
        let code = vec![15u8; MAX_CHARSTRING_OPS + 1];
        assert!(matches!(glyph(&code), Err(PdfError::Limit(_))));
    }

    #[test]
    fn truncated_operands_are_invalid() {
        assert!(glyph(&[28, 1]).is_err());
        assert!(glyph(&[255, 0, 0]).is_err());
        assert!(glyph(&[12]).is_err());
        assert!(glyph(&op(&[1], 21)).is_err(), "rmoveto needs two operands");
    }
}
