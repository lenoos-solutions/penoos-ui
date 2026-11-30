//! Avatar: a round picture of a person, or their initials when there is no picture.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `name` | required | The person's name. It is the alt text of the image, the accessible name of the initials, and the source of the initials. |
//! | `src` | none | An image URL. When unset, the avatar shows initials. |
//! | `size` | `Md` | `Sm`, `Md`, `Lg`, `Xl`. |
//!
//! Initials are the first letter of the first two words, in upper case. Accessibility: an image
//! avatar is an `<img>` with the name as alt text. An initials avatar is a `role="img"` with the
//! name as its label, so the letters are not read out one by one.
//!
//! Fallback to initials when the image fails to load is not implemented yet.

use penoos_view::{Renderer, Shared};

use crate::util::{classes, el, text_in};

/// The size of an avatar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    /// 24 pixels.
    Sm,
    /// 40 pixels.
    #[default]
    Md,
    /// 56 pixels.
    Lg,
    /// 80 pixels.
    Xl,
}

impl AvatarSize {
    /// The class that selects this size.
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "penoos-avatar--sm",
            Self::Md => "penoos-avatar--md",
            Self::Lg => "penoos-avatar--lg",
            Self::Xl => "penoos-avatar--xl",
        }
    }
}

/// The props of [`avatar`].
pub struct AvatarProps {
    name: String,
    src: Option<String>,
    size: AvatarSize,
}

impl AvatarProps {
    /// Props for the person called `name`.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            src: None,
            size: AvatarSize::default(),
        }
    }

    /// Shows the picture at `src` instead of initials.
    #[must_use]
    pub fn src(mut self, src: &str) -> Self {
        self.src = Some(src.to_owned());
        self
    }

    /// Sets the size.
    #[must_use]
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }
}

/// Builds an avatar.
pub fn avatar<R: Renderer>(r: &Shared<R>, props: AvatarProps) -> R::Node {
    let class = classes(["penoos-avatar", props.size.class()]);
    if let Some(src) = &props.src {
        el(
            r,
            "img",
            &[("src", src), ("alt", &props.name), ("class", &class)],
        )
    } else {
        let node = el(
            r,
            "span",
            &[
                ("role", "img"),
                ("aria-label", &props.name),
                ("class", &class),
            ],
        );
        text_in(r, &node, &initials(&props.name));
        node
    }
}

/// The first letter of the first two words, in upper case.
fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .collect::<String>()
        .to_uppercase()
}

#[cfg(test)]
mod tests {
    use penoos_view::testing::RecordingRenderer;
    use penoos_view::{mount, Mounted};

    use super::*;

    fn build(props: AvatarProps) -> Mounted<RecordingRenderer> {
        mount(|r| avatar(r, props), RecordingRenderer::new())
    }

    fn text(m: &Mounted<RecordingRenderer>) -> String {
        let r = m.renderer.borrow();
        r.text(r.children(m.root)[0]).unwrap_or_default().to_owned()
    }

    #[test]
    fn avatar_without_src_shows_initials_labelled_by_name() {
        let m = build(AvatarProps::new("Ada Lovelace"));
        {
            let r = m.renderer.borrow();
            assert_eq!(r.tag(m.root), Some("span"));
            assert_eq!(r.attr(m.root, "role"), Some("img"));
            assert_eq!(r.attr(m.root, "aria-label"), Some("Ada Lovelace"));
        }
        assert_eq!(text(&m), "AL");
    }

    #[test]
    fn avatar_with_src_is_an_image_with_the_name_as_alt() {
        let m = build(AvatarProps::new("Ada Lovelace").src("/ada.png"));
        let r = m.renderer.borrow();
        assert_eq!(r.tag(m.root), Some("img"));
        assert_eq!(r.attr(m.root, "src"), Some("/ada.png"));
        assert_eq!(r.attr(m.root, "alt"), Some("Ada Lovelace"));
    }

    #[test]
    fn initials_use_at_most_two_words_and_one_word_gives_one_letter() {
        let three = build(AvatarProps::new("grace brewster hopper"));
        assert_eq!(text(&three), "GB");
        let one = build(AvatarProps::new("madonna"));
        assert_eq!(text(&one), "M");
    }

    #[test]
    fn each_size_selects_its_class() {
        let m = build(AvatarProps::new("Ada").size(AvatarSize::Xl));
        let r = m.renderer.borrow();
        let class = r.attr(m.root, "class").unwrap_or_default();
        assert!(class.contains("penoos-avatar--xl"));
        assert!(!class.contains("penoos-avatar--md"));
    }
}
