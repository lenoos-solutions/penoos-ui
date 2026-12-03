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
//! | `indeterminate` | none | Checkbox only. A `Signal<bool>` for the mixed state, shown as `aria-checked="mixed"`. |
//! | `confirm` | none | A message and an `on_confirm` callback. A click shows Confirm and Cancel, and the change happens only on Confirm. |
//! | `saving` | none | A `Signal<bool>`. A polite status shows "Saving…" while true and "Saved" after it. |
//! | `saved_after_timers` | none | Hides "Saved" after two seconds through the `Timers` port. Without it, "Saved" stays until the next change. |
//!
//! Role: `checkbox` for [`checkbox`], `switch` for [`switch`]. [`checkbox_group`] puts several
//! checkboxes under one legend in a `fieldset`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use penoos_ui_platform::Timers;
use penoos_ui_reactive::{Signal, effect, untrack};
use penoos_ui_view::{
    Model, Prop, Renderer, Shared, add_listener, append_child, create_text, set_attribute,
    set_class, set_text,
};

use crate::util::{Dismiss, bind, bind_attr, dismiss_after, el, html_bool, text_in};

/// How long "Saved" stays on screen when a timer port is given.
const SAVED_FOR: Duration = Duration::from_secs(2);

/// The props shared by [`checkbox`] and [`switch`].
pub struct ToggleProps {
    id: String,
    label: String,
    checked: Model<bool>,
    disabled: Option<Prop<bool>>,
    description: Option<String>,
    indeterminate: Option<Prop<bool>>,
    confirm: Option<(String, Rc<dyn Fn()>)>,
    saving: Option<Prop<bool>>,
    timers: Option<Rc<dyn Timers>>,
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
            indeterminate: None,
            confirm: None,
            saving: None,
            timers: None,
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

    /// Shows the mixed state while `indeterminate` is true. Only a checkbox shows it, since a
    /// switch has no mixed state.
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: Signal<bool>) -> Self {
        self.indeterminate = Some(Prop::new(indeterminate));
        self
    }

    /// Asks before the change: a click shows `message` with Confirm and Cancel. Only Confirm
    /// changes the state, and then calls `on_confirm`.
    #[must_use]
    pub fn confirm(mut self, message: &str, on_confirm: impl Fn() + 'static) -> Self {
        self.confirm = Some((message.to_owned(), Rc::new(on_confirm)));
        self
    }

    /// Shows a saving status while `saving` is true, and "Saved" once it turns false.
    #[must_use]
    pub fn saving(mut self, saving: Signal<bool>) -> Self {
        self.saving = Some(Prop::new(saving));
        self
    }

    /// Hides "Saved" after two seconds, through the `timers` port.
    #[must_use]
    pub fn saved_after_timers(mut self, timers: Rc<dyn Timers>) -> Self {
        self.timers = Some(timers);
        self
    }
}

/// Builds a checkbox.
pub fn checkbox<R: Renderer>(r: &Shared<R>, props: ToggleProps) -> R::Node {
    toggle(r, props, "checkbox", "penoos-checkbox")
}

