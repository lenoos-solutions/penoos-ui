//! Display components: Card, Badge, Alert, Separator, Spinner, Progress, and Skeleton.
//!
//! None of them takes focus. Each carries the role or hiding that its meaning needs:
//!
//! - **Alert**: `role="alert"` for warnings and errors (read at once), `role="status"` for
//!   information and success (read when the user is idle).
//! - **Separator**: `role="separator"` with its orientation, or `role="none"` when decorative.
//! - **Spinner**: `role="status"` with a label, so loading is announced once.
//! - **Progress**: `role="progressbar"` with `aria-valuenow`, or no value when indeterminate.
//! - **Skeleton**: `aria-hidden="true"`. It is a placeholder for content the page announces
//!   elsewhere, for example with a spinner or a busy region.
//! - **Card**: a `<section>` labelled by its title when it has one.

use penoos_reactive::Signal;
use penoos_view::{append_child, set_attribute, set_style, Prop, Renderer, Shared, Slot};

use crate::util::{bind, bind_attr, classes, el, text_in};

// ---- Card ----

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

    /// Sets the heading level of the title, from 1 to 6. The default is 3. Pick the level that
    /// keeps the page's heading order intact.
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
        let tag = format!("h{}", props.level.clamp(1, 6));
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

// ---- Badge ----

/// The look of a badge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// Neutral.
    #[default]
    Default,
    /// An accent.
    Accent,
    /// A problem.
    Danger,
}

/// Builds a badge with `text`.
pub fn badge<R: Renderer>(r: &Shared<R>, text: &str, variant: BadgeVariant) -> R::Node {
    let modifier = match variant {
        BadgeVariant::Default => "penoos-badge--default",
        BadgeVariant::Accent => "penoos-badge--accent",
        BadgeVariant::Danger => "penoos-badge--danger",
    };
    let node = el(
        r,
        "span",
        &[("class", &classes(["penoos-badge", modifier]))],
    );
    text_in(r, &node, text);
    node
}

// ---- Alert ----

/// The kind of an alert.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    /// Information. Read when the user is idle.
    #[default]
    Info,
    /// A success. Read when the user is idle.
    Success,
    /// A warning. Read at once.
    Warning,
    /// An error. Read at once.
    Danger,
}

impl AlertVariant {
    /// The ARIA role: `alert` interrupts the user, `status` waits.
    pub fn role(self) -> &'static str {
        match self {
            Self::Info | Self::Success => "status",
            Self::Warning | Self::Danger => "alert",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Info => "penoos-alert--info",
            Self::Success => "penoos-alert--success",
            Self::Warning => "penoos-alert--warning",
            Self::Danger => "penoos-alert--danger",
        }
    }
}

/// Builds an alert with a short `title` and a `message`.
pub fn alert<R: Renderer>(
    r: &Shared<R>,
    variant: AlertVariant,
    title: &str,
    message: &str,
) -> R::Node {
    let node = el(
        r,
        "div",
        &[
            ("role", variant.role()),
            ("class", &classes(["penoos-alert", variant.class()])),
        ],
    );
    let heading = el(r, "strong", &[("class", "penoos-alert__title")]);
    text_in(r, &heading, title);
    append_child(r, &node, &heading);
    let body = el(r, "p", &[("class", "penoos-alert__message")]);
    text_in(r, &body, message);
    append_child(r, &node, &body);
    node
}

// ---- Separator ----

/// The direction of a separator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    /// A horizontal rule.
    #[default]
    Horizontal,
    /// A vertical rule.
    Vertical,
}

/// Builds a separator. A decorative one is hidden from assistive technology.
pub fn separator<R: Renderer>(
    r: &Shared<R>,
    orientation: Orientation,
    decorative: bool,
) -> R::Node {
    let (word, modifier) = match orientation {
        Orientation::Horizontal => ("horizontal", "penoos-separator--horizontal"),
        Orientation::Vertical => ("vertical", "penoos-separator--vertical"),
    };
    let node = el(
        r,
        "div",
        &[("class", &classes(["penoos-separator", modifier]))],
    );
    if decorative {
        set_attribute(r, &node, "role", "none");
    } else {
        set_attribute(r, &node, "role", "separator");
        set_attribute(r, &node, "aria-orientation", word);
    }
    node
}

// ---- Spinner ----

/// Builds a spinner that announces `label`, such as "Loading results".
pub fn spinner<R: Renderer>(r: &Shared<R>, label: &str) -> R::Node {
    el(
        r,
        "span",
        &[
            ("role", "status"),
            ("aria-label", label),
            ("class", "penoos-spinner"),
        ],
    )
}

// ---- Progress ----

/// Builds a progress bar named `label`. `value` runs from 0 to `max`; `None` is indeterminate.
pub fn progress<R: Renderer>(
    r: &Shared<R>,
    label: &str,
    value: Option<Signal<f64>>,
    max: f64,
) -> R::Node {
    let max = if max.is_finite() && max > 0.0 {
        max
    } else {
        100.0
    };
    let node = el(
        r,
        "div",
        &[
            ("role", "progressbar"),
            ("aria-label", label),
            ("aria-valuemin", "0"),
            ("class", "penoos-progress"),
        ],
    );
    set_attribute(r, &node, "aria-valuemax", &max.to_string());
    let bar = el(
        r,
        "div",
        &[("class", "penoos-progress__bar"), ("aria-hidden", "true")],
    );
    append_child(r, &node, &bar);

    let value = value.map(Prop::new);
    // Out-of-range and non-finite input is clamped, so the bar never overflows its track.
    let current = move || {
        value
            .map(|v| v.get().clamp(0.0, max))
            .filter(|v| v.is_finite())
    };
    bind_attr(r, &node, "aria-valuenow", move || {
        current().map(|v| v.to_string())
    });
    bind(r, &bar, move |r, bar| match current() {
        Some(v) => set_style(r, bar, "width", &format!("{}%", v / max * 100.0)),
        None => set_style(r, bar, "width", ""),
    });
    bind(r, &node, move |r, node| {
        penoos_view::set_class(r, node, "is-indeterminate", current().is_none());
    });
    node
}

// ---- Skeleton ----

/// Builds a skeleton placeholder with a CSS `width` and `height`, such as `12rem` and `1rem`.
pub fn skeleton<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    let node = el(
        r,
        "div",
        &[("class", "penoos-skeleton"), ("aria-hidden", "true")],
    );
    set_style(r, &node, "width", width);
    set_style(r, &node, "height", height);
    node
}
