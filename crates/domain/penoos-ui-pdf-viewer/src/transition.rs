//! Transitions for slide and card modes, easing, and the reduced-motion crossfade.
//!
//! Each function takes a progress in 0..=1 (values outside are clamped) and returns offsets in the
//! same units as `width`. The caller applies easing with [`Transition::ease`] before it asks for
//! offsets, so these functions stay linear.

use crate::flip::FlipDirection;

/// How a transition's progress is shaped over time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    /// Constant speed.
    Linear,
    /// Slow at both ends, cubic.
    EaseInOut,
    /// Fast at the start and slow at the end, cubic.
    EaseOutCubic,
}

/// A timed transition. The progress of an animation is `ease(elapsed / duration)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    /// Length in milliseconds. 0 means the transition completes at once.
    pub duration_ms: f64,
    /// The easing curve.
    pub easing: Easing,
}

impl Transition {
    /// The transition for `prefers-reduced-motion`: no duration, so it completes at once.
    pub fn reduced() -> Self {
        Self {
            duration_ms: 0.0,
            easing: Easing::Linear,
        }
    }

    /// Applies the easing curve to `t` in 0..=1. Both ends map to themselves.
    pub fn ease(&self, t: f64) -> f64 {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        match self.easing {
            Easing::Linear => t,
            Easing::EaseInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Easing::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
        }
    }

    /// The eased progress after `elapsed_ms`. A zero duration (or a non-finite one) is complete.
    pub fn progress_at(&self, elapsed_ms: f64) -> f64 {
        if !(self.duration_ms.is_finite() && self.duration_ms > 0.0) {
            return 1.0;
        }
        self.ease(elapsed_ms / self.duration_ms)
    }
}

/// Slide mode: the outgoing and incoming page offsets at `progress`, for a turn of `direction`.
///
/// The outgoing page moves from 0 to `-width` when forward (`+width` when backward). The incoming
/// page moves from the opposite side to 0. At 0.5 the two are half a width apart.
pub fn slide_offsets(progress: f64, direction: FlipDirection, width: f64) -> (f64, f64) {
    let p = clamp_unit(progress);
    let sign = direction_sign(direction);
    (-sign * p * width, sign * (1.0 - p) * width)
}

/// The pose of a card-stack turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardPose {
    /// Offset of the outgoing card.
    pub outgoing_x: f64,
    /// Offset of the incoming card.
    pub incoming_x: f64,
    /// Scale of the incoming card. It starts behind the stack at 0.9 and reaches 1.
    pub incoming_scale: f64,
}

/// The fraction of the page width that the incoming card is offset by at the start of a turn.
const CARD_STACK_OFFSET: f64 = 0.05;
/// The scale of the incoming card at the start of a turn, behind the outgoing one.
const CARD_STACK_SCALE: f64 = 0.9;

/// Card mode: the incoming card rises from behind the stack, scaled and offset, while the outgoing
/// card slides away.
pub fn card_offsets(progress: f64, direction: FlipDirection, width: f64) -> CardPose {
    let p = clamp_unit(progress);
    let sign = direction_sign(direction);
    CardPose {
        outgoing_x: -sign * p * width,
        incoming_x: sign * (1.0 - p) * CARD_STACK_OFFSET * width,
        incoming_scale: CARD_STACK_SCALE + (1.0 - CARD_STACK_SCALE) * p,
    }
}

/// The reduced-motion crossfade: the outgoing and incoming opacities at `progress`. They sum to 1.
pub fn crossfade(progress: f64) -> (f64, f64) {
    let p = clamp_unit(progress);
    (1.0 - p, p)
}

fn direction_sign(direction: FlipDirection) -> f64 {
    match direction {
        FlipDirection::Forward => 1.0,
        FlipDirection::Backward => -1.0,
    }
}

/// Clamps to 0..=1. Not-a-number reads as 0.
fn clamp_unit(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EASINGS: [Easing; 3] = [Easing::Linear, Easing::EaseInOut, Easing::EaseOutCubic];

    #[test]
    fn every_easing_fixes_both_endpoints() {
        for easing in EASINGS {
            let t = Transition {
                duration_ms: 300.0,
                easing,
            };
            assert_eq!(t.ease(0.0), 0.0, "{easing:?}");
            assert!((t.ease(1.0) - 1.0).abs() < 1e-12, "{easing:?}");
            assert_eq!(t.ease(-1.0), 0.0);
            assert!((t.ease(2.0) - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn ease_out_is_ahead_of_linear_and_ease_in_out_is_centred() {
        let out = Transition {
            duration_ms: 1.0,
            easing: Easing::EaseOutCubic,
        };
        assert!(out.ease(0.5) > 0.5);
        let in_out = Transition {
            duration_ms: 1.0,
            easing: Easing::EaseInOut,
        };
        assert!((in_out.ease(0.5) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn reduced_motion_transition_completes_immediately() {
        let reduced = Transition::reduced();
        assert_eq!(reduced.progress_at(0.0), 1.0);
        assert_eq!(reduced.progress_at(10.0), 1.0);
        let timed = Transition {
            duration_ms: 200.0,
            easing: Easing::Linear,
        };
        assert_eq!(timed.progress_at(100.0), 0.5);
        assert_eq!(timed.progress_at(500.0), 1.0);
    }

    #[test]
    fn slide_offsets_at_start_middle_and_end() {
        use FlipDirection::{Backward, Forward};
        assert_eq!(slide_offsets(0.0, Forward, 100.0), (0.0, 100.0));
        assert_eq!(slide_offsets(0.5, Forward, 100.0), (-50.0, 50.0));
        assert_eq!(slide_offsets(1.0, Forward, 100.0), (-100.0, 0.0));
        assert_eq!(slide_offsets(1.0, Backward, 100.0), (100.0, 0.0));
        assert_eq!(
            slide_offsets(2.0, Forward, 100.0),
            slide_offsets(1.0, Forward, 100.0)
        );
    }

    #[test]
    fn card_offsets_stack_the_incoming_card_behind_then_bring_it_forward() {
        let start = card_offsets(0.0, FlipDirection::Forward, 100.0);
        assert_eq!(start.outgoing_x, 0.0);
        assert!((start.incoming_x - 5.0).abs() < 1e-12);
        assert!((start.incoming_scale - 0.9).abs() < 1e-12);

        let middle = card_offsets(0.5, FlipDirection::Forward, 100.0);
        assert!((middle.incoming_scale - 0.95).abs() < 1e-12);

        let end = card_offsets(1.0, FlipDirection::Forward, 100.0);
        assert_eq!(end.outgoing_x, -100.0);
        assert_eq!(end.incoming_x, 0.0);
        assert!((end.incoming_scale - 1.0).abs() < 1e-12);
    }

    #[test]
    fn crossfade_opacities_sum_to_one() {
        assert_eq!(crossfade(0.0), (1.0, 0.0));
        assert_eq!(crossfade(0.25), (0.75, 0.25));
        assert_eq!(crossfade(1.0), (0.0, 1.0));
    }
}
