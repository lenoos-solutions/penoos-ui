//! Demos for media components: carousel, image.

use penoos_ui_components::{CarouselProps, ImageProps, carousel, image_blur};
use penoos_ui_view::{Renderer, Shared};

use super::{group, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "carousel" => group(
            r,
            vec![
                variant(
                    r,
                    "Dots and previous and next",
                    carousel(
                        r,
                        CarouselProps::new(&["First slide", "Second slide", "Third slide"])
                            .dots()
                            .label("Highlights"),
                    ),
                ),
                variant(
                    r,
                    "Vertical, without wrapping",
                    carousel(
                        r,
                        CarouselProps::new(&["Step one", "Step two"])
                            .vertical()
                            .wrap(false)
                            .label("Steps"),
                    ),
                ),
            ],
        ),
        "image" => group(
            r,
            vec![
                variant(
                    r,
                    "Reserved size, with a fallback",
                    image_blur(
                        r,
                        ImageProps::new(
                            "images/sample.svg",
                            "A bar chart of the month's results",
                            320,
                            180,
                        )
                        .placeholder("#e5e7eb")
                        .fallback("Chart unavailable"),
                    ),
                ),
                variant(
                    r,
                    "Fixed aspect ratio",
                    image_blur(
                        r,
                        ImageProps::new("images/sample.svg", "The same chart, square", 160, 160)
                            .aspect_ratio(1, 1),
                    ),
                ),
            ],
        ),
        _ => return None,
    };
    Some(node)
}
