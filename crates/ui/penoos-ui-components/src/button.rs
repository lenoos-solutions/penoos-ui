//! Button.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The visible text, and the accessible name. |
//! | `variant` | `Default` | `Default`, `Outline`, `Ghost`, `Destructive`. |
//! | `size` | `Md` | `Sm`, `Md`, `Lg`. Every size keeps a target of at least 24 by 24 CSS pixels. |
//! | `kind` | `Button` | The HTML `type`: `button`, `submit`, or `reset`. |
//! | `disabled` | `false` | Reactive. Sets `disabled`, so the button leaves the tab order. |
//! | `loading` | `false` | Reactive. Sets `aria-busy` and `aria-disabled`, keeps focus, and ignores clicks. |
//! | `aria_label` | none | Use only when the label cannot say what the button does. |
//! | `on_click` | none | Runs on click and on Enter or Space, which the browser sends as clicks. |
//!
//! Accessibility: a real `<button>`, so keyboard and assistive technology work without extra
//! code. A loading button stays focusable and announces its busy state instead of vanishing from
//! the tab order.

use penoos_reactive::{untrack, Signal};
use penoos_view::{add_listener, set_style, Prop, Renderer, Shared};

use crate::util::{aria_bool, bind, bind_attr, classes, el, html_bool, text_in};

/// The look of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action.
    #[default]
    Default,
    /// A secondary action with a border.
    Outline,
    /// A low-emphasis action.
    Ghost,
    /// An action that destroys data.
    Destructive,
}

impl ButtonVariant {
    /// The class that selects this variant.
    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "penoos-button--default",
            Self::Outline => "penoos-button--outline",
            Self::Ghost => "penoos-button--ghost",
            Self::Destructive => "penoos-button--destructive",
        }
    }
}

/// The size of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    /// Compact.
    Sm,
    /// Normal.
    #[default]
    Md,
    /// Large.
    Lg,
}

impl ButtonSize {
    /// The class that selects this size.
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "penoos-button--sm",
            Self::Md => "penoos-button--md",
            Self::Lg => "penoos-button--lg",
        }
    }
}

/// The HTML `type` of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    /// A plain button.
    #[default]
    Button,
    /// Submits its form.
    Submit,
    /// Resets its form.
    Reset,
}

impl ButtonKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Submit => "submit",
            Self::Reset => "reset",
        }
    }
}

/// The props of [`button`].
pub struct ButtonProps {
    label: String,
    variant: ButtonVariant,
    size: ButtonSize,
    kind: ButtonKind,
    disabled: Option<Prop<bool>>,
    loading: Option<Prop<bool>>,
    aria_label: Option<String>,
    on_click: Option<Box<dyn FnMut()>>,
}

impl ButtonProps {
    /// Props for a button with `label`.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            kind: ButtonKind::default(),
            disabled: None,
            loading: None,
            aria_label: None,
            on_click: None,
        }
    }

    /// Sets the variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the HTML `type`.
    #[must_use]
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Binds `loading` to the parent's signal.
    #[must_use]
    pub fn loading(mut self, loading: Signal<bool>) -> Self {
        self.loading = Some(Prop::new(loading));
        self
    }

    /// Sets an accessible name that replaces the label for assistive technology.
    #[must_use]
    pub fn aria_label(mut self, label: &str) -> Self {
        self.aria_label = Some(label.to_owned());
        self
    }

    /// Sets the click handler.
    #[must_use]
    pub fn on_click(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// Builds a button.
pub fn button<R: Renderer>(r: &Shared<R>, props: ButtonProps) -> R::Node {
    let ButtonProps {
        label,
        variant,
        size,
        kind,
        disabled,
        loading,
        aria_label,
        on_click,
    } = props;
    let class = classes(["penoos-button", variant.class(), size.class()]);
    let node = el(r, "button", &[("type", kind.as_str()), ("class", &class)]);
    if let Some(name) = &aria_label {
        penoos_view::set_attribute(r, &node, "aria-label", name);
    }

    let is_disabled = move || disabled.is_some_and(|d| d.get());
    let is_loading = move || loading.is_some_and(|l| l.get());
    bind_attr(r, &node, "disabled", move || html_bool(is_disabled()));
    bind_attr(r, &node, "aria-busy", move || aria_bool(is_loading()));
    bind_attr(r, &node, "aria-disabled", move || aria_bool(is_loading()));
    bind(r, &node, move |r, node| {
        penoos_view::set_class(r, node, "is-loading", is_loading());
    });

    // The spinner exists only for sighted users: the busy state is announced by `aria-busy`.
    let spinner = el(
        r,
        "span",
        &[
            ("class", "penoos-spinner penoos-spinner--inline"),
            ("aria-hidden", "true"),
        ],
    );
    penoos_view::append_child(r, &node, &spinner);
    bind(r, &spinner, move |r, node| {
        set_style(r, node, "display", if is_loading() { "" } else { "none" });
    });
    text_in(r, &node, &label);

    if let Some(mut handler) = on_click {
        add_listener(
            r,
            &node,
            "click",
            Box::new(move || {
                // A loading button stays focusable, so the click is dropped here.
                if !untrack(|| is_disabled() || is_loading()) {
                    handler();
                }
            }),
        );
    }
    node
}
