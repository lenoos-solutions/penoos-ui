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

use penoos_ui_reactive::{Signal, untrack};
use penoos_ui_view::{Prop, Renderer, Shared, Slot, add_listener, append_child, set_style};

use crate::dropdown_menu::{DropdownMenuProps, MenuEntry, dropdown_menu};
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

/// The props of [`button`] and [`icon_button`].
pub struct ButtonProps {
    label: String,
    variant: ButtonVariant,
    size: ButtonSize,
    kind: ButtonKind,
    disabled: Option<Prop<bool>>,
    loading: Option<Prop<bool>>,
    loading_label: String,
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
            loading_label: "Loading".to_owned(),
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

    /// Sets the text announced when the button starts loading. The default is "Loading". Pass a
    /// translated string for other languages.
    #[must_use]
    pub fn loading_label(mut self, text: &str) -> Self {
        self.loading_label = text.to_owned();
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
    build(r, props, None)
}

/// Builds an icon-only button. `icon` is drawn in place of the label and hidden from assistive
/// technology. The label of `props` is the accessible name, unless `aria_label` overrides it.
pub fn icon_button<R: Renderer>(r: &Shared<R>, props: ButtonProps, icon: &Slot<R>) -> R::Node {
    build(r, props, Some(icon))
}

/// A split button: a primary button that runs `on_click`, next to a "More options" menu that
/// lists `menu_entries`. The menu's id derives from `label`, so labels must be distinct.
pub fn split_button<R: Renderer>(
    r: &Shared<R>,
    label: &str,
    on_click: impl FnMut() + 'static,
    menu_entries: Vec<MenuEntry>,
) -> R::Node {
    let wrapper = el(r, "div", &[("class", "penoos-split-button")]);
    let primary = button(r, ButtonProps::new(label).on_click(on_click));
    append_child(r, &wrapper, &primary);
    let menu_id = format!("{}-menu", label.to_lowercase().replace(' ', "-"));
    let menu = dropdown_menu(
        r,
        DropdownMenuProps::new(&menu_id, "More options", menu_entries),
    );
    append_child(r, &wrapper, &menu);
    wrapper
}

fn build<R: Renderer>(r: &Shared<R>, props: ButtonProps, icon: Option<&Slot<R>>) -> R::Node {
    let ButtonProps {
        label,
        variant,
        size,
        kind,
        disabled,
        loading,
        loading_label,
        aria_label,
        on_click,
    } = props;
    let icon_class = if icon.is_some() {
        "penoos-button--icon"
    } else {
        ""
    };
    let class = classes(["penoos-button", variant.class(), size.class(), icon_class]);
    let node = el(r, "button", &[("type", kind.as_str()), ("class", &class)]);
    match (&aria_label, icon) {
        (Some(name), _) => penoos_ui_view::set_attribute(r, &node, "aria-label", name),
        (None, Some(_)) => penoos_ui_view::set_attribute(r, &node, "aria-label", &label),
        (None, None) => {}
    }

    let is_disabled = move || disabled.is_some_and(|d| d.get());
    let is_loading = move || loading.is_some_and(|l| l.get());
    bind_attr(r, &node, "disabled", move || html_bool(is_disabled()));
    bind_attr(r, &node, "aria-busy", move || aria_bool(is_loading()));
    bind_attr(r, &node, "aria-disabled", move || aria_bool(is_loading()));
    bind(r, &node, move |r, node| {
        penoos_ui_view::set_class(r, node, "is-loading", is_loading());
    });

    // The spinner exists only for sighted users: the busy state is announced by the status region.
    let spinner = el(
        r,
        "span",
        &[
            ("class", "penoos-spinner penoos-spinner--inline"),
            ("aria-hidden", "true"),
        ],
    );
    penoos_ui_view::append_child(r, &node, &spinner);
    bind(r, &spinner, move |r, node| {
        set_style(r, node, "display", if is_loading() { "" } else { "none" });
    });

    let announcement = el(
        r,
        "span",
        &[("class", "penoos-sr-only"), ("aria-live", "polite")],
    );
    let announcement_text = penoos_ui_view::create_text(r, "");
    penoos_ui_view::append_child(r, &announcement, &announcement_text);
    bind(r, &announcement_text, move |r, node| {
        let text = if is_loading() {
            loading_label.clone()
        } else {
            String::new()
        };
        penoos_ui_view::set_text(r, node, &text);
    });
    penoos_ui_view::append_child(r, &node, &announcement);

    match icon {
        Some(icon) => {
            if let Some(glyph) = icon.render(r) {
                let wrapper = el(
                    r,
                    "span",
                    &[("class", "penoos-button__icon"), ("aria-hidden", "true")],
                );
                penoos_ui_view::append_child(r, &wrapper, &glyph);
                penoos_ui_view::insert_before(r, &node, &wrapper, Some(&announcement));
            }
        }
        None => text_in(r, &node, &label),
    }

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

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, Slot, create_text, mount};

    use super::{ButtonProps, button, icon_button};
    use crate::util::has_class_attr;

    fn announcement(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        let r = m.renderer.borrow();
        *r.children(m.root)
            .iter()
            .find(|n| r.attr(**n, "aria-live") == Some("polite"))
            .expect("the button has a live region")
    }

    fn announced_text(m: &Mounted<RecordingRenderer>) -> String {
        let r = m.renderer.borrow();
        r.text(r.children(announcement(m))[0])
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn icon_button_hides_the_icon_and_names_the_button_by_its_label() {
        let m = mount(
            |r| {
                let icon = Slot::new(|r| create_text(r, "×"));
                icon_button(r, ButtonProps::new("Close dialog"), &icon)
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "aria-label"), Some("Close dialog"));
        assert!(has_class_attr(&r, m.root, "penoos-button--icon"));
        let wrapper = r.children(m.root)[1];
        assert_eq!(r.attr(wrapper, "aria-hidden"), Some("true"));
        assert_eq!(r.text(r.children(wrapper)[0]), Some("×"));
    }

    #[test]
    fn loading_announcement_uses_the_localized_label_and_defaults_to_english() {
        let loading = Signal::new(false);
        let m = mount(
            |r| button(r, ButtonProps::new("Save").loading(loading)),
            RecordingRenderer::new(),
        );
        assert_eq!(announced_text(&m), "");
        loading.set(true);
        assert_eq!(announced_text(&m), "Loading");

        let loading = Signal::new(true);
        let m = mount(
            |r| {
                button(
                    r,
                    ButtonProps::new("Enregistrer")
                        .loading(loading)
                        .loading_label("Chargement"),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(announced_text(&m), "Chargement");
    }

    #[test]
    fn a_split_button_runs_its_action_and_has_a_separate_menu_trigger() {
        use super::split_button;
        use crate::dropdown_menu::{MenuEntry, MenuItem};
        use std::cell::Cell;
        use std::rc::Rc;

        let saves = Rc::new(Cell::new(0));
        let count = Rc::clone(&saves);
        let m = mount(
            move |r| {
                let entries = vec![MenuEntry::Item(MenuItem::new("Save as draft"))];
                split_button(r, "Save", move || count.set(count.get() + 1), entries)
            },
            RecordingRenderer::new(),
        );
        let primary = m.renderer.borrow().children(m.root)[0];
        assert_eq!(m.renderer.borrow().tag(primary), Some("button"));
        RecordingRenderer::fire(&m.renderer, primary, "click");
        assert_eq!(saves.get(), 1);
        assert_eq!(m.renderer.borrow().children(m.root).len(), 2);
    }
}
