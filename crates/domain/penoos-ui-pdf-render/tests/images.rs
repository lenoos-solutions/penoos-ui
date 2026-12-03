//! Images drawn by `render_page`: decoded through `penoos-ui-pdf-core`, placed by the CTM, and
//! sampled at the pixels they cover.

mod support;

use penoos_ui_pdf_core::{Document, Limits};
use penoos_ui_pdf_render::{RasterImage, render_page};
use support::{one_page_pdf, one_page_pdf_with_image};

const WHITE: [u8; 4] = [255, 255, 255, 255];
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const YELLOW: [u8; 4] = [255, 255, 0, 255];

fn render(bytes: &[u8]) -> RasterImage {
    let limits = Limits::default();
    let doc = Document::open(bytes, limits).expect("test PDF opens");
    render_page(&doc, 0, 1.0, &limits).expect("page renders")
}

fn pixel(img: &RasterImage, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * img.width + x) * 4) as usize;
    img.pixels[i..i + 4].try_into().expect("four bytes")
}

/// The 2 x 2 colour image is painted into the 10 x 10 point square at the origin, which is the
/// bottom-left of the 20 x 20 page: the top row of the image is at device rows 10 to 14.
fn assert_quadrants(img: &RasterImage) {
    assert_eq!(pixel(img, 2, 12), RED, "top-left");
    assert_eq!(pixel(img, 7, 12), GREEN, "top-right");
    assert_eq!(pixel(img, 2, 17), BLUE, "bottom-left");
    assert_eq!(pixel(img, 7, 17), YELLOW, "bottom-right");
    assert_eq!(pixel(img, 15, 5), WHITE, "outside the image");
    assert_eq!(pixel(img, 2, 5), WHITE, "above the image");
}

#[test]
fn an_inline_rgb_image_is_drawn_at_its_mapped_pixels() {
    let content = "q 10 0 0 10 0 0 cm BI /W 2 /H 2 /BPC 8 /CS /RGB /F /AHx ID \
                   FF0000 00FF00 0000FF FFFF00> EI Q";
    let img = render(&one_page_pdf(content, "[0 0 20 20]", 0));
    assert_quadrants(&img);
}

#[test]
fn an_image_xobject_is_drawn_at_its_mapped_pixels() {
    let data = [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 0];
    let image = "/Type /XObject /Subtype /Image /Width 2 /Height 2 /BitsPerComponent 8 /ColorSpace /DeviceRGB";
    let bytes = one_page_pdf_with_image("q 10 0 0 10 0 0 cm /Im1 Do Q", image, &data);
    assert_quadrants(&render(&bytes));
}

#[test]
fn a_stencil_mask_is_filled_with_the_fill_colour() {
    // Sample 0 paints and sample 1 is masked out, so only the left half takes the blue fill.
    let content = "0 0 1 rg q 10 0 0 10 0 0 cm BI /W 2 /H 1 /IM true /F /AHx ID 40> EI Q";
    let img = render(&one_page_pdf(content, "[0 0 20 20]", 0));
    assert_eq!(pixel(&img, 2, 15), BLUE);
    assert_eq!(pixel(&img, 7, 15), WHITE);
}

#[test]
fn an_unsupported_image_is_skipped_and_the_rest_of_the_page_draws() {
    let content = "1 0 0 rg 0 0 20 10 re f q 10 0 0 10 0 0 cm BI /W 1 /H 1 /BPC 8 \
                   /CS /RGB /F [/AHx /JPXDecode] ID 00> EI Q";
    let img = render(&one_page_pdf(content, "[0 0 20 20]", 0));
    assert_eq!(pixel(&img, 2, 15), RED);
    assert_eq!(pixel(&img, 15, 5), WHITE);
}

#[test]
fn the_clip_limits_where_an_image_is_drawn() {
    // The clip keeps x < 5, so the right half of the image square stays white.
    let content = "0 0 5 20 re W n q 10 0 0 10 0 0 cm BI /W 2 /H 2 /BPC 8 /CS /RGB /F /AHx ID \
                   FF0000 00FF00 0000FF FFFF00> EI Q";
    let img = render(&one_page_pdf(content, "[0 0 20 20]", 0));
    assert_eq!(pixel(&img, 2, 12), RED);
    assert_eq!(pixel(&img, 7, 12), WHITE);
    assert_eq!(pixel(&img, 7, 17), WHITE);
}
