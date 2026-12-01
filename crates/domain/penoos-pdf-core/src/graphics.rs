//! Graphics state: the transformation matrix, line style, colour, and text state (ISO 32000
//! §8.3 to §8.6 and §9.3).
//!
//! Colours are converted to RGB when they are set, so the display list only ever holds RGB.
//! The CMYK conversion is the simple subtractive form `R = (1 - C)(1 - K)`, without an ICC
//! profile; the same applies to `ICCBased` spaces, which are treated as their `/N` device space.

use std::rc::Rc;

use crate::font::Font;

/// A 2-D affine transformation `[a b c d e f]`, applied to row vectors as in the PDF spec.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix {
    /// Horizontal scale.
    pub a: f64,
    /// Horizontal shear.
    pub b: f64,
    /// Vertical shear.
    pub c: f64,
    /// Vertical scale.
    pub d: f64,
    /// Horizontal translation.
    pub e: f64,
    /// Vertical translation.
    pub f: f64,
}

impl Default for Matrix {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Matrix {
    /// The identity transformation.
    pub const IDENTITY: Matrix = Matrix {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        e: 0.0,
        f: 0.0,
    };

    /// A matrix from its six components.
    pub const fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Self {
        Self { a, b, c, d, e, f }
    }

    /// A matrix from a six-number array, or `None` if the length is not six.
    pub fn from_array(values: &[f64]) -> Option<Self> {
        match values {
            [a, b, c, d, e, f] => Some(Self::new(*a, *b, *c, *d, *e, *f)),
            _ => None,
        }
    }

    /// A translation by `(tx, ty)`.
    pub const fn translate(tx: f64, ty: f64) -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0, tx, ty)
    }

    /// The matrix product `self × next`: `self` is applied first, then `next`.
    pub fn then(self, next: Matrix) -> Matrix {
        Matrix {
            a: self.a * next.a + self.b * next.c,
            b: self.a * next.b + self.b * next.d,
            c: self.c * next.a + self.d * next.c,
            d: self.c * next.b + self.d * next.d,
            e: self.e * next.a + self.f * next.c + next.e,
            f: self.e * next.b + self.f * next.d + next.f,
        }
    }

    /// Maps a point through the matrix.
    pub fn apply(self, x: f64, y: f64) -> (f64, f64) {
        (
            x * self.a + y * self.c + self.e,
            x * self.b + y * self.d + self.f,
        )
    }
}

/// An RGB colour with components in `0.0..=1.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb {
    /// Red.
    pub r: f64,
    /// Green.
    pub g: f64,
    /// Blue.
    pub b: f64,
}

impl Rgb {
    /// Opaque black, the initial colour.
    pub const BLACK: Rgb = Rgb {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    };
}

/// Line style of a stroked path (`w`, `J`, `j`, `M`, `d`).
#[derive(Clone, Debug, PartialEq)]
pub struct LineStyle {
    /// Line width in user space.
    pub width: f64,
    /// Line cap: 0 butt, 1 round, 2 projecting square.
    pub cap: u8,
    /// Line join: 0 miter, 1 round, 2 bevel.
    pub join: u8,
    /// Miter limit.
    pub miter_limit: f64,
    /// Dash array, empty for a solid line.
    pub dash: Vec<f64>,
    /// Dash phase.
    pub dash_phase: f64,
}

impl Default for LineStyle {
    fn default() -> Self {
        Self {
            width: 1.0,
            cap: 0,
            join: 0,
            miter_limit: 10.0,
            dash: Vec::new(),
            dash_phase: 0.0,
        }
    }
}

/// A colour space, reduced to what the display list can convert.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ColorSpace {
    Gray,
    Rgb,
    Cmyk,
    /// An indexed space: the component is an index into `lookup`, whose entries are in `base`.
    Indexed {
        base: Box<ColorSpace>,
        hival: usize,
        lookup: Vec<u8>,
    },
    /// A space this crate does not convert (Separation, DeviceN, Lab, Pattern, ...). Paints black.
    Unsupported,
}

impl ColorSpace {
    /// Number of colour components a colour in this space has.
    pub(crate) fn components(&self) -> usize {
        match self {
            Self::Gray | Self::Indexed { .. } => 1,
            Self::Rgb => 3,
            Self::Cmyk => 4,
            Self::Unsupported => 0,
        }
    }

    /// The initial colour of the space (black).
    pub(crate) fn initial(&self) -> Vec<f64> {
        match self {
            Self::Cmyk => vec![0.0, 0.0, 0.0, 1.0],
            Self::Rgb => vec![0.0, 0.0, 0.0],
            Self::Gray | Self::Indexed { .. } => vec![0.0],
            Self::Unsupported => Vec::new(),
        }
    }

