//! Card: a surface that groups content under an optional title and description.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Names the title element, so it must be unique on the page. |
//! | `title` | none | When set, the card is a `<section>` labelled by its title. |
//! | `description` | none | Text under the title. |
//! | `heading_level` | `3` | 1 to 6. Pick the level that keeps the page's heading order. |
//! | content slot | none | Rendered in the body when the parent provides one. |
//! | `href` | none | Makes the card one link around the media, title, description and content. |
//! | [`card_with_slots`] | none | Adds a media slot above the title and a footer slot for actions. The footer stays outside the link. |

use penoos_ui_view::{Renderer, Shared, Slot, append_child, set_attribute};

use crate::util::{el, text_in};

/// The props of [`card`].
#[derive(Default)]
pub struct CardProps {
    id: String,
    title: Option<String>,
    description: Option<String>,
    level: u8,
    href: Option<String>,
}

impl CardProps {
    /// A card with an `id`. The id names the title element, so it must be unique.
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            title: None,
            description: None,
            level: 3,
            href: None,
        }
    }

    /// Makes the whole card a link to `href`. The link wraps everything except the footer.
    #[must_use]
    pub fn href(mut self, href: &str) -> Self {
        self.href = Some(href.to_owned());
        self
    }

    /// Sets the title.
    #[must_use]
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_owned());
        self
    }

    /// Sets the description under the title.
    #[must_use]
    pub fn description(mut self, text: &str) -> Self {
        self.description = Some(text.to_owned());
        self
    }

    /// Sets the heading level of the title, from 1 to 6. The default is 3.
    #[must_use]
    pub fn heading_level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }
}

/// Builds a card. `content` is rendered in the body when the parent gave one.
pub fn card<R: Renderer>(r: &Shared<R>, props: CardProps, content: &Slot<R>) -> R::Node {
    card_with_slots(r, props, &Slot::empty(), content, &Slot::empty())
}

/// Builds a card with a media slot above the title and a footer slot after the content. The
/// footer holds actions, so it is kept outside the link when the card has an `href`.
///
/// With an `href`, the media, title, description, and content sit in one `<a>`, so the whole card
/// is a single link target.
pub fn card_with_slots<R: Renderer>(
    r: &Shared<R>,
    props: CardProps,
    media: &Slot<R>,
    content: &Slot<R>,
    footer: &Slot<R>,
) -> R::Node {
    let section = el(r, "section", &[("class", "penoos-card")]);
    let title_id = format!("{}-title", props.id);
    if props.title.is_some() {
        set_attribute(r, &section, "aria-labelledby", &title_id);
    }
    let body = match &props.href {
        Some(href) => {
            let link = el(r, "a", &[("href", href), ("class", "penoos-card__link")]);
            append_child(r, &section, &link);
            link
        }
        None => section.clone(),
    };
    if let Some(node) = media.render(r) {
        let wrapper = el(r, "div", &[("class", "penoos-card__media")]);
        append_child(r, &wrapper, &node);
        append_child(r, &body, &wrapper);
    }
    if let Some(title) = &props.title {
        let tag = format!("h{}", props.level);
        let heading = el(
            r,
            &tag,
            &[("id", &title_id), ("class", "penoos-card__title")],
        );
        text_in(r, &heading, title);
        append_child(r, &body, &heading);
    }
    if let Some(text) = &props.description {
        let p = el(r, "p", &[("class", "penoos-card__description")]);
        text_in(r, &p, text);
        append_child(r, &body, &p);
    }
    if let Some(node) = content.render(r) {
        let wrapper = el(r, "div", &[("class", "penoos-card__content")]);
        append_child(r, &wrapper, &node);
        append_child(r, &body, &wrapper);
    }
    if let Some(node) = footer.render(r) {
        let wrapper = el(r, "div", &[("class", "penoos-card__footer")]);
        append_child(r, &wrapper, &node);
        append_child(r, &section, &wrapper);
    }
    section
}

#[cfg(test)]
mod tests {
    use penoos_ui_ssr::render_to_string;
    use penoos_ui_view::Slot;

    use super::{CardProps, card, card_with_slots};
    use crate::util::has_class_attr;

    #[test]
    fn heading_level_is_clamped_to_one_through_six() {
        assert_eq!(CardProps::new("a").heading_level(0).level, 1);
        assert_eq!(CardProps::new("a").heading_level(9).level, 6);
        assert_eq!(CardProps::new("a").heading_level(2).level, 2);
    }

    #[test]
    fn the_title_is_a_level_three_heading_unless_told_otherwise() {
        let page = render_to_string(|r| card(r, CardProps::new("a").title("T"), &Slot::empty()));
        assert!(
            page.html
                .contains("<h3 class=\"penoos-card__title\" id=\"a-title\">T</h3>"),
            "{}",
            page.html
        );
    }

    #[test]
    fn media_sits_above_the_title_and_the_footer_below_the_content() {
        use penoos_ui_view::testing::RecordingRenderer;
        use penoos_ui_view::{create_text, mount};

        let m = mount(
            |r| {
                let media = Slot::new(|r| create_text(r, "img"));
                let content = Slot::new(|r| create_text(r, "body"));
                let footer = Slot::new(|r| create_text(r, "action"));
                card_with_slots(r, CardProps::new("a").title("T"), &media, &content, &footer)
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let children = r.children(m.root);
        assert!(has_class_attr(&r, children[0], "penoos-card__media"));
        assert_eq!(r.tag(children[1]), Some("h3"));
        assert!(has_class_attr(&r, children[2], "penoos-card__content"));
        assert!(has_class_attr(&r, children[3], "penoos-card__footer"));
    }

    #[test]
    fn href_makes_one_link_around_the_content_and_keeps_the_footer_outside() {
        use penoos_ui_view::testing::RecordingRenderer;
        use penoos_ui_view::{create_text, mount};

        let m = mount(
            |r| {
                let footer = Slot::new(|r| create_text(r, "Buy"));
                card_with_slots(
                    r,
                    CardProps::new("a").title("Plan").href("/plans/pro"),
                    &Slot::empty(),
                    &Slot::empty(),
                    &footer,
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let children = r.children(m.root);
        let link = children[0];
        assert_eq!(r.tag(link), Some("a"));
        assert_eq!(r.attr(link, "href"), Some("/plans/pro"));
        assert_eq!(r.tag(r.children(link)[0]), Some("h3"));
        assert!(has_class_attr(&r, children[1], "penoos-card__footer"));
    }
}
