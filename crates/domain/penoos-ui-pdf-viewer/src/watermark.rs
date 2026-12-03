//! Watermark placement on a page.
//!
//! A watermark is view-only here: [`Watermark::layout`] gives positions, angles and opacities for a
//! painter to draw. Writing the watermark into the document as an annotation is a Stage E item.

/// Columns of the repeating grid.
const GRID_COLUMNS: usize = 3;
/// Rows of the repeating grid.
const GRID_ROWS: usize = 4;

/// A text watermark drawn over a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Watermark {
    /// The text. `None` or an empty text places nothing.
    pub text: Option<String>,
    /// Opacity in 0..=1. Values outside are clamped when laid out, and not-a-number is 0.
    pub opacity: f64,
    /// Rotation in degrees, counter-clockwise. A non-finite value is read as 0.
    pub angle_deg: f64,
    /// Whether to repeat the text over a grid of the page. When false, one copy is centred.
    pub repeat: bool,
}

/// One copy of a watermark on a page, in page points, with the origin at the lower left.
#[derive(Clone, Debug, PartialEq)]
pub struct WatermarkPlacement {
    /// The horizontal centre.
    pub x: f64,
    /// The vertical centre.
    pub y: f64,
    /// Rotation in degrees, counter-clockwise.
    pub angle_deg: f64,
    /// Opacity in 0..=1.
    pub opacity: f64,
}

impl Watermark {
    /// A watermark with the text, at 25% opacity, rotated 45 degrees and repeated.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: Some(text.into()),
            opacity: 0.25,
            angle_deg: 45.0,
            repeat: true,
        }
    }

    /// The copies to draw on a page of `page_size` points (width, height). A page with a
    /// non-finite or non-positive size gets none, and so does a watermark with no text.
    ///
    /// A repeated watermark gives one copy at the centre of each cell of a 3 by 4 grid, so 12 in
    /// all. A single watermark gives one copy at the centre of the page.
    pub fn layout(&self, page_size: (f64, f64)) -> Vec<WatermarkPlacement> {
        let (width, height) = page_size;
        let has_text = self.text.as_deref().is_some_and(|t| !t.is_empty());
        if !has_text || !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0) {
            return Vec::new();
        }
        let opacity = if self.opacity.is_nan() {
            0.0
        } else {
            self.opacity.clamp(0.0, 1.0)
        };
        let angle_deg = if self.angle_deg.is_finite() {
            self.angle_deg
        } else {
            0.0
        };
        let place = |x: f64, y: f64| WatermarkPlacement {
            x,
            y,
            angle_deg,
            opacity,
        };
        if !self.repeat {
            return vec![place(width / 2.0, height / 2.0)];
        }
        let cell_w = width / GRID_COLUMNS as f64;
        let cell_h = height / GRID_ROWS as f64;
        (0..GRID_ROWS)
            .flat_map(|row| (0..GRID_COLUMNS).map(move |col| (col, row)))
            .map(|(col, row)| place((col as f64 + 0.5) * cell_w, (row as f64 + 0.5) * cell_h))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_watermark_covers_a_grid_of_cell_centres() {
        let placements = Watermark::new("DRAFT").layout((300.0, 400.0));
        assert_eq!(placements.len(), GRID_COLUMNS * GRID_ROWS);
        assert_eq!((placements[0].x, placements[0].y), (50.0, 50.0));
        let last = placements.last().unwrap();
        assert_eq!((last.x, last.y), (250.0, 350.0));
        assert!(placements.iter().all(|p| p.x > 0.0 && p.x < 300.0));
    }

    #[test]
    fn a_single_watermark_is_centred() {
        let watermark = Watermark {
            repeat: false,
            ..Watermark::new("SAMPLE")
        };
        let placements = watermark.layout((612.0, 792.0));
        assert_eq!(placements.len(), 1);
        assert_eq!((placements[0].x, placements[0].y), (306.0, 396.0));
        assert_eq!(placements[0].angle_deg, 45.0);
    }

    #[test]
    fn opacity_is_clamped_and_not_a_number_is_invisible() {
        let mut watermark = Watermark::new("X");
        watermark.opacity = 3.0;
        assert!(
            watermark
                .layout((10.0, 10.0))
                .iter()
                .all(|p| p.opacity == 1.0)
        );
        watermark.opacity = -0.5;
        assert!(
            watermark
                .layout((10.0, 10.0))
                .iter()
                .all(|p| p.opacity == 0.0)
        );
        watermark.opacity = f64::NAN;
        assert!(
            watermark
                .layout((10.0, 10.0))
                .iter()
                .all(|p| p.opacity == 0.0)
        );
    }

    #[test]
    fn nothing_is_placed_without_text_or_a_usable_page() {
        let empty = Watermark {
            text: Some(String::new()),
            ..Watermark::new("")
        };
        assert!(empty.layout((100.0, 100.0)).is_empty());
        let none = Watermark {
            text: None,
            ..Watermark::new("")
        };
        assert!(none.layout((100.0, 100.0)).is_empty());
        assert!(Watermark::new("X").layout((0.0, 100.0)).is_empty());
        assert!(Watermark::new("X").layout((f64::NAN, 100.0)).is_empty());
    }
}
