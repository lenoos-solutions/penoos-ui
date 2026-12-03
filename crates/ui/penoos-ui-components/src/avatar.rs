//! Avatar: a round picture of a person, or their initials when there is no picture.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `name` | required | The person's name. It is the alt text of the image, the accessible name of the initials, and the source of the initials. |
//! | `src` | none | An image URL. When unset, the avatar shows initials. |
//! | `size` | `Md` | `Sm`, `Md`, `Lg`, `Xl`. |
//! | `status` | none | An [`AvatarStatus`] dot at the corner: online, away, busy, or offline. |
//!
//! Initials are the first letter of the first two words, in upper case.
//!
//! Structure: a `span` root holds the picture and the optional status dot. The picture is a
//! `span` with `role="img"` and the name as its label. An image picture contains an `img` with
//! empty alt text, so the name is read once.
//!
//! Loading and fallback: while a picture loads, the picture has the `penoos-shimmer` class. When
//! the image fails to load, the `img` is replaced by the initials, so a broken picture never shows.
//!
//! [`avatar_group`] lays out several avatars that overlap, with a "+N" count for those past `max`.

use penoos_ui_view::{Renderer, Shared, add_listener, append_child, remove_child, set_class};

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

/// The status shown as a dot on the avatar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarStatus {
    /// Available now.
    Online,
    /// Away from the keyboard.
    Away,
    /// Do not disturb.
    Busy,
    /// Not available.
    Offline,
}

impl AvatarStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Away => "Away",
            Self::Busy => "Busy",
            Self::Offline => "Offline",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Online => "penoos-avatar__status--online",
            Self::Away => "penoos-avatar__status--away",
            Self::Busy => "penoos-avatar__status--busy",
            Self::Offline => "penoos-avatar__status--offline",
        }
    }
}

/// The props of [`avatar`].
pub struct AvatarProps {
    name: String,
    src: Option<String>,
    size: AvatarSize,
    status: Option<AvatarStatus>,
}

impl AvatarProps {
    /// Props for the person called `name`.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            src: None,
            size: AvatarSize::default(),
            status: None,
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

