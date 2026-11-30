//! Progress: a determinate or indeterminate progress bar.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The accessible name. |
//! | `value` | none | A reactive `Signal<f64>` from 0 to `max`. `None` means indeterminate. |
//! | `max` | `100` | Must be finite and above zero; otherwise `100` is used. |
//!
//! Accessibility: `role="progressbar"` with `aria-valuenow` (omitted when indeterminate). Out of
//! range values are clamped, so the bar never overflows its track.

use penoos_reactive::Signal;
use penoos_view::{append_child, set_attribute, set_class, set_style, Prop, Renderer, Shared};

use crate::util::{bind, bind_attr, el};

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
        set_class(r, node, "is-indeterminate", current().is_none());
    });
    node
}

#[cfg(test)]
mod tests {
    use penoos_ssr::render_to_string;

    use super::progress;

    #[test]
    fn a_zero_negative_or_infinite_max_falls_back_to_one_hundred() {
        for max in [0.0, -5.0, f64::INFINITY] {
            let page = render_to_string(|r| progress(r, "Upload", None, max));
            assert!(
                page.html.contains("aria-valuemax=\"100\""),
                "{max}: {}",
                page.html
            );
        }
    }
}