/// Builds a fieldset with one legend shared by several checkboxes.
pub fn checkbox_group<R: Renderer>(r: &Shared<R>, label: &str, items: Vec<ToggleProps>) -> R::Node {
    let fieldset = el(r, "fieldset", &[("class", "penoos-checkbox-group")]);
    let legend = el(r, "legend", &[("class", "penoos-label")]);
    text_in(r, &legend, label);
    append_child(r, &fieldset, &legend);
    for item in items {
        append_child(r, &fieldset, &checkbox(r, item));
    }
    fieldset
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
        indeterminate,
        confirm,
        saving,
        timers,
    } = props;
    let (confirm_message, confirm_action) = match confirm {
        Some((message, action)) => (Some(message), Some(action)),
        None => (None, None),
    };
    let asking: Signal<bool> = Signal::new(false);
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
    // A checkbox with an indeterminate signal shows the mixed state; a switch never does.
    let mixed = move || role == "checkbox" && indeterminate.is_some_and(|p| p.get());
    bind_attr(r, &control, "aria-checked", move || {
        Some(
            if mixed() {
                "mixed"
            } else if checked.get() {
                "true"
            } else {
                "false"
            }
            .to_owned(),
        )
    });
    bind(r, &control, move |r, node| {
        set_class(r, node, "is-indeterminate", mixed());
    });
    bind_attr(r, &control, "disabled", move || html_bool(is_disabled()));
    let confirming = confirm_action.is_some();
    add_listener(
        r,
        &control,
        "click",
        Box::new(move || {
            if untrack(is_disabled) {
                return;
            }
            if confirming {
                asking.set(!untrack(|| asking.get()));
            } else {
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

    if let (Some(message), Some(action)) = (&confirm_message, confirm_action) {
        let panel = el(r, "div", &[("class", "penoos-toggle__confirm")]);
        bind_attr(r, &panel, "hidden", move || html_bool(!asking.get()));
        let text = el(r, "p", &[("class", "penoos-help")]);
        text_in(r, &text, message);
        append_child(r, &panel, &text);

        let yes = el(
            r,
            "button",
            &[("type", "button"), ("class", "penoos-toggle__confirm-yes")],
        );
        text_in(r, &yes, "Confirm");
        add_listener(
            r,
            &yes,
            "click",
            Box::new(move || {
                if untrack(is_disabled) {
                    return;
                }
                asking.set(false);
                checked.set(!checked.get());
                (*action)();
            }),
        );
        append_child(r, &panel, &yes);

        let no = el(
            r,
            "button",
            &[("type", "button"), ("class", "penoos-toggle__confirm-no")],
        );
        text_in(r, &no, "Cancel");
        add_listener(r, &no, "click", Box::new(move || asking.set(false)));
        append_child(r, &panel, &no);
        append_child(r, &wrapper, &panel);
    }

    if let Some(saving) = saving {
        let status = el(
            r,
            "p",
            &[
                ("class", "penoos-help penoos-toggle__status"),
                ("aria-live", "polite"),
            ],
        );
        let text = create_text(r, "");
        append_child(r, &status, &text);
        let saved: Signal<bool> = Signal::new(false);
        let was_saving = Cell::new(false);
        effect(move || {
            let now = saving.get();
            if now {
                saved.set(false);
            } else if was_saving.get() {
                saved.set(true);
            }
            was_saving.set(now);
        });
        if let Some(timers) = timers {
            let hide: Dismiss = Rc::new(RefCell::new(Box::new(move || saved.set(false))));
            dismiss_after(timers, SAVED_FOR, Some(Prop::new(saved)), hide);
        }
        bind(r, &text, move |r, node| {
            let message = if saving.get() {
                "Saving…"
            } else if saved.get() {
                "Saved"
            } else {
                ""
            };
            set_text(r, node, message);
        });
        append_child(r, &wrapper, &status);
    }
    wrapper
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_ssr::render_to_string;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Model, Mounted, mount};
    use std::rc::Rc;

    use super::{ToggleProps, checkbox, checkbox_group, switch};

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

    fn control_of(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[0]
    }

    #[test]
    fn an_indeterminate_checkbox_reports_the_mixed_state() {
        let mixed = Signal::new(true);
        let m = mount(
            move |r| {
                let props = ToggleProps::new("all", "All", Model::new(Signal::new(false)))
                    .indeterminate(mixed);
                checkbox(r, props)
            },
            RecordingRenderer::new(),
        );
        let control = control_of(&m);
        assert_eq!(
            m.renderer.borrow().attr(control, "aria-checked"),
            Some("mixed")
        );
        assert!(m.renderer.borrow().has_class(control, "is-indeterminate"));
        mixed.set(false);
        assert_eq!(
            m.renderer.borrow().attr(control, "aria-checked"),
            Some("false")
        );
    }

    #[test]
    fn a_switch_never_shows_the_mixed_state() {
        let m = mount(
            |r| {
                let props = ToggleProps::new("s", "Sound", Model::new(Signal::new(false)))
                    .indeterminate(Signal::new(true));
                switch(r, props)
            },
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(control_of(&m), "aria-checked"),
            Some("false")
        );
    }

    #[test]
    fn a_confirm_step_changes_the_setting_only_on_confirm() {
        let on = Signal::new(false);
        let confirmed = Signal::new(0);
        let m = mount(
            move |r| {
                let props = ToggleProps::new("sync", "Sync", Model::new(on))
                    .confirm("Turning this off deletes local data.", move || {
                        confirmed.set(confirmed.get() + 1)
                    });
                switch(r, props)
            },
            RecordingRenderer::new(),
        );
        let control = control_of(&m);
        let panel = m.renderer.borrow().children(m.root)[2];
        assert_eq!(m.renderer.borrow().attr(panel, "hidden"), Some(""));

        RecordingRenderer::fire(&m.renderer, control, "click");
        assert_eq!(m.renderer.borrow().attr(panel, "hidden"), None);
        assert!(!on.get(), "the click only asks");

        let cancel = m.renderer.borrow().children(panel)[2];
        RecordingRenderer::fire(&m.renderer, cancel, "click");
        assert!(!on.get());
        assert_eq!(m.renderer.borrow().attr(panel, "hidden"), Some(""));

        RecordingRenderer::fire(&m.renderer, control, "click");
        let confirm = m.renderer.borrow().children(panel)[1];
        RecordingRenderer::fire(&m.renderer, confirm, "click");
        assert!(on.get());
        assert_eq!(confirmed.get(), 1);
        assert_eq!(m.renderer.borrow().attr(panel, "hidden"), Some(""));
    }

    #[test]
    fn saving_shows_a_status_and_saved_fades_after_the_timer_port_runs() {
        use penoos_ui_platform::fake::FakeTimers;
        use std::time::Duration;

        let saving = Signal::new(false);
        let timers = Rc::new(FakeTimers::new());
        let clock = Rc::clone(&timers);
        let m = mount(
            move |r| {
                let props = ToggleProps::new("auto", "Autosave", Model::new(Signal::new(true)))
                    .saving(saving)
                    .saved_after_timers(clock);
                switch(r, props)
            },
            RecordingRenderer::new(),
        );
        let status = m.renderer.borrow().children(m.root)[2];
        let said = |m: &Mounted<RecordingRenderer>| {
            let r = m.renderer.borrow();
            r.children(status)
                .first()
                .and_then(|n| r.text(*n))
                .unwrap_or_default()
                .to_owned()
        };
        assert_eq!(said(&m), "");
        saving.set(true);
        assert_eq!(said(&m), "Saving…");
        saving.set(false);
        assert_eq!(said(&m), "Saved");
        timers.advance(Duration::from_secs(2));
        assert_eq!(said(&m), "");
    }

    #[test]
    fn a_checkbox_group_shares_one_legend_across_its_checkboxes() {
        let m = mount(
            |r| {
                let items = vec![
                    ToggleProps::new("mail", "Email", Model::new(Signal::new(true))),
                    ToggleProps::new("sms", "SMS", Model::new(Signal::new(false))),
                ];
                checkbox_group(r, "Notify me by", items)
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.tag(m.root), Some("fieldset"));
        let legend = r.children(m.root)[0];
        assert_eq!(r.tag(legend), Some("legend"));
        assert_eq!(r.text(r.children(legend)[0]), Some("Notify me by"));
        assert_eq!(r.children(m.root).len(), 3, "legend and two checkboxes");
    }
}