    /// Shows a status dot at the corner, labelled with the status.
    #[must_use]
    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// Builds an avatar.
pub fn avatar<R: Renderer>(r: &Shared<R>, props: AvatarProps) -> R::Node {
    let AvatarProps {
        name,
        src,
        size,
        status,
    } = props;
    let root = el(r, "span", &[("class", "penoos-avatar-root")]);
    let picture_class = classes(["penoos-avatar", size.class()]);
    let picture = el(
        r,
        "span",
        &[
            ("role", "img"),
            ("aria-label", &name),
            ("class", &picture_class),
        ],
    );
    match src {
        Some(src) => {
            set_class(r, &picture, "penoos-shimmer", true);
            let img = el(
                r,
                "img",
                &[("src", &src), ("alt", ""), ("class", "penoos-avatar__img")],
            );
            append_child(r, &picture, &img);

            let (loaded_r, loaded_picture) = (Shared::clone(r), picture.clone());
            add_listener(
                r,
                &img,
                "load",
                Box::new(move || set_class(&loaded_r, &loaded_picture, "penoos-shimmer", false)),
            );

            let (failed_r, failed_picture, failed_img) =
                (Shared::clone(r), picture.clone(), img.clone());
            let initials_text = initials(&name);
            add_listener(
                r,
                &img,
                "error",
                Box::new(move || {
                    set_class(&failed_r, &failed_picture, "penoos-shimmer", false);
                    remove_child(&failed_r, &failed_picture, &failed_img);
                    text_in(&failed_r, &failed_picture, &initials_text);
                }),
            );
        }
        None => text_in(r, &picture, &initials(&name)),
    }
    append_child(r, &root, &picture);

    if let Some(status) = status {
        let dot = el(
            r,
            "span",
            &[
                ("role", "img"),
                ("aria-label", status.label()),
                ("class", &classes(["penoos-avatar__status", status.class()])),
            ],
        );
        append_child(r, &root, &dot);
    }
    root
}

/// Builds a row of avatars that overlap. The first `max` are shown, followed by a "+N" count of
/// the rest, which is labelled "N more".
pub fn avatar_group<R: Renderer>(r: &Shared<R>, people: Vec<AvatarProps>, max: usize) -> R::Node {
    let group = el(
        r,
        "span",
        &[("role", "group"), ("class", "penoos-avatar-group")],
    );
    let hidden = people.len().saturating_sub(max);
    for person in people.into_iter().take(max) {
        append_child(r, &group, &avatar(r, person));
    }
    if hidden > 0 {
        let more = el(
            r,
            "span",
            &[
                ("role", "img"),
                ("aria-label", &format!("{hidden} more")),
                (
                    "class",
                    &classes([
                        "penoos-avatar",
                        AvatarSize::Md.class(),
                        "penoos-avatar-group__more",
                    ]),
                ),
            ],
        );
        text_in(r, &more, &format!("+{hidden}"));
        append_child(r, &group, &more);
    }
    group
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
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    use super::*;
    use crate::util::has_class_attr;

    fn build(props: AvatarProps) -> Mounted<RecordingRenderer> {
        mount(|r| avatar(r, props), RecordingRenderer::new())
    }

    fn picture(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[0]
    }

    fn text(m: &Mounted<RecordingRenderer>) -> String {
        let r = m.renderer.borrow();
        let picture = r.children(m.root)[0];
        r.text(r.children(picture)[0])
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn avatar_without_src_shows_initials_labelled_by_name() {
        let m = build(AvatarProps::new("Ada Lovelace"));
        {
            let r = m.renderer.borrow();
            let picture = picture(&m);
            assert_eq!(r.tag(picture), Some("span"));
            assert_eq!(r.attr(picture, "role"), Some("img"));
            assert_eq!(r.attr(picture, "aria-label"), Some("Ada Lovelace"));
        }
        assert_eq!(text(&m), "AL");
    }

    #[test]
    fn avatar_with_src_is_an_image_with_the_name_as_label() {
        let m = build(AvatarProps::new("Ada Lovelace").src("/ada.png"));
        let r = m.renderer.borrow();
        let img = r.children(picture(&m))[0];
        assert_eq!(r.tag(img), Some("img"));
        assert_eq!(r.attr(img, "src"), Some("/ada.png"));
        assert_eq!(r.attr(img, "alt"), Some(""));
        assert_eq!(r.attr(picture(&m), "aria-label"), Some("Ada Lovelace"));
    }

    #[test]
    fn picture_shimmers_until_it_loads() {
        let m = build(AvatarProps::new("Ada").src("/ada.png"));
        let img = m.renderer.borrow().children(picture(&m))[0];
        assert!(m.renderer.borrow().has_class(picture(&m), "penoos-shimmer"));
        RecordingRenderer::fire(&m.renderer, img, "load");
        assert!(!m.renderer.borrow().has_class(picture(&m), "penoos-shimmer"));
    }

    #[test]
    fn a_failed_picture_is_replaced_by_initials() {
        let m = build(AvatarProps::new("Grace Hopper").src("/broken.png"));
        let img = m.renderer.borrow().children(picture(&m))[0];
        RecordingRenderer::fire(&m.renderer, img, "error");
        assert_eq!(m.renderer.borrow().children(picture(&m)).len(), 1);
        assert_eq!(text(&m), "GH");
        assert!(!m.renderer.borrow().has_class(picture(&m), "penoos-shimmer"));
    }

    #[test]
    fn status_dot_is_a_labelled_sibling_of_the_picture() {
        let m = build(AvatarProps::new("Ada").status(AvatarStatus::Busy));
        let r = m.renderer.borrow();
        let dot = r.children(m.root)[1];
        assert_eq!(r.attr(dot, "aria-label"), Some("Busy"));
        assert!(has_class_attr(&r, dot, "penoos-avatar__status--busy"));
    }

    #[test]
    fn avatar_group_overlaps_up_to_the_limit_and_counts_the_rest() {
        let people = ["Ada", "Grace", "Alan", "Edsger", "Barbara"]
            .into_iter()
            .map(AvatarProps::new)
            .collect();
        let m = mount(|r| avatar_group(r, people, 3), RecordingRenderer::new());
        let r = m.renderer.borrow();
        let children = r.children(m.root);
        assert_eq!(children.len(), 4);
        let count = children[3];
        assert_eq!(r.attr(count, "aria-label"), Some("2 more"));
        assert_eq!(r.text(r.children(count)[0]), Some("+2"));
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
        let class = r.attr(picture(&m), "class").unwrap_or_default();
        assert!(class.contains("penoos-avatar--xl"));
        assert!(!class.contains("penoos-avatar--md"));
    }
}
