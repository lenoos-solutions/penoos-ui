use penoos_ui_pdf_render::RasterImage;

/// The quarter turns for a rotation in degrees. `None` is no turn.
pub(crate) fn quarter_turns(degrees: Option<u16>) -> Result<u32, String> {
    match degrees.unwrap_or(0) {
        0 => Ok(0),
        90 => Ok(1),
        180 => Ok(2),
        270 => Ok(3),
        other => Err(format!("rotation {other} is not 0, 90, 180 or 270")),
    }
}

/// Turns `image` clockwise by `quarters` quarter turns. Fails when the pixel buffer does not
/// match the image size.
pub(crate) fn turn_clockwise(image: RasterImage, quarters: u32) -> Result<RasterImage, String> {
    let quarters = quarters % 4;
    if quarters == 0 {
        return Ok(image);
    }
    let (w, h) = (image.width as usize, image.height as usize);
    if image.pixels.len() != w * h * 4 {
        return Err("rendered pixels do not match the image size".to_owned());
    }
    let (out_w, out_h) = if quarters % 2 == 1 { (h, w) } else { (w, h) };
    let mut pixels = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (nx, ny) = match quarters {
                1 => (h - 1 - y, x),
                2 => (w - 1 - x, h - 1 - y),
                _ => (y, w - 1 - x),
            };
            let from = (y * w + x) * 4;
            let to = (ny * out_w + nx) * 4;
            pixels[to..to + 4].copy_from_slice(&image.pixels[from..from + 4]);
        }
    }
    Ok(RasterImage {
        width: out_w as u32,
        height: out_h as u32,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2×1 image: a red pixel then a blue pixel, left to right.
    fn pair() -> RasterImage {
        RasterImage {
            width: 2,
            height: 1,
            pixels: vec![255, 0, 0, 255, 0, 0, 255, 255],
        }
    }

    #[test]
    fn a_quarter_turn_swaps_the_sides_and_keeps_the_pixels_in_place() {
        let turned = turn_clockwise(pair(), 1).unwrap();
        assert_eq!((turned.width, turned.height), (1, 2));
        // Clockwise, the left pixel (red) ends on top.
        assert_eq!(turned.pixels, vec![255, 0, 0, 255, 0, 0, 255, 255]);
    }

    #[test]
    fn a_half_turn_reverses_the_pixels_and_keeps_the_size() {
        let turned = turn_clockwise(pair(), 2).unwrap();
        assert_eq!((turned.width, turned.height), (2, 1));
        assert_eq!(turned.pixels, vec![0, 0, 255, 255, 255, 0, 0, 255]);
    }

    #[test]
    fn only_right_angles_are_accepted() {
        assert_eq!(quarter_turns(None), Ok(0));
        assert_eq!(quarter_turns(Some(270)), Ok(3));
        assert!(quarter_turns(Some(45)).is_err());
    }
}
