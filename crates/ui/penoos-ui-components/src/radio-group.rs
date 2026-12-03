//! A labelled radio group with one selected model value.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `name` | required | The group's accessible name (`aria-label`). |
//! | `value` | required | A `Model<String>`. The option whose value matches is checked. |
//! | `options` | required | [`RadioOption`]s in display order. |
//!
//! Behavior: each option is a `button` with `role="radio"` and a reactive `aria-checked`. Only
//! the checked option (or the first one, when none is checked) is in the tab order, which is a
//! roving `tabindex`. Arrow keys step through the options and check the next one, wrapping at
//! the ends. Home and End check the first and last option. Click, Space, and Enter check the
//! option under the pointer or focus.
//!
//! Focus moves with the checked option, so the focus ring and screen readers follow the arrow keys.
//! Arrow, Home, and End keys are default-prevented, so the page does not scroll. Arrows step
//! from the checked option, so repeated presses keep moving.

use std::rc::Rc;

use penoos_ui_view::{
    KeyEvent, Model, Renderer, Shared, add_key_listener, add_listener, append_child,
};

use crate::tabs::{first_enabled, last_enabled, next_enabled};
use crate::util::{bind_attr, el, html_bool, text_in};

/// One radio option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioOption {
    pub value: String,
    pub label: String,
    /// A disabled option cannot be checked, and the arrow keys skip it.
    pub disabled: bool,
}

/// Radio-group props.
pub struct RadioProps {
    pub name: String,
    pub value: Model<String>,
    pub options: Vec<RadioOption>,
    /// A disabled group disables every option.
    pub disabled: bool,
}

/// Builds a radio group.
pub fn radio_group<R: Renderer>(r: &Shared<R>, props: RadioProps) -> R::Node {
    let RadioProps {
        name,
        value,
        options,
        disabled,
    } = props;
    let group = el(
        r,
        "div",
        &[
            ("role", "radiogroup"),
            ("class", "penoos-radio-group"),
            ("aria-label", &name),
        ],
    );
    let values: Rc<Vec<String>> = Rc::new(options.iter().map(|o| o.value.clone()).collect());
    let enabled: Rc<Vec<bool>> =
        Rc::new(options.iter().map(|o| !disabled && !o.disabled).collect());

    let radios: Rc<Vec<R::Node>> = Rc::new(
        options
            .iter()
            .map(|_| {
                el(
                    r,
                    "button",
                    &[
                        ("type", "button"),
                        ("role", "radio"),
                        ("class", "penoos-radio"),
                    ],
                )
            })
            .collect(),
    );
    for (index, option) in options.into_iter().enumerate() {
        let radio = radios[index].clone();
        text_in(r, &radio, &option.label);

        let own = option.value;
        let checked_value = own.clone();
        bind_attr(r, &radio, "aria-checked", move || {
            Some(
                if value.get() == checked_value {
                    "true"
                } else {
                    "false"
                }
                .to_owned(),
            )
        });
        let is_disabled_flag = Rc::clone(&enabled);
        bind_attr(r, &radio, "disabled", move || {
            html_bool(!is_disabled_flag[index])
        });

        let tab_values = Rc::clone(&values);
        let tab_enabled = Rc::clone(&enabled);
        bind_attr(r, &radio, "tabindex", move || {
            let stop = checked_index(&tab_values, value)
                .filter(|&i| tab_enabled[i])
                .or_else(|| first_enabled(tab_enabled.len(), |i| tab_enabled[i]));
            Some(if stop == Some(index) { "0" } else { "-1" }.to_owned())
        });

        let click_value = own.clone();
        let click_enabled = Rc::clone(&enabled);
        add_listener(
            r,
            &radio,
            "click",
            Box::new(move || {
                if click_enabled[index] {
                    value.set(click_value.clone());
                }
            }),
        );

        let key_values = Rc::clone(&values);
        let key_radios = Rc::clone(&radios);
        let key_enabled = Rc::clone(&enabled);
        let key_r = Rc::clone(r);
        add_key_listener(r, &radio, move |event: &KeyEvent| {
            if event.alt || event.ctrl || event.meta {
                return;
            }
            // Step from the checked option, not from this one, so a repeated key keeps moving.
            let base = checked_index(&key_values, value).unwrap_or(index);
            if let Some(target) =
                step_enabled(&event.key, base, key_values.len(), |i| key_enabled[i])
            {
                event.prevent_default();
                value.set(key_values[target].clone());
                penoos_ui_view::focus(&key_r, &key_radios[target]);
            }
        });
        append_child(r, &group, &radio);
    }
    group
}

