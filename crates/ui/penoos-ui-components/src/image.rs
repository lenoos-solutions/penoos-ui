//! Image: a lazy-loaded image with alt text, fixed dimensions, and an optional placeholder.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `src` | required | The image URL. |
//! | `alt` | required | The text alternative. Pass `""` for a decorative image. |
//! | `width`, `height` | required | Intrinsic size in pixels. The browser reserves the space before the image loads, so the layout does not shift. |
//! | `placeholder` | none | A CSS color shown behind the image while it loads. |
//!
//! Loading is `lazy` and decoding is `async`, so an image below the fold does not delay the page.
//! The alt text is a required argument of [`ImageProps::new`], so an image cannot be built
//! without one.

use penoos_view::{set_style, Renderer, Shared};

use crate::util::el;

/// The props of [`image_blur`].
pub struct ImageProps {
    src: String,
    alt: String,
    width: u32,
    height: u32,
    placeholder: Option<String>,
}

impl ImageProps {
    /// Props for an image with its `src`, its `alt` text, and its intrinsic size.
    pub fn new(src: &str, alt: &str, width: u32, height: u32) -> Self {
        Self {
            src: src.to_owned(),
            alt: alt.to_owned(),
            width,
            height,
            placeholder: None,
        }
    }

    /// Sets the color shown behind the image until it loads, such as `"#e5e7eb"`.
    #[must_use]
    pub fn placeholder(mut self, color: &str) -> Self {
        self.placeholder = Some(color.to_owned());
        self
    }
}

/// Builds an image.
pub fn image_blur<R: Renderer>(r: &Shared<R>, props: ImageProps) -> R::Node {
    let ImageProps {
        src,
        alt,
        width,
        height,
        placeholder,
    } = props;
    let node = el(
        r,
        "img",
        &[
            ("src", &src),
            ("alt", &alt),
            ("width", &width.to_string()),
            ("height", &height.to_string()),
            ("loading", "lazy"),
            ("decoding", "async"),
            ("class", "penoos-image"),
        ],
    );
    if let Some(color) = &placeholder {
        set_style(r, &node, "background-color", color);
    }
    node
}

#[cfg(test)]
mod tests {
    use penoos_view::testing::RecordingRenderer;
    use penoos_view::{mount, Mounted};

    use super::*;

    fn build(props: ImageProps) -> Mounted<RecordingRenderer> {
        mount(|r| image_blur(r, props), RecordingRenderer::new())
    }

    #[test]
    fn image_has_alt_text_and_fixed_size() {
        let m = build(ImageProps::new("/cat.png", "A cat", 320, 200));
        let r = m.renderer.borrow();
        assert_eq!(r.tag(m.root), Some("img"));
        assert_eq!(r.attr(m.root, "src"), Some("/cat.png"));
        assert_eq!(r.attr(m.root, "alt"), Some("A cat"));
        assert_eq!(r.attr(m.root, "width"), Some("320"));
        assert_eq!(r.attr(m.root, "height"), Some("200"));
    }

    #[test]
    fn image_loads_lazily_and_decodes_async() {
        let m = build(ImageProps::new("/cat.png", "A cat", 1, 1));
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "loading"), Some("lazy"));
        assert_eq!(r.attr(m.root, "decoding"), Some("async"));
    }

    #[test]
    fn placeholder_sets_a_background_only_when_given() {
        let plain = build(ImageProps::new("/a.png", "", 1, 1));
        assert_eq!(
            plain
                .renderer
                .borrow()
                .style(plain.root, "background-color"),
            None
        );

        let with = build(ImageProps::new("/a.png", "", 1, 1).placeholder("#e5e7eb"));
        assert_eq!(
            with.renderer.borrow().style(with.root, "background-color"),
            Some("#e5e7eb")
        );
    }

    #[test]
    fn empty_alt_marks_a_decorative_image() {
        let m = build(ImageProps::new("/divider.png", "", 10, 2));
        assert_eq!(m.renderer.borrow().attr(m.root, "alt"), Some(""));
    }
}
