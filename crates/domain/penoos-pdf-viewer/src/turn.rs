//! Pointer-driven page turns: grab zones, the leaf a turn moves, progress, and the release rule.
//!
//! Nothing here reads a clock. The viewer passes the time of each pointer event, and the release
//! rule takes a velocity that the viewer computed from those times.

use std::f64::consts::PI;

use crate::book::{curl_geometry, rigid_geometry};
use crate::flip::FlipDirection;
use crate::transition::{slide_offsets, Transition};
use crate::FlipFrame;

/// Share of the page diagonal that a grab zone spans, by default.
pub const DEFAULT_GRAB_FRACTION: f64 = 0.12;
/// Largest share of the diagonal a grab zone may span. Above half, the zones cover the page.
pub const MAX_GRAB_FRACTION: f64 = 0.5;
/// Release speed toward the turn, in page widths or heights per second, that completes a turn
/// whatever its progress.
pub const FLICK_PAGE_FRACTIONS_PER_SEC: f64 = 1.0;
/// How far, in device units, a notebook pointer must move before the drag starts. It keeps a tap
/// from turning the page.
pub const DRAG_SLOP_PX: f64 = 8.0;
/// Time of the pointer history that gives the release velocity, in milliseconds.
pub const VELOCITY_WINDOW_MS: f64 = 100.0;

/// Up or down the page. It names the top and bottom corners, and the direction of a notebook drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Up the page. The top corner, or the next page in a notebook drag.
    Up,
    /// Down the page. The bottom corner, or the previous page in a notebook drag.
    Down,
}

/// An outer edge of a page: the edge away from the spine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageEdge {
    /// The left edge. A turn that starts here goes backward.
    Left,
    /// The right edge. A turn that starts here goes forward.
    Right,
}

/// Where a pointer turn starts. `Corner` is an outer corner of a page, and `Edge` is the outer edge
/// between the two corners. A corner or edge on the right-hand page turns forward, and one on the
/// left-hand page turns backward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grab {
    /// One of the two outer corners.
    Corner(Direction),
    /// The outer edge.
    Edge(PageEdge),
}

/// A page on screen, in device units. `(left, top)` is its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageRect {
    /// Left edge.
    pub left: f64,
    /// Top edge.
    pub top: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl PageRect {
    fn right(&self) -> f64 {
        self.left + self.width
    }

    fn bottom(&self) -> f64 {
        self.top + self.height
    }

    pub(crate) fn contains(&self, x: f64, y: f64) -> bool {
        (self.left..=self.right()).contains(&x) && (self.top..=self.bottom()).contains(&y)
    }
}

/// The grab the point `(x, y)` makes on the outer edge of `rect`, or `None` when the point is off
/// that edge. The corner zones are squares whose side is `fraction` of the page diagonal, and the
/// edge zone is the strip along the outer edge between them.
pub(crate) fn grab_at(
    rect: PageRect,
    outer: PageEdge,
    x: f64,
    y: f64,
    fraction: f64,
) -> Option<Grab> {
    if !(x.is_finite() && y.is_finite() && rect.contains(x, y)) {
        return None;
    }
    let zone = fraction * rect.width.hypot(rect.height);
    let on_outer_strip = match outer {
        PageEdge::Left => x - rect.left <= zone,
        PageEdge::Right => rect.right() - x <= zone,
    };
    if !on_outer_strip {
        return None;
    }
    Some(if y - rect.top <= zone {
        Grab::Corner(Direction::Up)
    } else if rect.bottom() - y <= zone {
        Grab::Corner(Direction::Down)
    } else {
        Grab::Edge(outer)
    })
}

/// The pages a turn shows. `front` and `back` are the two faces of the leaf that turns, and
/// `under_left` and `under_right` are the pages under each half of the spread, once the leaf has
/// moved off them. `None` is blank: there is no such page, or it is a divider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TurnFaces {
    /// The face at rest, the page the turn leaves.
    pub front: Option<usize>,
    /// The face the leaf shows once it has turned.
    pub back: Option<usize>,
    /// The page under the left half of the spread.
    pub under_left: Option<usize>,
    /// The page under the right half of the spread.
    pub under_right: Option<usize>,
}