/// The index of the option whose value is the model's current value.
fn checked_index(values: &[String], value: Model<String>) -> Option<usize> {
    let current = value.get();
    values.iter().position(|v| *v == current)
}

/// The option to check after `key`, or `None` when the key is not a navigation key.
pub(crate) fn step(key: &str, current: usize, len: usize) -> Option<usize> {
    step_enabled(key, current, len, |_| true)
}

/// Like [`step`], but skips options that `enabled` rejects. `None` when no other option can be
/// reached.
pub(crate) fn step_enabled(
    key: &str,
    current: usize,
    len: usize,
    enabled: impl Fn(usize) -> bool,
) -> Option<usize> {
    match key {
        "ArrowDown" | "ArrowRight" => next_enabled(current, len, true, &enabled),
        "ArrowUp" | "ArrowLeft" => next_enabled(current, len, false, &enabled),
        "Home" => first_enabled(len, &enabled),
        "End" => last_enabled(len, &enabled),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{KeyEvent, Model, mount};

    use super::{RadioOption, RadioProps, radio_group};

    fn option(value: &str, label: &str) -> RadioOption {
        RadioOption {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    fn group(value: Model<String>) -> RadioProps {
        RadioProps {
            name: "Size".into(),
            value,
            options: vec![
                option("s", "Small"),
                option("m", "Medium"),
                option("l", "Large"),
            ],
            disabled: false,
        }
    }

    fn radios(m: &penoos_ui_view::Mounted<RecordingRenderer>) -> Vec<RecordedNode> {
        m.renderer.borrow().children(m.root).to_vec()
    }

    fn checked_state(m: &penoos_ui_view::Mounted<RecordingRenderer>) -> Vec<String> {
        let r = m.renderer.borrow();
        radios(m)
            .iter()
            .map(|n| r.attr(*n, "aria-checked").unwrap().to_owned())
            .collect()
    }

    #[test]
    fn the_group_is_named_and_each_option_is_a_radio() {
        let value = Signal::new("m".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("radiogroup"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Size"));
        for radio in radios(&m) {
            assert_eq!(r.attr(radio, "role"), Some("radio"));
        }
    }

    #[test]
    fn aria_checked_follows_the_model_in_both_directions() {
        let value = Signal::new("m".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        assert_eq!(checked_state(&m), ["false", "true", "false"]);

        value.set("l".to_owned());
        assert_eq!(checked_state(&m), ["false", "false", "true"]);

        RecordingRenderer::fire(&m.renderer, radios(&m)[0], "click");
        assert_eq!(value.get(), "s");
        assert_eq!(checked_state(&m), ["true", "false", "false"]);
    }

    #[test]
    fn only_the_checked_option_is_in_the_tab_order() {
        let value = Signal::new("m".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let tab_stops = |m: &penoos_ui_view::Mounted<RecordingRenderer>| {
            let r = m.renderer.borrow();
            radios(m)
                .iter()
                .map(|n| r.attr(*n, "tabindex").unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(tab_stops(&m), ["-1", "0", "-1"]);

        value.set("l".to_owned());
        assert_eq!(tab_stops(&m), ["-1", "-1", "0"]);
    }

    #[test]
    fn with_no_checked_option_the_first_one_is_the_tab_stop() {
        let value = Signal::new(String::new());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let first = radios(&m)[0];
        assert_eq!(m.renderer.borrow().attr(first, "tabindex"), Some("0"));
        assert_eq!(checked_state(&m), ["false", "false", "false"]);
    }

    #[test]
    fn arrow_keys_check_the_next_option_and_wrap() {
        let value = Signal::new("s".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let first = radios(&m)[0];
        RecordingRenderer::fire_key(&m.renderer, first, "ArrowDown");
        assert_eq!(value.get(), "m");
        RecordingRenderer::fire_key(&m.renderer, first, "ArrowRight");
        assert_eq!(value.get(), "l");
        RecordingRenderer::fire_key(&m.renderer, first, "ArrowDown");
        assert_eq!(value.get(), "s", "the last option wraps to the first");
        RecordingRenderer::fire_key(&m.renderer, first, "ArrowUp");
        assert_eq!(value.get(), "l", "the first option wraps to the last");
        RecordingRenderer::fire_key(&m.renderer, first, "ArrowLeft");
        assert_eq!(value.get(), "m");
    }

    #[test]
    fn repeated_arrows_keep_moving_even_when_fired_on_the_same_option() {
        let value = Signal::new("s".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let first = radios(&m)[0];
        RecordingRenderer::fire_key(&m.renderer, first, "ArrowDown");
        RecordingRenderer::fire_key(&m.renderer, first, "ArrowDown");
        assert_eq!(value.get(), "l");
    }

    #[test]
    fn home_and_end_check_the_first_and_last_option() {
        let value = Signal::new("m".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let middle = radios(&m)[1];
        RecordingRenderer::fire_key(&m.renderer, middle, "End");
        assert_eq!(value.get(), "l");
        RecordingRenderer::fire_key(&m.renderer, middle, "Home");
        assert_eq!(value.get(), "s");
    }

    #[test]
    fn modified_arrows_and_other_keys_are_ignored() {
        let value = Signal::new("s".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let first = radios(&m)[0];
        let mut ctrl_arrow = KeyEvent::new("ArrowDown");
        ctrl_arrow.ctrl = true;
        RecordingRenderer::fire_key_event(&m.renderer, first, &ctrl_arrow);
        assert!(!ctrl_arrow.is_default_prevented());
        let letter = KeyEvent::new("a");
        RecordingRenderer::fire_key_event(&m.renderer, first, &letter);
        assert!(!letter.is_default_prevented());
        assert_eq!(value.get(), "s");
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    #[test]
    fn arrow_keys_move_focus_to_the_newly_checked_option() {
        let value = Signal::new("s".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let options = radios(&m);
        let event = KeyEvent::new("ArrowDown");
        RecordingRenderer::fire_key_event(&m.renderer, options[0], &event);
        assert!(event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(options[1]));

        RecordingRenderer::fire_key(&m.renderer, options[1], "ArrowUp");
        assert_eq!(m.renderer.borrow().focused(), Some(options[0]));
    }

    #[test]
    fn home_and_end_prevent_scrolling_and_focus_the_edge_options() {
        let value = Signal::new("m".to_owned());
        let m = mount(
            |r| radio_group(r, group(Model::new(value))),
            RecordingRenderer::new(),
        );
        let options = radios(&m);
        let end = KeyEvent::new("End");
        RecordingRenderer::fire_key_event(&m.renderer, options[1], &end);
        assert!(end.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(options[2]));

        let home = KeyEvent::new("Home");
        RecordingRenderer::fire_key_event(&m.renderer, options[2], &home);
        assert!(home.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(options[0]));
    }

    #[test]
    fn disabled_option_is_skipped_by_arrows_and_cannot_be_clicked() {
        let value = Signal::new("s".to_owned());
        let mut props = group(Model::new(value));
        props.options[1].disabled = true;
        let m = mount(|r| radio_group(r, props), RecordingRenderer::new());
        let options = radios(&m);
        assert_eq!(m.renderer.borrow().attr(options[1], "disabled"), Some(""));
        RecordingRenderer::fire_key(&m.renderer, options[0], "ArrowDown");
        assert_eq!(
            value.get(),
            "l",
            "the arrow skips the disabled medium option"
        );
        RecordingRenderer::fire(&m.renderer, options[1], "click");
        assert_eq!(
            value.get(),
            "l",
            "a disabled option cannot be checked by a click"
        );
    }

    #[test]
    fn disabled_group_disables_every_option_and_ignores_input() {
        let value = Signal::new("m".to_owned());
        let mut props = group(Model::new(value));
        props.disabled = true;
        let m = mount(|r| radio_group(r, props), RecordingRenderer::new());
        let options = radios(&m);
        for option in &options {
            assert_eq!(m.renderer.borrow().attr(*option, "disabled"), Some(""));
        }
        RecordingRenderer::fire(&m.renderer, options[0], "click");
        RecordingRenderer::fire_key(&m.renderer, options[1], "ArrowDown");
        assert_eq!(value.get(), "m");
    }
}
