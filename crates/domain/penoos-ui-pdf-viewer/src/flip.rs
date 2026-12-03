//! Page-flip geometry and the flip state machine.
//!
//! Everything here is pure. The viewer holds a [`FlipState`] and reports poses; a painter draws
//! them. A single page turns about its spine (x = 0), so a forward sheet starts on the right and
//! ends on the left, and a backward sheet is mirrored. A spread turns about the centre spine in the
//! same way, with one leaf of two pages.

use std::f64::consts::PI;

/// The most frames [`flip_frames`] produces, so a caller cannot ask for an unbounded list.
pub const MAX_FLIP_FRAMES: usize = 1024;

/// The direction of a page turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlipDirection {
    /// Towards the next page or spread.
    Forward,
    /// Towards the previous page or spread.
    Backward,
}

/// The face of a sheet that is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The face the sheet had at rest, the outgoing page.
    Front,
    /// The other face, the incoming page. It is mirrored on screen.
    Back,
}

/// The pose of one turning sheet at a given progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetPose {
    /// Rotation about the spine, from 0 (at rest) to pi (fully turned).
    pub angle_rad: f64,
    /// The face that is toward the viewer.
    pub visible_side: Side,
    /// Apparent width as a fraction of the page width, `|cos(angle)|`.
    pub width_scale: f64,
}

impl SheetPose {
    /// The x position of the sheet's free edge, in the same units as `page_width`, measured from
    /// the spine. Forward turns the sheet to the left and backward to the right.
    pub fn free_edge_x(&self, page_width: f64, direction: FlipDirection) -> f64 {
        let sign = match direction {
            FlipDirection::Forward => 1.0,
            FlipDirection::Backward => -1.0,
        };
        sign * page_width * self.angle_rad.cos()
    }
}

/// Which page a panel of a spread shows during the turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaf {
    /// The page before the turn.
    Outgoing,
    /// The page after the turn.
    Incoming,
}

/// The pose of a spread turn, across the centre spine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DualPose {
    /// The turning leaf.
    pub sheet: SheetPose,
    /// The free edge of the leaf from the spine, in page widths. Positive is to the right.
    pub free_edge: f64,
    /// The page under the left panel, where the leaf does not cover it.
    pub left_under: Leaf,
    /// The page under the right panel, where the leaf does not cover it.
    pub right_under: Leaf,
}

impl DualPose {
    /// The horizontal range the leaf covers, in page widths from the spine, as `(start, end)` with
    /// `start <= end`.
    pub fn covered_range(&self) -> (f64, f64) {
        (self.free_edge.min(0.0), self.free_edge.max(0.0))
    }
}

/// Clamps to 0..=1. Not-a-number is read as 0.
fn clamp_unit(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// The pose of one sheet at `progress` in 0..=1. Values outside the range are clamped.
///
/// At 0 the sheet is flat (angle 0, width 1, front). At 0.5 it is edge-on (width 0). At 1 it is
/// flat on the other side (angle pi, width 1, back).
pub fn sheet_geometry(progress: f64) -> SheetPose {
    let angle_rad = PI * clamp_unit(progress);
    SheetPose {
        angle_rad,
        visible_side: if angle_rad < PI / 2.0 {
            Side::Front
        } else {
            Side::Back
        },
        width_scale: angle_rad.cos().abs(),
    }
}

/// The pose of a spread turn at `progress`. The leaf turns about the centre spine. Forward uncovers
/// the incoming page on the right and covers the outgoing page on the left. Backward mirrors this.
pub fn dual_geometry(progress: f64, direction: FlipDirection) -> DualPose {
    let sheet = sheet_geometry(progress);
    let (sign, left_under, right_under) = match direction {
        FlipDirection::Forward => (1.0, Leaf::Outgoing, Leaf::Incoming),
        FlipDirection::Backward => (-1.0, Leaf::Incoming, Leaf::Outgoing),
    };
    DualPose {
        sheet,
        free_edge: sign * sheet.angle_rad.cos(),
        left_under,
        right_under,
    }
}

/// `steps` evenly spaced sheet poses from progress 0 to 1, both included. `steps` above
/// [`MAX_FLIP_FRAMES`] is capped there. Zero steps give nothing, and one step gives the rest pose.
pub fn flip_frames(steps: usize) -> Vec<SheetPose> {
    let steps = steps.min(MAX_FLIP_FRAMES);
    match steps {
        0 => Vec::new(),
        1 => vec![sheet_geometry(0.0)],
        n => (0..n)
            .map(|i| sheet_geometry(i as f64 / (n - 1) as f64))
            .collect(),
    }
}

/// A turn in progress: the pages it moves between, and how far it has got.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlipState {
    /// The page shown before the turn.
    pub from: usize,
    /// The page that the turn commits to.
    pub to: usize,
    /// Progress in 0..=1.
    pub progress: f64,
    /// The direction of the turn.
    pub direction: FlipDirection,
}