    /// Converts a colour in this space to RGB. Missing components read as zero.
    pub(crate) fn to_rgb(&self, comps: &[f64]) -> Rgb {
        let at = |i: usize| comps.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        match self {
            Self::Gray => Rgb {
                r: at(0),
                g: at(0),
                b: at(0),
            },
            Self::Rgb => Rgb {
                r: at(0),
                g: at(1),
                b: at(2),
            },
            Self::Cmyk => {
                let k = 1.0 - at(3);
                Rgb {
                    r: (1.0 - at(0)) * k,
                    g: (1.0 - at(1)) * k,
                    b: (1.0 - at(2)) * k,
                }
            }
            Self::Indexed {
                base,
                hival,
                lookup,
            } => {
                let index = comps.first().copied().unwrap_or(0.0).round();
                let index = index.clamp(0.0, *hival as f64) as usize;
                let n = base.components();
                let start = index * n;
                let base_comps: Vec<f64> = (0..n)
                    .map(|i| f64::from(lookup.get(start + i).copied().unwrap_or(0)) / 255.0)
                    .collect();
                base.to_rgb(&base_comps)
            }
            Self::Unsupported => Rgb::BLACK,
        }
    }
}

/// The current fill or stroke colour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ColorState {
    pub(crate) space: ColorSpace,
    pub(crate) comps: Vec<f64>,
    pub(crate) rgb: Rgb,
}

impl ColorState {
    pub(crate) fn new(space: ColorSpace, comps: Vec<f64>) -> Self {
        let rgb = space.to_rgb(&comps);
        Self { space, comps, rgb }
    }

    pub(crate) fn black() -> Self {
        Self::new(ColorSpace::Gray, vec![0.0])
    }
}

/// Text state parameters (`Tc`, `Tw`, `Tz`, `TL`, `Tf`, `Tr`, `Ts`).
#[derive(Clone, Debug)]
pub(crate) struct TextState {
    /// Character spacing, in unscaled text-space units.
    pub(crate) char_spacing: f64,
    /// Word spacing, applied to single-byte code 32.
    pub(crate) word_spacing: f64,
    /// Horizontal scaling as a fraction (`Tz` divided by 100).
    pub(crate) scale: f64,
    /// Leading, used by `TD`, `T*` and `'`.
    pub(crate) leading: f64,
    /// The selected font, or `None` before any `Tf`.
    pub(crate) font: Option<Rc<Font>>,
    /// The resource name of the selected font.
    pub(crate) font_name: String,
    /// Font size.
    pub(crate) size: f64,
    /// Text rendering mode, 0 to 7.
    pub(crate) render_mode: u8,
    /// Text rise.
    pub(crate) rise: f64,
}

impl Default for TextState {
    fn default() -> Self {
        Self {
            char_spacing: 0.0,
            word_spacing: 0.0,
            scale: 1.0,
            leading: 0.0,
            font: None,
            font_name: String::new(),
            size: 0.0,
            render_mode: 0,
            rise: 0.0,
        }
    }
}

/// The graphics state that `q` saves and `Q` restores.
#[derive(Clone, Debug)]
pub(crate) struct GState {
    pub(crate) ctm: Matrix,
    pub(crate) line: LineStyle,
    pub(crate) fill: ColorState,
    pub(crate) stroke: ColorState,
    pub(crate) text: TextState,
}

impl Default for GState {
    fn default() -> Self {
        Self {
            ctm: Matrix::IDENTITY,
            line: LineStyle::default(),
            fill: ColorState::black(),
            stroke: ColorState::black(),
            text: TextState::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_product_applies_left_operand_first() {
        let scale_then_move =
            Matrix::new(2.0, 0.0, 0.0, 2.0, 0.0, 0.0).then(Matrix::translate(5.0, 1.0));
        assert_eq!(scale_then_move.apply(1.0, 1.0), (7.0, 3.0));
        let move_then_scale =
            Matrix::translate(5.0, 1.0).then(Matrix::new(2.0, 0.0, 0.0, 2.0, 0.0, 0.0));
        assert_eq!(move_then_scale.apply(1.0, 1.0), (12.0, 4.0));
    }

    #[test]
    fn cmyk_black_and_indexed_lookup_convert_to_rgb() {
        assert_eq!(ColorSpace::Cmyk.to_rgb(&[0.0, 0.0, 0.0, 1.0]), Rgb::BLACK);
        let palette = ColorSpace::Indexed {
            base: Box::new(ColorSpace::Rgb),
            hival: 1,
            lookup: vec![255, 0, 0, 0, 0, 255],
        };
        assert_eq!(
            palette.to_rgb(&[1.0]),
            Rgb {
                r: 0.0,
                g: 0.0,
                b: 1.0
            }
        );
    }
}
