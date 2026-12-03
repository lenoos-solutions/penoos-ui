//! The native CPU rasterizer: fills, clips, strokes and whole pages, checked pixel by pixel.

#[allow(dead_code)] // Each test binary uses a different subset of the shared helpers.
mod support;

use std::f64::consts::PI;

use penoos_ui_pdf_core::{Document, FillRule, Limits, Matrix, PdfError, Point, Rgb};
use penoos_ui_pdf_render::{Canvas2d, RasterCanvas, RasterImage, render_page};

use support::one_page_pdf;

const RED: Rgb = Rgb {
    r: 1.0,
    g: 0.0,
    b: 0.0,
};
const RED_PIXEL: [u8; 4] = [255, 0, 0, 255];
const WHITE_PIXEL: [u8; 4] = [255, 255, 255, 255];
const CLEAR_PIXEL: [u8; 4] = [0, 0, 0, 0];

fn canvas(width: u32, height: u32) -> RasterCanvas {
    RasterCanvas::new(width, height, Matrix::IDENTITY).expect("small canvas")
}

fn pixel(img: &RasterImage, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * img.width + x) * 4) as usize;
    img.pixels[i..i + 4].try_into().expect("four bytes")
}

fn alpha(img: &RasterImage, x: u32, y: u32) -> u8 {
    pixel(img, x, y)[3]
}

