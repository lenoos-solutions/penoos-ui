//! The Type 1 charstring interpreter.
//!
//! Path operators are run in full. Flex is drawn from the points collected between the
//! `callothersubr` calls that start and end it, and the hint replacement and other OtherSubrs
//! pass their operands through the PostScript stack the way `pop` expects. Stem hints are
//! ignored. `seac` is reported for the caller to resolve.

use super::{i32_at, invalid, u8_at, CharGlyph, Path, Seac, MAX_CHARSTRING_OPS, MAX_SUBR_DEPTH};
use crate::{PathSegment, PdfError};

/// The operand stack limit. The format allows 24.
const MAX_STACK: usize = 64;

/// Runs one decrypted charstring. `subrs` are the decrypted subroutines, by index.
pub(crate) fn run(charstring: &[u8], subrs: &[Vec<u8>]) -> Result<CharGlyph, PdfError> {
    let mut interp = Interp {
        subrs,
        stack: Vec::new(),
        ps: Vec::new(),
        x: 0.0,
        y: 0.0,
        path: Path::default(),
        open: false,
        flex: None,
        flex_start: (0.0, 0.0),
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
    /// The bytes ran out, or `return` ended a subroutine.
    Next,
    /// `endchar` or `seac` ended the glyph.
    End,
}

struct Interp<'a> {
    subrs: &'a [Vec<u8>],
    stack: Vec<f64>,
    /// The PostScript stack that `pop` reads from.
    ps: Vec<f64>,
    x: f64,
    y: f64,
    path: Path,
    open: bool,
    /// The points of a flex in progress: the reference point, then the six curve points.
    flex: Option<Vec<(f64, f64)>>,
    flex_start: (f64, f64),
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
                    let v = i32_at(code, at)?;
                    at += 4;
                    self.push(f64::from(v))?;
                }
                12 => {
                    let op = u8_at(code, at)?;
                    at += 1;
                    self.count_op()?;
                    if let Flow::End = self.escape(op)? {
                        return Ok(Flow::End);
                    }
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

    fn pop(&mut self) -> Result<f64, PdfError> {
        self.stack
            .pop()
            .ok_or_else(|| invalid("charstring operand stack underflows"))
    }

    fn operator(&mut self, op: u8, depth: usize) -> Result<Flow, PdfError> {
        let args = std::mem::take(&mut self.stack);
        match op {
            // hstem and vstem only declare hints.
            1 | 3 => {}
            4 => {
                let a = need(&args, 1)?;
                self.move_rel(0.0, a[0])?;
            }
            5 => {
                let a = need(&args, 2)?;
                self.line_rel(a[0], a[1])?;
            }
            6 => {
                let a = need(&args, 1)?;
                self.line_rel(a[0], 0.0)?;
            }
            7 => {
                let a = need(&args, 1)?;
                self.line_rel(0.0, a[0])?;
            }
            8 => {
                let a = need(&args, 6)?;
                self.curve_rel([(a[0], a[1]), (a[2], a[3]), (a[4], a[5])])?;
            }
            9 => self.close()?,
            10 => {
                let index = args
                    .last()
                    .copied()
                    .ok_or_else(|| invalid("callsubr without a subroutine number"))?;
                self.stack = args[..args.len() - 1].to_vec();
                let subrs = self.subrs;
                let code = usize::try_from(index as i64)
                    .ok()
                    .and_then(|i| subrs.get(i))
                    .ok_or_else(|| invalid("call to a missing subroutine"))?;
                if let Flow::End = self.exec(code, depth + 1)? {
                    return Ok(Flow::End);
                }
            }
            13 => {
                // hsbw: sbx wx. The pen starts at the left side bearing.
                let a = need(&args, 2)?;
                self.x = a[0];
                self.y = 0.0;
            }
            14 => {
                self.close()?;
                return Ok(Flow::End);
            }
            21 => {
                let a = need(&args, 2)?;
                self.move_rel(a[0], a[1])?;
            }
            22 => {
                let a = need(&args, 1)?;
                self.move_rel(a[0], 0.0)?;
            }
            30 => {
                // vhcurveto: dy1 dx2 dy2 dx3
                let a = need(&args, 4)?;
                self.curve_rel([(0.0, a[0]), (a[1], a[2]), (a[3], 0.0)])?;
            }
            31 => {
                // hvcurveto: dx1 dx2 dy2 dy3
                let a = need(&args, 4)?;
                self.curve_rel([(a[0], 0.0), (a[1], a[2]), (0.0, a[3])])?;
            }
            _ => {}
        }
        Ok(Flow::Next)
    }

    fn escape(&mut self, op: u8) -> Result<Flow, PdfError> {
        match op {
            0..=2 => {
                self.stack.clear();
            }
            6 => {
                // seac: asb adx ady bchar achar
                let args = std::mem::take(&mut self.stack);
                let a = need(&args, 5)?;
                let base = standard_code(a[3])?;
                let accent = standard_code(a[4])?;
                self.seac = Some(Seac {
                    dx: a[1] - a[0],
                    dy: a[2],
                    base,
                    accent,
                });
                self.close()?;
                return Ok(Flow::End);
            }
            7 => {
                // sbw: sbx sby wx wy
                let args = std::mem::take(&mut self.stack);
                let a = need(&args, 4)?;
                self.x = a[0];
                self.y = a[1];
            }
            12 => {
                let b = self.pop()?;
                let a = self.pop()?;
                self.push(if b == 0.0 { 0.0 } else { a / b })?;
            }
            16 => self.call_other_subr()?,
            17 => {
                let v = self.ps.pop().unwrap_or(0.0);
                self.push(v)?;
            }
            33 => {
                // setcurrentpoint: x y
                let args = std::mem::take(&mut self.stack);
                let a = need(&args, 2)?;
                self.x = a[0];
                self.y = a[1];
            }
            _ => self.stack.clear(),
        }
        Ok(Flow::Next)
    }

    /// `arg1 .. argn n othersubr# callothersubr`. Flex (0, 1 and 2) is handled here, and any other
    /// OtherSubr returns its arguments to the PostScript stack for `pop`.
    fn call_other_subr(&mut self) -> Result<(), PdfError> {
        let other = self.pop()?;
        let count =
            usize::try_from(self.pop()? as i64).map_err(|_| invalid("bad callothersubr count"))?;
        if count > self.stack.len() {
            return Err(invalid("callothersubr has too few arguments"));
        }
        let args = self.stack.split_off(self.stack.len() - count);
        match other as i64 {
            1 => {
                self.flex_start = (self.x, self.y);
                self.flex = Some(Vec::new());
            }
            2 => {}
            0 => {
                // The flex ends. Its end point is returned as x y, so `pop pop setcurrentpoint`
                // leaves x then y on the stack.
                let points = self.flex.take().unwrap_or_default();
                if points.len() >= 7 {
                    (self.x, self.y) = self.flex_start;
                    self.curve_abs(points[1], points[2], points[3])?;
                    self.curve_abs(points[4], points[5], points[6])?;
                }
                let (x, y) = match args[..] {
                    [_, x, y] => (x, y),
                    _ => (self.x, self.y),
                };
                self.ps = vec![y, x];
            }
            _ => {
                for &v in args.iter().rev() {
                    self.ps.push(v);
                }
            }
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

    /// A relative move. During a flex, the point is collected instead of starting a subpath.
    fn move_rel(&mut self, dx: f64, dy: f64) -> Result<(), PdfError> {
        self.x += dx;
        self.y += dy;
        let point = (self.x, self.y);
        if let Some(points) = self.flex.as_mut() {
            points.push(point);
            return Ok(());
        }
        self.close()?;
        self.path.push(PathSegment::Move(point))?;
        self.open = true;
        Ok(())
    }

    fn line_rel(&mut self, dx: f64, dy: f64) -> Result<(), PdfError> {
        self.ensure_open()?;
        self.x += dx;
        self.y += dy;
        self.path.push(PathSegment::Line((self.x, self.y)))
    }

    /// A cubic curve whose three points are relative to the previous point.
    fn curve_rel(&mut self, deltas: [(f64, f64); 3]) -> Result<(), PdfError> {
        let c1 = (self.x + deltas[0].0, self.y + deltas[0].1);
        let c2 = (c1.0 + deltas[1].0, c1.1 + deltas[1].1);
        let end = (c2.0 + deltas[2].0, c2.1 + deltas[2].1);
        self.curve_abs(c1, c2, end)
    }

    fn curve_abs(
        &mut self,
        c1: (f64, f64),
        c2: (f64, f64),
        end: (f64, f64),
    ) -> Result<(), PdfError> {
        self.ensure_open()?;
        self.path.push(PathSegment::Cubic { c1, c2, end })?;
        (self.x, self.y) = end;
        Ok(())
    }
}

/// A StandardEncoding code from a seac operand.
fn standard_code(v: f64) -> Result<u8, PdfError> {
    if (0.0..256.0).contains(&v) {
        Ok(v as u8)
    } else {
        Err(invalid("seac code is outside the standard encoding"))
    }
}

/// The first `n` operands, or an error when there are fewer.
fn need(args: &[f64], n: usize) -> Result<&[f64], PdfError> {
    args.get(..n)
        .ok_or_else(|| invalid("charstring operator has too few operands"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::fixtures::t1_num;

    /// The operands as Type 1 numbers, then `op`.
    fn op(values: &[i32], op: u8) -> Vec<u8> {
        let mut out: Vec<u8> = values.iter().flat_map(|&v| t1_num(v)).collect();
        out.push(op);
        out
    }

    /// An escape operator, `12 op`.
    fn escape(values: &[i32], op: u8) -> Vec<u8> {
        let mut out: Vec<u8> = values.iter().flat_map(|&v| t1_num(v)).collect();
        out.extend([12, op]);
        out
    }

    #[test]
    fn hsbw_sets_the_start_and_closepath_closes_the_square() {
        let mut code = op(&[50, 500], 13);
        code.extend(op(&[10, 20], 21));
        code.extend(op(&[100, 0], 5));
        code.extend(op(&[0, 100], 5));
        code.extend([9, 14]);
        let glyph = run(&code, &[]).unwrap();
        assert_eq!(
            glyph.segments,
            vec![
                PathSegment::Move((60.0, 20.0)),
                PathSegment::Line((160.0, 20.0)),
                PathSegment::Line((160.0, 120.0)),
                PathSegment::Close,
            ]
        );
    }

    #[test]
    fn callsubr_runs_a_subroutine_and_return_resumes() {
        // Subr 0 draws a line to (30, 0) and returns.
        let subr = [op(&[30, 0], 5), vec![11]].concat();
        let mut code = op(&[0, 0], 13);
        code.extend(op(&[0], 10));
        code.push(14);
        let glyph = run(&code, &[subr]).unwrap();
        assert!(glyph.segments.contains(&PathSegment::Line((30.0, 0.0))));
    }

    #[test]
    fn flex_becomes_two_curves_through_the_collected_points() {
        // Reference point (10, 0), then control and end points: (20, 10), (30, 20), (40, 20),
        // (50, 30), (60, 40), (70, 40). The flex ends at (70, 40) with `pop pop setcurrentpoint`.
        let mut code = op(&[0, 0], 13);
        code.extend([t1_num(0), t1_num(1), vec![12, 16]].concat());
        let moves = [
            (10, 0),
            (10, 10),
            (10, 10),
            (10, 0),
            (10, 10),
            (10, 10),
            (10, 0),
        ];
        for (dx, dy) in moves {
            code.extend(op(&[dx, dy], 21));
            code.extend([t1_num(0), t1_num(2), vec![12, 16]].concat());
        }
        code.extend(
            [
                t1_num(50),
                t1_num(70),
                t1_num(40),
                t1_num(3),
                t1_num(0),
                vec![12, 16],
            ]
            .concat(),
        );
        code.extend([vec![12, 17], vec![12, 17], escape(&[], 33)].concat());
        code.push(14);
        let glyph = run(&code, &[]).unwrap();
        let ends: Vec<_> = glyph
            .segments
            .iter()
            .filter_map(|s| match s {
                PathSegment::Cubic { end, .. } => Some(*end),
                _ => None,
            })
            .collect();
        assert_eq!(ends, vec![(40.0, 20.0), (70.0, 40.0)]);
    }

    #[test]
    fn seac_reports_the_base_accent_and_offset() {
        // asb = 10, adx = 110, ady = 5, bchar = 65, achar = 66.
        let code = escape(&[10, 110, 5, 65, 66], 6);
        let glyph = run(&code, &[]).unwrap();
        let seac = glyph.seac.expect("a seac");
        assert_eq!(
            (seac.dx, seac.dy, seac.base, seac.accent),
            (100.0, 5.0, 65, 66)
        );
    }

    #[test]
    fn div_divides_the_two_operands_below_it() {
        // 7 2 div is 3.5, the side bearing of hsbw; then a line of 10 up.
        let mut code = escape(&[7, 2], 12);
        code.extend(op(&[0], 13));
        code.extend(op(&[0, 10], 5));
        let glyph = run(&code, &[]).unwrap();
        assert_eq!(glyph.segments[0], PathSegment::Move((3.5, 0.0)));
    }

    #[test]
    fn the_operand_stack_and_the_operator_count_are_limited() {
        let overflow = vec![139u8; MAX_STACK + 1];
        assert!(run(&overflow, &[]).is_err());
        let spin = vec![15u8; MAX_CHARSTRING_OPS + 1];
        assert!(matches!(run(&spin, &[]), Err(PdfError::Limit(_))));
        assert!(run(&[t1_num(1), vec![9]].concat(), &[]).is_ok());
    }

    #[test]
    fn a_self_calling_subroutine_fails_at_the_depth_limit() {
        let subr = [t1_num(0), vec![10]].concat();
        let code = [t1_num(0), vec![10]].concat();
        assert!(matches!(run(&code, &[subr]), Err(PdfError::Limit(_))));
    }

    #[test]
    fn truncated_numbers_and_missing_operands_are_invalid() {
        assert!(run(&[255, 0], &[]).is_err());
        assert!(run(&[247], &[]).is_err());
        assert!(
            run(&op(&[1], 21), &[]).is_err(),
            "rmoveto needs two operands"
        );
        assert!(run(&op(&[], 10), &[]).is_err(), "callsubr needs a number");
    }
}