/// One leaf that a pointer can turn, on screen, before a grab is chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TurnLeaf {
    pub(crate) direction: FlipDirection,
    pub(crate) outer: PageEdge,
    pub(crate) rect: PageRect,
    pub(crate) spine_x: f64,
    pub(crate) faces: TurnFaces,
    pub(crate) rigid: bool,
    pub(crate) target: usize,
}

/// A flipbook turn in progress, as the viewer reports it. The pose follows the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurnDrag {
    /// Where the turn started.
    pub grab: Grab,
    /// The direction of the turn.
    pub direction: FlipDirection,
    /// Progress in 0..=1. It follows the pointer, or the release animation.
    pub progress: f64,
    /// The page the turn commits to.
    pub target: usize,
    /// The pages the turn shows.
    pub faces: TurnFaces,
    /// The screen x of the spine.
    pub spine_x: f64,
    /// The turning page on screen.
    pub rect: PageRect,
    rigid: bool,
    anchor_y: f64,
    pointer_y: f64,
}

impl TurnDrag {
    pub(crate) fn new(grab: Grab, leaf: TurnLeaf, x: f64, y: f64) -> Self {
        let local_y = y - leaf.rect.top;
        let anchor_y = match grab {
            Grab::Corner(Direction::Up) => 0.0,
            Grab::Corner(Direction::Down) => leaf.rect.height,
            Grab::Edge(_) => local_y.clamp(0.0, leaf.rect.height),
        };
        let mut drag = Self {
            grab,
            direction: leaf.direction,
            progress: 0.0,
            target: leaf.target,
            faces: leaf.faces,
            spine_x: leaf.spine_x,
            rect: leaf.rect,
            rigid: leaf.rigid,
            anchor_y,
            pointer_y: local_y,
        };
        drag.move_to(x, y);
        drag
    }

    /// Whether the turning leaf is a rigid board, a hard cover or a divider. A soft leaf bends.
    pub fn is_rigid(&self) -> bool {
        self.rigid
    }

    /// The frame for the turn at its current progress: [`FlipFrame::Rigid`] for a board, or
    /// [`FlipFrame::Curl`] for a soft leaf.
    pub fn pose(&self) -> FlipFrame {
        if self.rigid {
            FlipFrame::Rigid(rigid_geometry(self.progress))
        } else {
            FlipFrame::Curl(curl_geometry(
                self.progress,
                self.rect.width,
                self.rect.height,
                self.anchor_y,
                self.pointer_y,
            ))
        }
    }

    pub(crate) fn move_to(&mut self, x: f64, y: f64) {
        self.progress = book_progress(self.spine_x, self.rect.width, self.direction, x);
        self.pointer_y = y - self.rect.top;
    }
}

/// A notebook drag in progress: the page slides out and the next or previous one slides in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotebookDrag {
    /// Up for the next page, down for the previous one.
    pub direction: Direction,
    /// Progress in 0..=1. It is the pointer's travel as a share of the page height.
    pub progress: f64,
    /// The page the drag commits to.
    pub target: usize,
    pub(crate) height: f64,
    start_y: f64,
}

impl NotebookDrag {
    pub(crate) fn new(direction: Direction, target: usize, height: f64, start_y: f64) -> Self {
        Self {
            direction,
            progress: 0.0,
            target,
            height,
            start_y,
        }
    }

    /// The frame for the drag at its current progress: [`FlipFrame::Notebook`] with the vertical
    /// offsets of the outgoing and incoming pages.
    pub fn pose(&self) -> FlipFrame {
        let (outgoing_y, incoming_y) =
            slide_offsets(self.progress, flip_of(self.direction), self.height);
        FlipFrame::Notebook {
            outgoing_y,
            incoming_y,
        }
    }

    pub(crate) fn move_to(&mut self, y: f64) {
        self.progress = notebook_progress(self.direction, self.start_y, y, self.height);
    }
}

