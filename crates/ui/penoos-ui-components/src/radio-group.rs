//! A labelled radio group with one selected model value.

use penoos_view::{add_listener, append_child, set_attribute, Model, Renderer, Shared};

use crate::util::{el, text_in};

/// One radio option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioOption {
    pub value: String,
    pub label: String,
}

/// Radio-group props.
pub struct RadioProps {
    pub name: String,
    pub value: Model<String>,
    pub options: Vec<RadioOption>,
}

/// Builds a radio group.
pub fn radio_group<R: Renderer>(r: &Shared<R>, props: RadioProps) -> R::Node {
    let group = el(
        r,
        "div",
        &[("role", "radiogroup"), ("class", "penoos-radio-group")],
    );
    for option in props.options {
        let radio = el(
            r,
            "button",
            &[
                ("type", "button"),
                ("role", "radio"),
                ("class", "penoos-radio"),
            ],
        );
        set_attribute(
            r,
            &radio,
            "aria-checked",
            if props.value.get() == option.value {
                "true"
            } else {
                "false"
            },
        );
        text_in(r, &radio, &option.label);
        let value = props.value;
        let choice = option.value;
        add_listener(
            r,
            &radio,
            "click",
            Box::new(move || value.set(choice.clone())),
        );
        append_child(r, &group, &radio);
    }
    group
}
