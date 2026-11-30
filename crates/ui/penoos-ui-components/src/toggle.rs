//! Checkbox and Switch: two-state controls bound to a `Model<bool>`.
//!
//! Both are `<button>` elements with a role and `aria-checked`, driven only by the model. A
//! native checkbox keeps its own checked state after the first click, which would drift from
//! the model, so the state lives in one place here. A button also gives keyboard support for
//! free: Space and Enter fire `click`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Ties the visible label to the control. |
//! | `label` | required | The visible text and the accessible name (`aria-labelledby`). |
//! | `checked` | required | A `Model<bool>`. |
//! | `disabled` | `false` | Reactive. A disabled control ignores clicks and leaves the tab order. |
//! | `description` | none | Help text, linked with `aria-describedby`. |
//!
//! Role: `checkbox` for [`checkbox`], `switch` for [`switch`]. A checkbox that needs a mixed
//! state is a later addition.

use penoos_reactive::{untrack, Signal};
use penoos_view::{add_listener, append_child, set_attribute, Model, Prop, Renderer, Shared};

use crate::util::{bind_attr, el, html_bool, text_in};

/// The props shared by [`checkbox`] and [`switch`].
pub struct ToggleProps {
    id: String,
    label: String,
    checked: Model<bool>,
    disabled: Option<Prop<bool>>,
    description: Option<String>,
}

impl ToggleProps {
    /// Props for a control with `id`, a visible `label`, and a bound `checked` model.
    pub fn new(id: &str, label: &str, checked: Model<bool>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            checked,
            disabled: None,
            description: None,
        }
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Adds help text.
    #[must_use]
    pub fn description(mut self, text: &str) -> Self {
        self.description = Some(text.to_owned());
        self
    }
}

/// Builds a checkbox.
pub fn checkbox<R: Renderer>(r: &Shared<R>, props: ToggleProps) -> R::Node {
    toggle(r, props, "checkbox", "penoos-checkbox")
}

/// Builds a switch.
pub fn switch<R: Renderer>(r: &Shared<R>, props: ToggleProps) -> R::Node {
    toggle(r, props, "switch", "penoos-switch")
}

fn toggle<R: Renderer>(
    r: &Shared<R>,
    props: ToggleProps,
    role: &'static str,
    class: &'static str,
) -> R::Node {
    let ToggleProps {
        id,
        label,
        checked,
        disabled,
        description,
    } = props;
    let (label_id, desc_id) = (format!("{id}-label"), format!("{id}-description"));

    let wrapper = el(r, "div", &[("class", "penoos-toggle")]);
    let control = el(
        r,
        "button",
        &[
            ("id", &id),
            ("type", "button"),
            ("role", role),
            ("class", class),
            ("aria-labelledby", &label_id),
        ],
    );
    if description.is_some() {
        set_attribute(r, &control, "aria-describedby", &desc_id);
    }
    let is_disabled = move || disabled.is_some_and(|d| d.get());
    bind_attr(r, &control, "aria-checked", move || {
        Some(if checked.get() { "true" } else { "false" }.to_owned())
    });
    bind_attr(r, &control, "disabled", move || html_bool(is_disabled()));
    add_listener(
        r,
        &control,
        "click",
        Box::new(move || {
            if !untrack(is_disabled) {
                checked.set(!checked.get());
            }
        }),
    );
    // A decorative mark that CSS fills in from `aria-checked`.
    let mark = el(
        r,
        "span",
        &[("class", "penoos-toggle__mark"), ("aria-hidden", "true")],
    );
    append_child(r, &control, &mark);
    append_child(r, &wrapper, &control);

    // A real label, so a click on the text toggles the control too.
    let label_node = el(
        r,
        "label",
        &[("id", &label_id), ("for", &id), ("class", "penoos-label")],
    );
    text_in(r, &label_node, &label);
    append_child(r, &wrapper, &label_node);
    if let Some(text) = &description {
        let help = el(r, "p", &[("id", &desc_id), ("class", "penoos-help")]);
        text_in(r, &help, text);
        append_child(r, &wrapper, &help);
    }
    wrapper
}

#[cfg(test)]
mod tests {
    use penoos_reactive::Signal;
    use penoos_ssr::render_to_string;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Model};

    use super::{checkbox, switch, ToggleProps};

    #[test]
    fn the_control_is_a_native_button_so_space_and_enter_toggle_it() {
        let m = mount(
            |r| {
                checkbox(
                    r,
                    ToggleProps::new("news", "News", Model::new(Signal::new(false))),
                )
            },
            RecordingRenderer::new(),
        );
        let control: RecordedNode = m.renderer.borrow().children(m.root)[0];
        let renderer = m.renderer.borrow();
        assert_eq!(renderer.tag(control), Some("button"));
        assert_eq!(renderer.attr(control, "type"), Some("button"));
        assert_eq!(renderer.attr(control, "tabindex"), None);
    }

    #[test]
    fn without_a_description_there_is_no_help_text_to_link() {
        let page = render_to_string(|r| {
            switch(
                r,
                ToggleProps::new("s", "Sound", Model::new(Signal::new(true))),
            )
        });
        assert!(!page.html.contains("aria-describedby"), "{}", page.html);
        assert!(!page.html.contains("penoos-help"), "{}", page.html);
        assert!(page.html.contains("aria-checked=\"true\""), "{}", page.html);
    }
}
