//! Card: a surface that groups content under an optional title and description.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Names the title element, so it must be unique on the page. |
//! | `title` | none | When set, the card is a `<section>` labelled by its title. |
//! | `description` | none | Text under the title. |
//! | `heading_level` | `3` | 1 to 6. Pick the level that keeps the page's heading order. |
//! | content slot | none | Rendered in the body when the parent provides one. |

use penoos_view::{append_child, set_attribute, Renderer, Shared, Slot};

use crate::util::{el, text_in};

/// The props of [`card`].
#[derive(Default)]
pub struct CardProps {
    id: String,
    title: Option<String>,
    description: Option<String>,
    level: u8,
}

impl CardProps {
    /// A card with an `id`. The id names the title element, so it must be unique.
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            title: None,
            description: None,
            level: 3,
        }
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
    let section = el(r, "section", &[("class", "penoos-card")]);
    let title_id = format!("{}-title", props.id);
    if let Some(title) = &props.title {
        set_attribute(r, &section, "aria-labelledby", &title_id);
        let tag = format!("h{}", props.level);
        let heading = el(
            r,
            &tag,
            &[("id", &title_id), ("class", "penoos-card__title")],
        );
        text_in(r, &heading, title);
        append_child(r, &section, &heading);
    }
    if let Some(text) = &props.description {
        let p = el(r, "p", &[("class", "penoos-card__description")]);
        text_in(r, &p, text);
        append_child(r, &section, &p);
    }
    if let Some(body) = content.render(r) {
        let wrapper = el(r, "div", &[("class", "penoos-card__content")]);
        append_child(r, &wrapper, &body);
        append_child(r, &section, &wrapper);
    }
    section
}

#[cfg(test)]
mod tests {
    use penoos_ssr::render_to_string;
    use penoos_view::Slot;

    use super::{card, CardProps};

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
}