/// Adds a closed polygon to the current path.
fn polygon(c: &mut dyn Canvas2d, points: &[Point]) {
    c.move_to(points[0]);
    for &p in &points[1..] {
        c.line_to(p);
    }
    c.close_path();
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> [Point; 4] {
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

#[test]
fn filled_rectangle_covers_exactly_its_pixels() {
    let mut c = canvas(10, 10);
    c.set_fill_style(RED);
    c.begin_path();
    polygon(&mut c, &rect(2.0, 2.0, 6.0, 5.0));
    c.fill(FillRule::NonZero);
    let img = c.into_image();
    for y in 0..10 {
        for x in 0..10 {
            let inside = (2..6).contains(&x) && (2..5).contains(&y);
            let expected = if inside { RED_PIXEL } else { CLEAR_PIXEL };
            assert_eq!(pixel(&img, x, y), expected, "pixel ({x}, {y})");
        }
    }
}

#[test]
fn even_odd_leaves_a_hole_where_nonzero_fills() {
    // Two squares with the same orientation: the inner one has winding 2.
    let outer = rect(1.0, 1.0, 9.0, 9.0);
    let inner = rect(3.0, 3.0, 7.0, 7.0);
    let paint = |rule: FillRule| {
        let mut c = canvas(10, 10);
        c.set_fill_style(RED);
        c.begin_path();
        polygon(&mut c, &outer);
        polygon(&mut c, &inner);
        c.fill(rule);
        c.into_image()
    };
    let nonzero = paint(FillRule::NonZero);
    let even_odd = paint(FillRule::EvenOdd);
    assert_eq!(pixel(&nonzero, 5, 5), RED_PIXEL);
    assert_eq!(pixel(&even_odd, 5, 5), CLEAR_PIXEL);
    assert_eq!(pixel(&nonzero, 2, 2), RED_PIXEL);
    assert_eq!(pixel(&even_odd, 2, 2), RED_PIXEL);
}

#[test]
fn clip_restricts_a_later_fill() {
    let mut c = canvas(10, 10);
    c.begin_path();
    polygon(&mut c, &rect(0.0, 0.0, 5.0, 10.0));
    c.clip(FillRule::NonZero);
    c.set_fill_style(RED);
    c.begin_path();
    polygon(&mut c, &rect(0.0, 0.0, 10.0, 10.0));
    c.fill(FillRule::NonZero);
    let img = c.into_image();
    assert_eq!(pixel(&img, 4, 9), RED_PIXEL);
    assert_eq!(pixel(&img, 5, 0), CLEAR_PIXEL);
}

#[test]
fn restore_brings_back_the_unclipped_state() {
    let mut c = canvas(10, 10);
    c.save();
    c.begin_path();
    polygon(&mut c, &rect(0.0, 0.0, 5.0, 10.0));
    c.clip(FillRule::NonZero);
    c.restore();
    c.set_fill_style(RED);
    c.begin_path();
    polygon(&mut c, &rect(0.0, 0.0, 10.0, 10.0));
    c.fill(FillRule::NonZero);
    let img = c.into_image();
    assert_eq!(pixel(&img, 9, 9), RED_PIXEL);
}

#[test]
fn stroked_line_has_its_line_width() {
    let mut c = canvas(20, 10);
    c.set_stroke_style(RED);
    c.set_line_width(3.0);
    c.begin_path();
    c.move_to((2.0, 5.0));
    c.line_to((18.0, 5.0));
    c.stroke();
    let img = c.into_image();
    // The band is y in [3.5, 6.5): rows 3 and 6 are half covered, rows 4 and 5 fully.
    assert_eq!(alpha(&img, 10, 2), 0);
    assert_eq!(alpha(&img, 10, 4), 255);
    assert_eq!(alpha(&img, 10, 5), 255);
    assert_eq!(alpha(&img, 10, 7), 0);
    let coverage: f64 = (0..10).map(|y| f64::from(alpha(&img, 10, y)) / 255.0).sum();
    assert!((coverage - 3.0).abs() < 0.02, "stroke coverage {coverage}");
}

#[test]
fn dashed_stroke_alternates_on_and_off() {
    let mut c = canvas(20, 10);
    c.set_stroke_style(RED);
    c.set_line_width(1.0);
    c.set_line_dash(&[4.0, 4.0]);
    c.begin_path();
    c.move_to((0.0, 5.0));
    c.line_to((20.0, 5.0));
    c.stroke();
    let img = c.into_image();
    for x in [2, 10, 18] {
        assert_eq!(alpha(&img, x, 4), 128, "on dash at x={x}");
    }
    for x in [6, 14] {
        assert_eq!(alpha(&img, x, 4), 0, "off gap at x={x}");
    }
}

#[test]
fn flattened_circle_has_the_area_of_a_circle() {
    // A circle of radius 10 from four cubic arcs.
    let k = 0.552_284_75 * 10.0;
    let mut c = canvas(40, 40);
    c.set_fill_style(RED);
    c.begin_path();
    c.move_to((30.0, 20.0));
    c.bezier_curve_to((30.0, 20.0 + k), (20.0 + k, 30.0), (20.0, 30.0));
    c.bezier_curve_to((20.0 - k, 30.0), (10.0, 20.0 + k), (10.0, 20.0));
    c.bezier_curve_to((10.0, 20.0 - k), (20.0 - k, 10.0), (20.0, 10.0));
    c.bezier_curve_to((20.0 + k, 10.0), (30.0, 20.0 - k), (30.0, 20.0));
    c.close_path();
    c.fill(FillRule::NonZero);
    let img = c.into_image();
    let area: f64 = img
        .pixels
        .iter()
        .skip(3)
        .step_by(4)
        .map(|&a| f64::from(a) / 255.0)
        .sum();
    // Chords lie inside the arc, by at most FLATNESS (0.25 px) each.
    let circle_area = PI * 100.0;
    assert!(
        area < circle_area && area > circle_area * 0.97,
        "circle area {area}"
    );
}

#[test]
fn canvas_buffer_is_four_bytes_per_pixel() {
    let mut c = canvas(7, 5);
    c.clear(RED);
    let img = c.into_image();
    assert_eq!(img.pixels.len(), 4 * 7 * 5);
    assert_eq!((img.width, img.height), (7, 5));
}

#[test]
fn join_and_cap_shape_the_stroke_ends() {
    // An L-shaped polyline with width 4: the outer corner is at (10, 2).
    let stroke_l = |join: &str| {
        let mut c = canvas(14, 14);
        c.set_stroke_style(RED);
        c.set_line_width(4.0);
        c.set_line_join(join);
        c.begin_path();
        c.move_to((2.0, 2.0));
        c.line_to((10.0, 2.0));
        c.line_to((10.0, 10.0));
        c.stroke();
        c.into_image()
    };
    // The miter reaches the corner pixel (11, 0); the bevel cuts it off.
    assert_eq!(alpha(&stroke_l("miter"), 11, 0), 255);
    assert_eq!(alpha(&stroke_l("bevel"), 11, 0), 0);

    // A square cap extends 1 px past the start at x = 4; a butt cap stops there.
    let stroke_cap = |cap: &str| {
        let mut c = canvas(14, 14);
        c.set_stroke_style(RED);
        c.set_line_width(2.0);
        c.set_line_cap(cap);
        c.begin_path();
        c.move_to((4.0, 5.0));
        c.line_to((10.0, 5.0));
        c.stroke();
        c.into_image()
    };
    assert_eq!(alpha(&stroke_cap("square"), 3, 4), 255);
    assert_eq!(alpha(&stroke_cap("butt"), 3, 4), 0);
}

#[test]
fn canvas_refuses_more_pixels_than_the_limit() {
    let result = RasterCanvas::new(10_000, 10_000, Matrix::IDENTITY);
    assert!(matches!(result, Err(PdfError::Limit(_))));
}

/// Renders a 20 x 10 point page with a red rectangle in its bottom-left corner, at `rotate`.
fn rotated_page(rotate: i64, scale: f64) -> RasterImage {
    let bytes = one_page_pdf("1 0 0 rg 0 0 10 5 re f", "[0 0 20 10]", rotate);
    let limits = Limits::default();
    let doc = Document::open(&bytes, limits).expect("test PDF opens");
    render_page(&doc, 0, scale, &limits).expect("page renders")
}

#[test]
fn render_page_places_the_rectangle_for_each_rotation() {
    // (rotate, width, height, a red pixel, a white pixel)
    let cases = [
        (0, 20, 10, (2, 7), (2, 2)),
        (90, 10, 20, (2, 2), (8, 2)),
        (180, 20, 10, (15, 2), (2, 7)),
        (270, 10, 20, (7, 15), (2, 2)),
    ];
    for (rotate, width, height, red, white) in cases {
        let img = rotated_page(rotate, 1.0);
        assert_eq!((img.width, img.height), (width, height), "rotate {rotate}");
        assert_eq!(img.pixels.len(), 4 * (width * height) as usize);
        assert_eq!(pixel(&img, red.0, red.1), RED_PIXEL, "rotate {rotate} red");
        assert_eq!(
            pixel(&img, white.0, white.1),
            WHITE_PIXEL,
            "rotate {rotate} white"
        );
    }
}

#[test]
fn render_page_scales_the_page() {
    let img = rotated_page(0, 2.0);
    assert_eq!((img.width, img.height), (40, 20));
    assert_eq!(pixel(&img, 4, 14), RED_PIXEL);
    assert_eq!(pixel(&img, 25, 14), WHITE_PIXEL);
}

#[test]
fn render_page_refuses_a_page_over_the_pixel_limit() {
    let bytes = one_page_pdf("0 g 0 0 1 1 re f", "[0 0 100000 100000]", 0);
    let limits = Limits::default();
    let doc = Document::open(&bytes, limits).expect("test PDF opens");
    assert!(matches!(
        render_page(&doc, 0, 1.0, &limits),
        Err(PdfError::Limit(_))
    ));
}
