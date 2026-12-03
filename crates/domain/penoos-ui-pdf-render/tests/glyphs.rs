//! Embedded font glyphs: a generated TrueType font drawn through a page, checked pixel by pixel,
//! and the commands that carry the outlines.

#[allow(dead_code)] // Each test binary uses a different subset of the shared helpers.
mod support;

use penoos_ui_pdf_core::{Document, Limits, PathSegment, display_list};
use penoos_ui_pdf_render::{DrawCommand, RasterImage, commands, render_page};
use support::one_page_pdf_with_font;

const EMBEDDED: &str = "<< /Type /Font /Subtype /TrueType /BaseFont /Square /FirstChar 65 \
    /LastChar 65 /Widths [1000] /FontDescriptor 6 0 R >>";
const HELVETICA: &str = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>";

/// A sfnt file with `tables`, each given by its tag.
fn sfnt(tables: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![0, 1, 0, 0];
    out.extend_from_slice(&(tables.len() as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    let mut offset = 12 + 16 * tables.len();
    let mut body = Vec::new();
    for (tag, data) in tables {
        out.extend_from_slice(*tag);
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        body.extend_from_slice(data);
        while body.len() % 4 != 0 {
            body.push(0);
        }
        offset = 12 + 16 * tables.len() + body.len();
    }
    out.extend(body);
    out
}

/// A TrueType font with one glyph, `A` (glyph 1): the square from (0, 0) to (1000, 1000) in a
/// 1000-unit em. The cmap is format 4 with one segment for 0x41.
fn square_font() -> Vec<u8> {
    let mut glyph = Vec::new();
    for v in [1i16, 0, 0, 1000, 1000] {
        glyph.extend(v.to_be_bytes());
    }
    glyph.extend(3u16.to_be_bytes());
    glyph.extend(0u16.to_be_bytes());
    glyph.extend([1u8; 4]);
    for dx in [0i16, 1000, 0, -1000] {
        glyph.extend(dx.to_be_bytes());
    }
    for dy in [0i16, 0, 1000, 0] {
        glyph.extend(dy.to_be_bytes());
    }
    let mut head = vec![0u8; 54];
    head[18..20].copy_from_slice(&1000u16.to_be_bytes());
    let maxp = vec![0, 0, 0x50, 0, 0, 2];
    let loca: Vec<u8> = [0u16, 0, 17].iter().flat_map(|v| v.to_be_bytes()).collect();
    let mut cmap = vec![0, 0, 0, 1, 0, 3, 0, 1, 0, 0, 0, 12];
    let words: [u16; 16] = [
        4,
        32,
        0,
        4,
        4,
        1,
        0, // format, length, language, segCountX2, search, entry, shift
        0x41,
        0xffff, // endCode
        0,      // reservedPad
        0x41,
        0xffff, // startCode
        (-64i16) as u16,
        1, // idDelta: 0x41 maps to glyph 1
        0,
        0, // idRangeOffset
    ];
    cmap.extend(words.iter().flat_map(|v| v.to_be_bytes()));
    sfnt(&[
        (b"head", head),
        (b"maxp", maxp),
        (b"loca", loca),
        (b"glyf", glyph),
        (b"cmap", cmap),
    ])
}

fn render(content: &str, font: &str, program: Option<&[u8]>) -> RasterImage {
    let bytes = one_page_pdf_with_font(content, font, program);
    let limits = Limits::default();
    let doc = Document::open(&bytes, limits).expect("test PDF opens");
    render_page(&doc, 0, 1.0, &limits).expect("test PDF renders")
}

fn pixel(img: &RasterImage, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * img.width + x) * 4) as usize;
    img.pixels[i..i + 4].try_into().expect("four bytes")
}

fn non_white(img: &RasterImage) -> usize {
    img.pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[..3] != [255, 255, 255])
        .count()
}

#[test]
fn an_embedded_glyph_is_filled_where_the_text_puts_it() {
    // The square is 50 points at (20, 20) in user space: device pixels x 20..70, y 30..80.
    let img = render(
        "BT /F1 50 Tf 20 20 Td (A) Tj ET",
        EMBEDDED,
        Some(&square_font()),
    );
    assert_eq!(
        pixel(&img, 45, 55),
        [0, 0, 0, 255],
        "the glyph's centre is painted"
    );
    assert_eq!(
        pixel(&img, 5, 5),
        [255, 255, 255, 255],
        "far from the glyph stays white"
    );
    assert_eq!(non_white(&img), 2500, "exactly the 50 by 50 square");
}

#[test]
fn an_embedded_glyph_is_a_path_fill_in_the_commands() {
    let bytes = one_page_pdf_with_font(
        "BT /F1 50 Tf 20 20 Td (A) Tj ET",
        EMBEDDED,
        Some(&square_font()),
    );
    let limits = Limits::default();
    let doc = Document::open(&bytes, limits).expect("test PDF opens");
    let list = display_list(&doc, 0, &limits).expect("display list");
    let draw = commands(&list, &limits).expect("commands");
    assert!(
        !draw
            .iter()
            .any(|c| matches!(c, DrawCommand::FillText { .. }))
    );
    let glyph = draw
        .iter()
        .find_map(|c| match c {
            DrawCommand::FillGlyph { segments, .. } => Some(segments),
            _ => None,
        })
        .expect("a FillGlyph command");
    assert_eq!(
        glyph[..2],
        [
            PathSegment::Move((20.0, 20.0)),
            PathSegment::Line((70.0, 20.0)),
        ],
        "the outline is in user space: 1000 units scaled to 50 points, from the origin"
    );
    // Move, four lines round the square (the last closes it), then Close.
    assert_eq!(glyph.len(), 6);
}

#[test]
fn a_standard_14_font_draws_no_pixels_yet() {
    let img = render("BT /F1 50 Tf 20 20 Td (A) Tj ET", HELVETICA, None);
    assert_eq!(
        non_white(&img),
        0,
        "standard-14 text has no outline to fill"
    );
}