impl FlipState {
    /// A turn from `from` to `to` at progress 0.
    pub fn new(from: usize, to: usize, direction: FlipDirection) -> Self {
        Self {
            from,
            to,
            progress: 0.0,
            direction,
        }
    }

    /// Sets the progress, clamped to 0..=1. A not-a-number value is ignored.
    pub fn set_progress(&mut self, progress: f64) {
        if !progress.is_nan() {
            self.progress = progress.clamp(0.0, 1.0);
        }
    }

    /// Completes the turn and returns the page it commits to.
    pub fn finish(mut self) -> usize {
        self.progress = 1.0;
        self.to
    }

    /// Abandons the turn and returns the page that stays shown.
    pub fn cancel(self) -> usize {
        self.from
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_turns_from_flat_through_edge_on_to_flat_on_the_back() {
        let rest = sheet_geometry(0.0);
        assert_eq!(rest.angle_rad, 0.0);
        assert_eq!(rest.visible_side, Side::Front);
        assert!((rest.width_scale - 1.0).abs() < 1e-12);

        let edge = sheet_geometry(0.5);
        assert!((edge.angle_rad - PI / 2.0).abs() < 1e-12);
        assert!(edge.width_scale < 1e-12);

        let done = sheet_geometry(1.0);
        assert!((done.angle_rad - PI).abs() < 1e-12);
        assert_eq!(done.visible_side, Side::Back);
        assert!((done.width_scale - 1.0).abs() < 1e-12);
    }

    #[test]
    fn sheet_progress_is_clamped_and_nan_reads_as_rest() {
        assert_eq!(sheet_geometry(-3.0), sheet_geometry(0.0));
        assert_eq!(sheet_geometry(7.0), sheet_geometry(1.0));
        assert_eq!(sheet_geometry(f64::NAN), sheet_geometry(0.0));
    }

    #[test]
    fn free_edge_sweeps_across_the_spine_in_the_direction_of_the_turn() {
        let forward = |p| sheet_geometry(p).free_edge_x(100.0, FlipDirection::Forward);
        assert!((forward(0.0) - 100.0).abs() < 1e-9);
        assert!(forward(0.5).abs() < 1e-9);
        assert!((forward(1.0) + 100.0).abs() < 1e-9);
        let backward = sheet_geometry(1.0).free_edge_x(100.0, FlipDirection::Backward);
        assert!((backward - 100.0).abs() < 1e-9);
    }

    #[test]
    fn spread_turn_shows_the_outgoing_page_under_the_left_panel_when_forward() {
        let start = dual_geometry(0.0, FlipDirection::Forward);
        assert!((start.free_edge - 1.0).abs() < 1e-12);
        assert_eq!(start.left_under, Leaf::Outgoing);
        assert_eq!(start.right_under, Leaf::Incoming);
        assert_eq!(start.covered_range(), (0.0, 1.0));

        let middle = dual_geometry(0.5, FlipDirection::Forward);
        assert!(middle.free_edge.abs() < 1e-12);

        let end = dual_geometry(1.0, FlipDirection::Forward);
        assert!((end.free_edge + 1.0).abs() < 1e-12);
        assert_eq!(end.covered_range(), (-1.0, 0.0));
    }

    #[test]
    fn spread_turn_mirrors_for_backward() {
        let start = dual_geometry(0.0, FlipDirection::Backward);
        assert!((start.free_edge + 1.0).abs() < 1e-12);
        assert_eq!(start.left_under, Leaf::Incoming);
        assert_eq!(start.right_under, Leaf::Outgoing);
    }

    #[test]
    fn flip_frames_are_deterministic_and_include_both_ends() {
        assert!(flip_frames(0).is_empty());
        assert_eq!(flip_frames(1), vec![sheet_geometry(0.0)]);
        let frames = flip_frames(3);
        assert_eq!(frames, flip_frames(3));
        assert_eq!(frames[0], sheet_geometry(0.0));
        assert_eq!(frames[1], sheet_geometry(0.5));
        assert_eq!(frames[2], sheet_geometry(1.0));
        assert_eq!(flip_frames(usize::MAX).len(), MAX_FLIP_FRAMES);
    }

    #[test]
    fn flip_state_clamps_progress_and_commits_or_cancels() {
        let mut state = FlipState::new(2, 3, FlipDirection::Forward);
        state.set_progress(1.5);
        assert_eq!(state.progress, 1.0);
        state.set_progress(-0.2);
        assert_eq!(state.progress, 0.0);
        state.set_progress(f64::NAN);
        assert_eq!(state.progress, 0.0);
        assert_eq!(state.cancel(), 2);
        assert_eq!(FlipState::new(2, 3, FlipDirection::Forward).finish(), 3);
    }
}
