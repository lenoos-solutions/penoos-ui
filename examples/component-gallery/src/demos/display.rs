//! Demos for display components: avatar, badge, kbd, marquee.

use penoos_ui_components::{
    AvatarProps, AvatarSize, AvatarStatus, BadgeVariant, MarqueeDirection, MarqueeProps, avatar,
    avatar_group, badge, badge_count, badge_removable, badge_with_icon, kbd_keys, marquee,
};
use penoos_ui_view::{Renderer, Shared};

use super::{group, text_slot, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "avatar" => group(
            r,
            vec![
                variant(
                    r,
                    "Initials, with a status",
                    avatar(
                        r,
                        AvatarProps::new("Ada Lovelace").status(AvatarStatus::Online),
                    ),
                ),
                variant(
                    r,
                    "Sizes",
                    group(
                        r,
                        vec![
                            avatar(r, AvatarProps::new("Grace Hopper").size(AvatarSize::Sm)),
                            avatar(r, AvatarProps::new("Alan Turing").size(AvatarSize::Md)),
                            avatar(
                                r,
                                AvatarProps::new("Edsger Dijkstra")
                                    .size(AvatarSize::Lg)
                                    .status(AvatarStatus::Busy),
                            ),
                            avatar(
                                r,
                                AvatarProps::new("Barbara Liskov")
                                    .size(AvatarSize::Xl)
                                    .status(AvatarStatus::Away),
                            ),
                        ],
                    ),
                ),
                variant(
                    r,
                    "Group, with an overflow count",
                    avatar_group(
                        r,
                        vec![
                            AvatarProps::new("Ada Lovelace"),
                            AvatarProps::new("Alan Turing"),
                            AvatarProps::new("Grace Hopper"),
                            AvatarProps::new("Margaret Hamilton"),
                        ],
                        3,
                    ),
                ),
            ],
        ),
        "badge" => group(
            r,
            vec![
                variant(
                    r,
                    "Variants",
                    group(
                        r,
                        vec![
                            badge(r, "Default", BadgeVariant::Default),
                            badge(r, "Accent", BadgeVariant::Accent),
                            badge(r, "Danger", BadgeVariant::Danger),
                        ],
                    ),
                ),
                variant(r, "Count, capped", badge_count(r, 128, 99)),
                variant(
                    r,
                    "With an icon",
                    badge_with_icon(r, &text_slot("*"), "New", BadgeVariant::Accent),
                ),
                variant(
                    r,
                    "Removable",
                    badge_removable(r, "Beta", BadgeVariant::Default, || {}),
                ),
            ],
        ),
        "kbd" => group(
            r,
            vec![
                variant(r, "A shortcut", kbd_keys(r, &["Ctrl", "K"])),
                variant(r, "Three keys", kbd_keys(r, &["Ctrl", "Shift", "P"])),
            ],
        ),
        "marquee" => group(
            r,
            vec![
                variant(
                    r,
                    "Forward",
                    marquee(
                        r,
                        MarqueeProps::new(text_slot("New release: 0.1.47 is out")).speed(12.0),
                    ),
                ),
                variant(
                    r,
                    "Reverse, three repeats",
                    marquee(
                        r,
                        MarqueeProps::new(text_slot("Scheduled maintenance tonight"))
                            .direction(MarqueeDirection::Reverse)
                            .repeats(3),
                    ),
                ),
            ],
        ),
        _ => return None,
    };
    Some(node)
}
