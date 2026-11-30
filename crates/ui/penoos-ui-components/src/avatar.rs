//! An accessible avatar with an image or initials fallback.

use crate::util::{el, text_in};
use penoos_view::{Renderer, Shared};

/// Avatar props.
pub struct AvatarProps {
    pub name: String,
    pub src: Option<String>,
    pub size: u32,
}
impl AvatarProps {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            src: None,
            size: 40,
        }
    }
    pub fn src(mut self, src: &str) -> Self {
        self.src = Some(src.into());
        self
    }
    pub fn size(mut self, size: u32) -> Self {
        self.size = size.max(16);
        self
    }
}

/// Builds an avatar.
pub fn avatar<R: Renderer>(r: &Shared<R>, props: AvatarProps) -> R::Node {
    if let Some(src) = props.src {
        el(
            r,
            "img",
            &[
                ("src", &src),
                ("alt", &props.name),
                ("width", &props.size.to_string()),
                ("height", &props.size.to_string()),
                ("class", "penoos-avatar"),
            ],
        )
    } else {
        let initials = props
            .name
            .split_whitespace()
            .take(2)
            .filter_map(|w| w.chars().next())
            .collect::<String>()
            .to_ascii_uppercase();
        let n = el(
            r,
            "span",
            &[
                ("role", "img"),
                ("aria-label", &props.name),
                ("class", "penoos-avatar"),
            ],
        );
        text_in(r, &n, &initials);
        n
    }
}
