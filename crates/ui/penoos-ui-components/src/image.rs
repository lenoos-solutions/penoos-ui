//! Image: a lazy-loaded image with alt text, fixed dimensions, and an optional placeholder.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `src` | required | The image URL. |
//! | `alt` | required | The text alternative. Pass `""` for a decorative image. |
//! | `width`, `height` | required | Intrinsic size in pixels. The browser reserves the space before the image loads, so the layout does not shift. |
//! | `placeholder` | none | A CSS color shown behind the image while it loads. |
//! | `preview` | none | A small image shown blurred behind the main one. It is removed when the main image loads. |
//! | `srcset`, `sizes` | none | Responsive sources, set as the `srcset` and `sizes` attributes. |
//! | `fallback` | none | Text shown in place of the image when the file fails to load. |
//! | `aspect_ratio` | none | `width` and `height` of the box, as the CSS `aspect-ratio`. |
//!
//! Loading is `lazy` and decoding is `async`, so an image below the fold does not delay the page.
//! The alt text is a required argument of [`ImageProps::new`], so an image cannot be built
//! without one. A preview, a fallback, or both need a wrapper `<span>`, which becomes the root;
//! otherwise the root is the `<img>` itself.

use penoos_ui_view::{
    Renderer, Shared, add_listener, append_child, remove_attribute, remove_child, set_attribute,
    set_class, set_style,
};

use crate::util::{el, text_in};

/// The props of [`image_blur`].
pub struct ImageProps {
    src: String,
    alt: String,
    width: u32,
    height: u32,
    placeholder: Option<String>,
    preview: Option<String>,
    srcset: Option<(String, String)>,
    fallback: Option<String>,
    aspect: Option<(u32, u32)>,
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
            preview: None,
            srcset: None,
            fallback: None,
            aspect: None,
        }
    }

    /// Sets the color shown behind the image until it loads, such as `"#e5e7eb"`.
    #[must_use]
    pub fn placeholder(mut self, color: &str) -> Self {
        self.placeholder = Some(color.to_owned());
        self
    }

    /// Shows a small, low-resolution image blurred behind the main one. It is removed when the
    /// main image loads, so the picture sharpens in place.
    #[must_use]
    pub fn preview(mut self, url: &str) -> Self {
        self.preview = Some(url.to_owned());
        self
    }

    /// Sets the `srcset` and `sizes` attributes, so the browser picks a size for the screen.
    #[must_use]
    pub fn srcset(mut self, value: &str, sizes: &str) -> Self {
        self.srcset = Some((value.to_owned(), sizes.to_owned()));
        self
    }

    /// Shows `text` in place of the image when the file fails to load.
    #[must_use]
    pub fn fallback(mut self, text: &str) -> Self {
        self.fallback = Some(text.to_owned());
        self
    }

    /// Sets the box's aspect ratio, for an image whose size is not known in advance. A zero
    /// width or height is ignored.
    #[must_use]
    pub fn aspect_ratio(mut self, width: u32, height: u32) -> Self {
        if width > 0 && height > 0 {
            self.aspect = Some((width, height));
        }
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
        preview,
        srcset,
        fallback,
        aspect,
    } = props;
    let img = el(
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
    if let Some((value, sizes)) = &srcset {
        set_attribute(r, &img, "srcset", value);
        set_attribute(r, &img, "sizes", sizes);
    }

    let stacked = preview.is_some() || fallback.is_some();
    let root = if stacked {
        el(r, "span", &[("class", "penoos-image-frame")])
    } else {
        img.clone()
    };
    if let Some(url) = &preview {
        let blurred = el(
            r,
            "img",
            &[
                ("src", url),
                ("alt", ""),
                ("aria-hidden", "true"),
                ("class", "penoos-image__preview"),
            ],
        );
        append_child(r, &root, &blurred);
        let (handle, frame, low) = (Shared::clone(r), root.clone(), blurred);
        add_listener(
            r,
            &img,
            "load",
            Box::new(move || remove_child(&handle, &frame, &low)),
        );
    }
    if stacked {
        append_child(r, &root, &img);
    }
    if let Some(text) = &fallback {
        let note = el(
            r,
            "span",
            &[("class", "penoos-image__fallback"), ("hidden", "")],
        );
        text_in(r, &note, text);
        append_child(r, &root, &note);
        let (handle, picture, shown) = (Shared::clone(r), img.clone(), note);
        add_listener(
            r,
            &img,
            "error",
            Box::new(move || {
                set_attribute(&handle, &picture, "hidden", "");
                remove_attribute(&handle, &shown, "hidden");
            }),
        );
    }
    if let Some(color) = &placeholder {
        set_style(r, &root, "background-color", color);
    }
    if let Some((w, h)) = aspect {
        set_class(r, &root, "penoos-image--ratio", true);
        set_style(r, &root, "aspect-ratio", &format!("{w} / {h}"));
    }
    root
}

#[cfg(test)]
mod tests {
    use penoos_ui_view::testing::RecordingRenderer;
    use penoos_ui_view::{Mounted, mount};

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
    fn preview_sits_behind_the_image_and_is_removed_on_load() {
        let m = build(ImageProps::new("/big.jpg", "Harbor", 640, 360).preview("/small.jpg"));
        let (frame, preview, main) = {
            let r = m.renderer.borrow();
            let children = r.children(m.root);
            (m.root, children[0], children[1])
        };
        {
            let r = m.renderer.borrow();
            assert_eq!(r.tag(frame), Some("span"));
            assert_eq!(r.attr(preview, "src"), Some("/small.jpg"));
            assert_eq!(r.attr(preview, "aria-hidden"), Some("true"));
            assert_eq!(r.attr(main, "src"), Some("/big.jpg"));
        }
        RecordingRenderer::fire(&m.renderer, main, "load");
        assert_eq!(m.renderer.borrow().children(frame).len(), 1);
    }

    #[test]
    fn srcset_and_sizes_are_set_on_the_image() {
        let m = build(ImageProps::new("/a.jpg", "A", 1, 1).srcset("/a-2x.jpg 2x", "50vw"));
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "srcset"), Some("/a-2x.jpg 2x"));
        assert_eq!(r.attr(m.root, "sizes"), Some("50vw"));
    }

    #[test]
    fn fallback_text_appears_only_when_the_file_fails_to_load() {
        let m =
            build(ImageProps::new("/missing.jpg", "Harbor", 1, 1).fallback("Photo unavailable"));
        let (main, note) = {
            let r = m.renderer.borrow();
            let children = r.children(m.root);
            (children[0], children[1])
        };
        assert_eq!(m.renderer.borrow().attr(note, "hidden"), Some(""));
        RecordingRenderer::fire(&m.renderer, main, "error");
        let r = m.renderer.borrow();
        assert_eq!(r.attr(main, "hidden"), Some(""));
        assert_eq!(r.attr(note, "hidden"), None);
        assert_eq!(r.text(r.children(note)[0]), Some("Photo unavailable"));
    }

    #[test]
    fn aspect_ratio_sets_a_class_and_the_css_property() {
        let m = build(ImageProps::new("/a.jpg", "A", 1, 1).aspect_ratio(4, 3));
        let r = m.renderer.borrow();
        assert!(r.has_class(m.root, "penoos-image--ratio"));
        assert_eq!(r.style(m.root, "aspect-ratio"), Some("4 / 3"));
    }

    #[test]
    fn empty_alt_marks_a_decorative_image() {
        let m = build(ImageProps::new("/divider.png", "", 10, 2));
        assert_eq!(m.renderer.borrow().attr(m.root, "alt"), Some(""));
    }
}
