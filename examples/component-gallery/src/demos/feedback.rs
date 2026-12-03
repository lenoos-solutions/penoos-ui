//! Demos for feedback components: alert, empty state, progress, toast.

use penoos_ui_components::{
    AlertVariant, ButtonProps, EmptyStateProps, HeadingLevel, ProgressProps, ToastProps,
    ToastRegionProps, ToastTone, alert, alert_dismissible, button, empty_state, progress_with,
    toast, toast_region,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Renderer, Shared, Slot};

use super::{group, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "alert" => group(
            r,
            vec![
                variant(
                    r,
                    "Info",
                    alert(
                        r,
                        AlertVariant::Info,
                        "Heads up",
                        "The export takes a minute.",
                    ),
                ),
                variant(
                    r,
                    "Success",
                    alert(
                        r,
                        AlertVariant::Success,
                        "Saved",
                        "Your changes are stored.",
                    ),
                ),
                variant(
                    r,
                    "Warning",
                    alert(
                        r,
                        AlertVariant::Warning,
                        "Quota",
                        "You have used 90% of the quota.",
                    ),
                ),
                variant(
                    r,
                    "Danger, dismissible",
                    alert_dismissible(
                        r,
                        AlertVariant::Danger,
                        "Upload failed",
                        "The file is too large.",
                        || {},
                    ),
                ),
            ],
        ),
        "empty-state" => group(
            r,
            vec![variant(
                r,
                "With a heading and an action",
                empty_state(
                    r,
                    EmptyStateProps::new("No results", "Try a different search term.")
                        .heading_level(HeadingLevel::H2)
                        .action(Slot::new(|r| button(r, ButtonProps::new("Clear search")))),
                ),
            )],
        ),
        "progress" => {
            let done = Signal::new(40.0);
            let buffered = Signal::new(70.0);
            group(
                r,
                vec![
                    variant(
                        r,
                        "Determinate, with a buffer",
                        progress_with(
                            r,
                            ProgressProps::new("Upload", Some(done), 100.0).buffer(buffered),
                        ),
                    ),
                    variant(
                        r,
                        "Segmented",
                        progress_with(
                            r,
                            ProgressProps::new("Setup", Some(Signal::new(2.0)), 4.0).segments(4),
                        ),
                    ),
                    variant(
                        r,
                        "Indeterminate",
                        progress_with(r, ProgressProps::new("Syncing", None, 100.0)),
                    ),
                ],
            )
        }
        "toast" => group(
            r,
            vec![variant(
                r,
                "Tones in a region",
                toast_region(
                    r,
                    ToastRegionProps::new("Notifications"),
                    &Slot::new(|r| {
                        group(
                            r,
                            vec![
                                toast(
                                    r,
                                    ToastProps::new(ToastTone::Success, "Saved").title("Done"),
                                ),
                                toast(r, ToastProps::new(ToastTone::Danger, "Upload failed")),
                            ],
                        )
                    }),
                ),
            )],
        ),
        _ => return None,
    };
    Some(node)
}
