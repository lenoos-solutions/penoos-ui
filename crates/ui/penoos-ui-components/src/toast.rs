//! A live-region toast notification.

use penoos_view::{Renderer, Shared};

use crate::util::{el, text_in};

/// Toast tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastTone {
    /// Informational.
    Info,
    /// Success.
    Success,
    /// Warning.
    Warning,
    /// Dangerous action or error.
    Danger,
}

/// Builds a toast.
pub fn toast<R: Renderer>(r: &Shared<R>, tone: ToastTone, text: &str) -> R::Node {
    let role = if matches!(tone, ToastTone::Danger | ToastTone::Warning) {
        "alert"
    } else {
        "status"
    };
    let tone_class = match tone {
        ToastTone::Info => "penoos-toast--info",
        ToastTone::Success => "penoos-toast--success",
        ToastTone::Warning => "penoos-toast--warning",
        ToastTone::Danger => "penoos-toast--danger",
    };
    let class = format!("penoos-toast {tone_class}");
    let node = el(r, "div", &[("role", role), ("class", &class)]);
    text_in(r, &node, text);
    node
}
