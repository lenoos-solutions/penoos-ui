//! Demos for loading components: shimmer, skeleton, spinner.

use penoos_ui_components::{
    ShimmerShape, SpinnerProps, SpinnerSize, shimmer, shimmer_group, shimmer_shaped,
    shimmer_text_lines, skeleton, skeleton_circle, skeleton_image, skeleton_sweep,
    skeleton_text_lines, spinner, spinner_with,
};
use penoos_ui_view::{Renderer, Shared};

use super::{group, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "shimmer" => group(
            r,
            vec![
                variant(r, "A block", shimmer(r, "240px", "16px")),
                variant(
                    r,
                    "A circle",
                    shimmer_shaped(r, "48px", "48px", ShimmerShape::Circle),
                ),
                variant(r, "Text lines", shimmer_text_lines(r, 3, "60%")),
                variant(
                    r,
                    "A card-like group",
                    shimmer_group(r, &[("100%", "120px"), ("80%", "14px")]),
                ),
            ],
        ),
        "skeleton" => group(
            r,
            vec![
                variant(r, "A block", skeleton(r, "240px", "16px")),
                variant(r, "A circle", skeleton_circle(r, "48px")),
                variant(r, "An image", skeleton_image(r, "240px", "120px")),
                variant(r, "A sweep", skeleton_sweep(r, "240px", "16px")),
                variant(r, "Text lines", skeleton_text_lines(r, 3, "60%")),
            ],
        ),
        "spinner" => group(
            r,
            vec![
                variant(r, "Default", spinner(r, "Loading")),
                variant(
                    r,
                    "Large, with a caption",
                    spinner_with(
                        r,
                        SpinnerProps::new("Saving")
                            .size(SpinnerSize::Lg)
                            .caption("Please wait"),
                    ),
                ),
            ],
        ),
        _ => return None,
    };
    Some(node)
}
