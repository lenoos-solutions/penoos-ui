//! GIF decoding of a hand-built two-frame fixture.
//!
//! The fixture was written byte by byte, not produced by an encoder. The screen is 2 x 2 with a
//! global palette of red, blue, green and black. Frame 1 has no transparency, a 50 ms delay, and
//! LZW data for the indices 0 1 1 0 (`44 02 05`, with a clear code first). Frame 2 makes index 2
//! transparent, has a delay of 1 hundredth of a second (shown at the 20 ms floor), and holds LZW
//! data for the indices 2 2 2 2 (`94 55`). Both LZW streams use codes of 3 bits and then 4 bits
//! once the table reaches 8 entries.

use penoos_ui_pdf_core::{Limits, PdfError, decode_gif};

const GIF: &[u8] = &[
    // "GIF89a", a 2 x 2 screen, and a 4-colour global palette.
    0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x02, 0x00, 0x02, 0x00, 0xF1, 0x00, 0x00, //
    0xFF, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x00,
    // Frame 1: graphic control (50 ms, no transparency), then the image.
    0x21, 0xF9, 0x04, 0x00, 0x05, 0x00, 0x00, 0x00, 0x2C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02,
    0x00, 0x00, 0x02, 0x03, 0x44, 0x02, 0x05, 0x00,
    // Frame 2: graphic control (transparent index 2, 10 ms), then the image.
    0x21, 0xF9, 0x04, 0x01, 0x01, 0x00, 0x02, 0x00, 0x2C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02,
    0x00, 0x00, 0x02, 0x02, 0x94, 0x55, 0x00, 0x3B,
];

/// The first frame in RGBA: red, blue on the top row, blue, red on the bottom row.
const FIRST_FRAME: [u8; 16] = [
    255, 0, 0, 255, 0, 0, 255, 255, //
    0, 0, 255, 255, 255, 0, 0, 255,
];

#[test]
fn every_frame_is_composed_with_its_delay() {
    let frames = decode_gif(GIF, Limits::default()).unwrap();
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].delay_ms, 50);
    // A delay of 10 ms is raised to the 20 ms floor.
    assert_eq!(frames[1].delay_ms, 20);
    for frame in &frames {
        assert_eq!((frame.image.width, frame.image.height), (2, 2));
        assert_eq!(frame.image.components, 4);
        assert_eq!(frame.image.data.len(), 16);
    }
    assert_eq!(frames[0].image.data, FIRST_FRAME);
}

#[test]
fn a_transparent_index_leaves_the_frame_below_it() {
    let frames = decode_gif(GIF, Limits::default()).unwrap();
    // Frame 2 is all index 2, which is transparent. Without transparency it would be green.
    assert_eq!(frames[1].image.data, frames[0].image.data);
}

#[test]
fn a_file_that_ends_early_keeps_the_complete_frames() {
    // Cut the file where frame 2's graphic control extension starts.
    let second_control = GIF
        .windows(2)
        .enumerate()
        .filter(|(_, w)| *w == [0x21, 0xF9])
        .nth(1)
        .map(|(at, _)| at)
        .unwrap();
    let frames = decode_gif(&GIF[..second_control], Limits::default()).unwrap();
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].image.data, FIRST_FRAME);
}

#[test]
fn bad_files_and_limits_are_errors() {
    assert!(matches!(
        decode_gif(b"PNG not a gif", Limits::default()),
        Err(PdfError::Invalid(_))
    ));

    // The LZW minimum code size of frame 1 is at byte 43. A size of 1 is not valid.
    let mut bad = GIF.to_vec();
    bad[43] = 1;
    assert!(matches!(
        decode_gif(&bad, Limits::default()),
        Err(PdfError::Invalid(_))
    ));

    let small = Limits {
        max_image_pixels: 3,
        ..Limits::default()
    };
    assert!(matches!(decode_gif(GIF, small), Err(PdfError::Limit(_))));

    let tiny_budget = Limits {
        max_bytes: 20,
        ..Limits::default()
    };
    assert!(matches!(
        decode_gif(GIF, tiny_budget),
        Err(PdfError::Limit(_))
    ));
}