/// What a pointer event did to the turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnEvent {
    /// The event is not part of a turn. Pass it on, for example to [`crate::PdfViewer::pointer`].
    NotHandled,
    /// A turn started on this event.
    Started,
    /// The turn moved with the pointer.
    Dragging,
    /// The pointer went up and the turn is settling. `completes` tells whether it will commit.
    Released {
        /// True when the turn commits to its target page.
        completes: bool,
    },
}

/// The release animation: progress runs from `from` to `to`, and the turn commits or cancels when
/// it ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Settle {
    pub(crate) from: f64,
    pub(crate) to: f64,
    pub(crate) transition: Transition,
    pub(crate) completes: bool,
}

impl Settle {
    /// The progress after `eased` of the transition, where `eased` is the eased fraction.
    pub(crate) fn value(&self, eased: f64) -> f64 {
        self.from + (self.to - self.from) * eased
    }
}

/// The progress of a book turn for a pointer at `x`. The leaf's free edge follows the pointer, so
/// progress is the leaf's angle, `acos(u) / pi`, where `u` is the pointer's distance from the
/// spine in page widths, positive on the rest side. A pointer past the rest edge is at progress 0.
pub(crate) fn book_progress(spine_x: f64, width: f64, direction: FlipDirection, x: f64) -> f64 {
    let sign = match direction {
        FlipDirection::Forward => 1.0,
        FlipDirection::Backward => -1.0,
    };
    let u = ((x - spine_x) * sign / width).clamp(-1.0, 1.0);
    u.acos() / PI
}

/// The progress of a notebook drag: the travel from `start_y` toward the turn, as a share of
/// `height`.
pub(crate) fn notebook_progress(direction: Direction, start_y: f64, y: f64, height: f64) -> f64 {
    let travel = match direction {
        Direction::Up => start_y - y,
        Direction::Down => y - start_y,
    };
    (travel / height).clamp(0.0, 1.0)
}

/// The turn direction of a notebook direction: up is forward, down is backward.
pub(crate) fn flip_of(direction: Direction) -> FlipDirection {
    match direction {
        Direction::Up => FlipDirection::Forward,
        Direction::Down => FlipDirection::Backward,
    }
}

/// The velocity toward the turn, in page fractions per second. `samples` are `(position, time)`
/// pairs on the turn's axis, oldest first, and the last sample is the release. Only samples within
/// [`VELOCITY_WINDOW_MS`] of `now` count. `sign` is `-1` for a turn that moves the position
/// negative (forward, up) and `1` otherwise. `span` is the page size on that axis.
pub(crate) fn toward_velocity(samples: &[(f64, f64)], now: f64, sign: f64, span: f64) -> f64 {
    let window_start = now - VELOCITY_WINDOW_MS;
    let Some(&(first_pos, first_time)) = samples.iter().find(|(_, t)| *t >= window_start) else {
        return 0.0;
    };
    let Some(&(last_pos, _)) = samples.last() else {
        return 0.0;
    };
    let elapsed = now - first_time;
    if elapsed <= 0.0 || span <= 0.0 {
        return 0.0;
    }
    sign * (last_pos - first_pos) / elapsed * 1000.0 / span
}

/// Whether a turn completes at release. A turn completes when its progress is past half way, or
/// when the pointer was moving toward the turn faster than [`FLICK_PAGE_FRACTIONS_PER_SEC`]. A
/// fling away from the turn cancels it, whatever the progress.
pub(crate) fn completes_turn(progress: f64, velocity: f64) -> bool {
    if velocity <= -FLICK_PAGE_FRACTIONS_PER_SEC {
        false
    } else {
        progress > 0.5 || velocity >= FLICK_PAGE_FRACTIONS_PER_SEC
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> PageRect {
        PageRect {
            left: 0.0,
            top: 0.0,
            width: 300.0,
            height: 400.0,
        }
    }

    #[test]
    fn corner_and_edge_zones_span_the_grab_fraction_of_the_diagonal() {
        let page = rect();
        let zone = 0.12 * 500.0;
        let at = |x, y| grab_at(page, PageEdge::Right, x, y, 0.12);
        assert_eq!(at(300.0, 400.0), Some(Grab::Corner(Direction::Down)));
        assert_eq!(at(300.0 - zone, 0.0), Some(Grab::Corner(Direction::Up)));
        assert_eq!(at(300.0, 200.0), Some(Grab::Edge(PageEdge::Right)));
        assert_eq!(at(300.0 - zone - 1.0, 200.0), None, "beyond the zone");
        assert_eq!(
            at(150.0, 200.0),
            None,
            "the middle of the page is not a grab"
        );
        assert_eq!(at(301.0, 200.0), None, "outside the page");
    }

    #[test]
    fn the_left_edge_grabs_only_for_a_left_outer_edge() {
        let page = rect();
        assert_eq!(
            grab_at(page, PageEdge::Left, 5.0, 200.0, 0.12),
            Some(Grab::Edge(PageEdge::Left))
        );
        assert_eq!(grab_at(page, PageEdge::Right, 5.0, 200.0, 0.12), None);
    }

    #[test]
    fn progress_follows_the_pointer_from_the_rest_edge_to_the_far_side() {
        let spine = 100.0;
        assert_eq!(
            book_progress(spine, 100.0, FlipDirection::Forward, 200.0),
            0.0
        );
        assert!((book_progress(spine, 100.0, FlipDirection::Forward, 100.0) - 0.5).abs() < 1e-12);
        assert!((book_progress(spine, 100.0, FlipDirection::Forward, 0.0) - 1.0).abs() < 1e-12);
        assert_eq!(
            book_progress(spine, 100.0, FlipDirection::Backward, 0.0),
            0.0,
            "a backward turn starts on the left edge"
        );
        assert!((book_progress(spine, 100.0, FlipDirection::Backward, 200.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn release_completes_past_half_and_cancels_below_unless_flicked() {
        assert!(completes_turn(0.6, 0.0));
        assert!(!completes_turn(0.4, 0.0));
        assert!(
            completes_turn(0.1, FLICK_PAGE_FRACTIONS_PER_SEC * 2.0),
            "a fast flick"
        );
        assert!(
            !completes_turn(0.9, -FLICK_PAGE_FRACTIONS_PER_SEC * 2.0),
            "a fling back"
        );
    }

    #[test]
    fn velocity_counts_only_samples_in_the_window_and_signs_toward_the_turn() {
        let samples = [(300.0, 0.0), (200.0, 90.0), (100.0, 100.0)];
        let forward = toward_velocity(&samples, 100.0, -1.0, 300.0);
        assert!(
            (forward - 20.0 / 3.0).abs() < 1e-9,
            "200 px left in 100 ms over a 300 px page is 20/3 widths a second"
        );
        assert!(toward_velocity(&samples, 100.0, 1.0, 300.0) < 0.0);
        assert_eq!(
            toward_velocity(&samples[..1], 500.0, -1.0, 300.0),
            0.0,
            "stale"
        );
    }

    #[test]
    fn notebook_pages_move_the_same_distance_and_tile_the_seam() {
        let drag = NotebookDrag {
            direction: Direction::Up,
            progress: 0.25,
            target: 1,
            height: 400.0,
            start_y: 300.0,
        };
        let FlipFrame::Notebook {
            outgoing_y,
            incoming_y,
        } = drag.pose()
        else {
            panic!("a notebook drag has a notebook pose");
        };
        assert_eq!(outgoing_y, -100.0, "the outgoing page moves up a quarter");
        assert_eq!(
            incoming_y, 300.0,
            "the incoming page starts one height below"
        );
        assert!(
            (incoming_y - outgoing_y - 400.0).abs() < 1e-9,
            "its top meets the outgoing page's bottom"
        );
        assert_eq!(
            notebook_progress(Direction::Down, 100.0, 200.0, 400.0),
            0.25
        );
    }
}
