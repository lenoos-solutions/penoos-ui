//! Pointer page turns on [`PdfViewer`]: the flipbook drag of Book, Dual and SingleHorizontal, and the
//! notebook drag of Notebook. The geometry lives in [`crate::turn`] and [`crate::book`].

use crate::book::PageKind;
use crate::flip::FlipDirection;
use crate::transition::Transition;
use crate::turn::{
    completes_turn, grab_at, toward_velocity, Direction, Grab, NotebookDrag, PageEdge, PageRect,
    Settle, TurnDrag, TurnEvent, TurnFaces, TurnLeaf, DRAG_SLOP_PX, MAX_GRAB_FRACTION,
    VELOCITY_WINDOW_MS,
};
use crate::{FlipEffect, FlipFrame, PageMode, PageSlot, PdfViewer, Pointer};

/// A pointer that is down, as the turn sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Contact {
    id: u32,
    x: f64,
    y: f64,
    start_y: f64,
    in_page: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum TurnShape {
    Book(TurnDrag),
    Notebook(NotebookDrag),
}

/// A turn that the viewer holds: its shape, the pointer that drives it, the recent pointer history
/// for the release velocity, and the release animation once the pointer is up.
#[derive(Clone, Debug)]
pub(crate) struct PointerTurn {
    shape: TurnShape,
    driver: Option<u32>,
    /// `(position on the turn's axis, time)`, oldest first.
    samples: Vec<(f64, f64)>,
    settle: Option<Settle>,
}

impl PointerTurn {
    fn new(shape: TurnShape, driver: Option<u32>, x: f64, y: f64, now: f64) -> Self {
        let mut turn = Self {
            shape,
            driver,
            samples: Vec::new(),
            settle: None,
        };
        turn.record(x, y, now);
        turn
    }

    fn axis(&self, x: f64, y: f64) -> f64 {
        match self.shape {
            TurnShape::Book(_) => x,
            TurnShape::Notebook(_) => y,
        }
    }

    fn record(&mut self, x: f64, y: f64, now: f64) {
        let position = self.axis(x, y);
        self.samples.retain(|(_, t)| *t >= now - VELOCITY_WINDOW_MS);
        self.samples.push((position, now));
    }

    fn move_to(&mut self, x: f64, y: f64) {
        match &mut self.shape {
            TurnShape::Book(drag) => drag.move_to(x, y),
            TurnShape::Notebook(drag) => drag.move_to(y),
        }
    }

    fn set_progress(&mut self, progress: f64) {
        match &mut self.shape {
            TurnShape::Book(drag) => drag.progress = progress,
            TurnShape::Notebook(drag) => drag.progress = progress,
        }
    }

    fn target(&self) -> usize {
        match self.shape {
            TurnShape::Book(drag) => drag.target,
            TurnShape::Notebook(drag) => drag.target,
        }
    }
}

fn rect_of(slot: &PageSlot) -> PageRect {
    PageRect {
        left: slot.left,
        top: slot.top,
        width: slot.width,
        height: slot.height,
    }
}

impl PdfViewer {
    /// Sets the kind of `page`. Returns `false` when the page is past the end of the document.
    pub fn set_page_kind(&mut self, page: usize, kind: PageKind) -> bool {
        if page >= self.doc.pages.len() {
            return false;
        }
        if kind == PageKind::Soft {
            self.page_kinds.remove(&page);
        } else {
            self.page_kinds.insert(page, kind);
        }
        true
    }

    /// The kind of `page`. Every page is [`PageKind::Soft`] until it is set.
    pub fn page_kind(&self, page: usize) -> PageKind {
        self.page_kinds.get(&page).copied().unwrap_or_default()
    }

    /// Makes the first and last pages hard covers, or soft pages. In a one-page document the back
    /// flag is the one that applies.
    pub fn set_book_covers(&mut self, front_hard: bool, back_hard: bool) {
        let kind = |hard| if hard { PageKind::Hard } else { PageKind::Soft };
        let last = self.doc.pages.len().saturating_sub(1);
        if self.doc.pages.is_empty() {
            return;
        }
        self.set_page_kind(0, kind(front_hard));
        self.set_page_kind(last, kind(back_hard));
    }

    /// Sets the share of the page diagonal that a grab zone spans. It must be above 0 and at most
    /// [`MAX_GRAB_FRACTION`]. Returns `false` and changes nothing otherwise.
    pub fn set_grab_fraction(&mut self, fraction: f64) -> bool {
        if fraction.is_finite() && fraction > 0.0 && fraction <= MAX_GRAB_FRACTION {
            self.grab_fraction = fraction;
            true
        } else {
            false
        }
    }

    /// The share of the page diagonal that a grab zone spans. [`crate::DEFAULT_GRAB_FRACTION`] by default.
    pub fn grab_fraction(&self) -> f64 {
        self.grab_fraction
    }

    /// Starts a flipbook turn when `(x, y)` is in the grab zone `grab` of a page. The zones are on
    /// the outer edges of the pages in the layout: a corner or edge of the right-hand page turns
    /// forward, and one of the left-hand page turns backward.
    ///
    /// The turn needs [`FlipEffect::Book`] and a Book, Dual or SingleHorizontal layout. It does not
    /// start while another turn is in progress, or when the page has no neighbour that way.
    pub fn begin_drag(&mut self, grab: Grab, x: f64, y: f64, now_ms: f64) -> Option<TurnDrag> {
        if self.turn.is_some()
            || self.flip_state.is_some()
            || !(x.is_finite() && y.is_finite() && now_ms.is_finite())
        {
            return None;
        }
        let fraction = self.grab_fraction();
        let leaf = self
            .book_leaves()
            .into_iter()
            .find(|leaf| grab_at(leaf.rect, leaf.outer, x, y, fraction) == Some(grab))?;
        let drag = TurnDrag::new(grab, leaf, x, y);
        self.turn = Some(PointerTurn::new(TurnShape::Book(drag), None, x, y, now_ms));
        Some(drag)
    }

    /// Moves the turn in progress to the pointer at `(x, y)` at `now_ms`. Returns `false` when no
    /// turn is being dragged, which includes a turn that is settling after its release.
    pub fn update_drag(&mut self, x: f64, y: f64, now_ms: f64) -> bool {
        if !(x.is_finite() && y.is_finite() && now_ms.is_finite()) {
            return false;
        }
        let Some(turn) = self.turn.as_mut() else {
            return false;
        };
        if turn.settle.is_some() {
            return false;
        }
        turn.record(x, y, now_ms);
        turn.move_to(x, y);
        true
    }

    /// Releases the turn at `(x, y)` at `now_ms`. The turn completes when its progress is past half
    /// way, or the pointer was moving toward the turn faster than the flick speed. It cancels
    /// otherwise, and a fling away from the turn always cancels.
    ///
    /// The release starts an animation with the viewer's [`PdfViewer::transition`]. Call
    /// [`PdfViewer::advance_turn`] with the elapsed time to run it. With reduced motion the turn
    /// ends at once. Returns the outcome, or `None` when no turn is being dragged.
    pub fn release(&mut self, x: f64, y: f64, now_ms: f64) -> Option<bool> {
        if self.turn.as_ref()?.settle.is_some() {
            return None;
        }
        self.update_drag(x, y, now_ms);
        let transition = if self.reduced_motion {
            Transition::reduced()
        } else {
            self.transition
        };
        let turn = self.turn.as_mut()?;
        let (progress, span, sign) = match turn.shape {
            TurnShape::Book(drag) => (
                drag.progress,
                drag.rect.width,
                if drag.direction == FlipDirection::Forward {
                    -1.0
                } else {
                    1.0
                },
            ),
            TurnShape::Notebook(drag) => (
                drag.progress,
                drag.height,
                if drag.direction == Direction::Up {
                    -1.0
                } else {
                    1.0
                },
            ),
        };
        let velocity = toward_velocity(&turn.samples, now_ms, sign, span);
        let completes = completes_turn(progress, velocity);
        let settle = Settle {
            from: progress,
            to: if completes { 1.0 } else { 0.0 },
            transition,
            completes,
        };
        if transition.progress_at(0.0) >= 1.0 {
            self.finish_turn(completes);
        } else {
            turn.settle = Some(settle);
        }
        Some(completes)
    }

    /// Runs the release animation to `elapsed_ms` after the release. Returns `true` when the
    /// animation ended, and the turn then committed or cancelled. Returns `false` while it runs,
    /// and when no turn is settling.
    pub fn advance_turn(&mut self, elapsed_ms: f64) -> bool {
        let elapsed = if elapsed_ms.is_finite() {
            elapsed_ms.max(0.0)
        } else {
            0.0
        };
        let Some(settle) = self.turn.as_ref().and_then(|turn| turn.settle) else {
            return false;
        };
        let eased = settle.transition.progress_at(elapsed);
        if eased >= 1.0 {
            self.finish_turn(settle.completes);
            return true;
        }
        if let Some(turn) = self.turn.as_mut() {
            turn.set_progress(settle.value(eased));
        }
        false
    }

    /// The flipbook turn in progress, or `None`.
    pub fn turn_drag(&self) -> Option<TurnDrag> {
        match self.turn.as_ref()?.shape {
            TurnShape::Book(drag) => Some(drag),
            TurnShape::Notebook(_) => None,
        }
    }

    /// The notebook drag in progress, or `None`.
    pub fn notebook_drag(&self) -> Option<NotebookDrag> {
        match self.turn.as_ref()?.shape {
            TurnShape::Notebook(drag) => Some(drag),
            TurnShape::Book(_) => None,
        }
    }

    /// Feeds a pointer event to the page turn and returns what it did.
    ///
    /// Call this before [`PdfViewer::pointer`] for every event. A down in a grab zone starts a
    /// flipbook turn, and the event is [`TurnEvent::Started`]. In Notebook mode a down on the page
    /// is [`TurnEvent::NotHandled`], and a vertical move past the drag slop starts the notebook
    /// drag. Moves update the turn and the release ends it. Any other event is
    /// [`TurnEvent::NotHandled`], and the caller passes it to `pointer`.
    ///
    /// A second pointer ends a turn in progress, and both events are passed to `pointer` so that a
    /// pinch or pan takes over. The turn cancels without animating.
    pub fn turn_pointer(&mut self, event: Pointer, now_ms: f64) -> TurnEvent {
        if !now_ms.is_finite() {
            return TurnEvent::NotHandled;
        }
        match event {
            Pointer::Down { id, x, y } => self.turn_down(id, x, y, now_ms),
            Pointer::Move { id, x, y } => self.turn_move(id, x, y, now_ms),
            Pointer::Up { id } => self.turn_up(id, now_ms),
        }
    }

    /// The frame of the pointer turn in progress, for [`PdfViewer::flip_frame`].
    pub(crate) fn pointer_turn_frame(&self) -> Option<FlipFrame> {
        match self.turn.as_ref()?.shape {
            TurnShape::Book(drag) => Some(drag.pose()),
            TurnShape::Notebook(drag) => Some(drag.pose()),
        }
    }

    fn turn_down(&mut self, id: u32, x: f64, y: f64, now: f64) -> TurnEvent {
        if !(x.is_finite() && y.is_finite()) || self.contacts.iter().any(|c| c.id == id) {
            return TurnEvent::NotHandled;
        }
        let second = !self.contacts.is_empty();
        if second {
            self.abandon_drag(now);
        }
        let in_page = self.notebook_enabled() && self.in_current_page(x, y);
        self.contacts.push(Contact {
            id,
            x,
            y,
            start_y: y,
            in_page,
        });
        if second || self.turn.is_some() || self.notebook_enabled() {
            return TurnEvent::NotHandled;
        }
        let grab = self
            .book_leaves()
            .iter()
            .find_map(|leaf| grab_at(leaf.rect, leaf.outer, x, y, self.grab_fraction()));
        match grab {
            Some(grab) if self.begin_drag(grab, x, y, now).is_some() => {
                if let Some(turn) = self.turn.as_mut() {
                    turn.driver = Some(id);
                }
                TurnEvent::Started
            }
            _ => TurnEvent::NotHandled,
        }
    }

    fn turn_move(&mut self, id: u32, x: f64, y: f64, now: f64) -> TurnEvent {
        let Some(index) = self.contacts.iter().position(|c| c.id == id) else {
            return TurnEvent::NotHandled;
        };
        self.contacts[index].x = x;
        self.contacts[index].y = y;
        if self.contacts.len() != 1 {
            return TurnEvent::NotHandled;
        }
        if self.turn.is_some() {
            return if self.update_drag(x, y, now) {
                TurnEvent::Dragging
            } else {
                TurnEvent::NotHandled
            };
        }
        let contact = self.contacts[index];
        let travel = y - contact.start_y;
        if !self.notebook_enabled() || !contact.in_page || travel.abs() <= DRAG_SLOP_PX {
            return TurnEvent::NotHandled;
        }
        let direction = if travel < 0.0 {
            Direction::Up
        } else {
            Direction::Down
        };
        let Some(target) = self.notebook_target(direction) else {
            return TurnEvent::NotHandled;
        };
        let Some(height) = self.layout().first().map(|slot| slot.height) else {
            return TurnEvent::NotHandled;
        };
        let mut drag = NotebookDrag::new(direction, target, height, contact.start_y);
        drag.move_to(y);
        self.turn = Some(PointerTurn::new(
            TurnShape::Notebook(drag),
            Some(id),
            x,
            y,
            now,
        ));
        TurnEvent::Started
    }

    fn turn_up(&mut self, id: u32, now: f64) -> TurnEvent {
        let Some(index) = self.contacts.iter().position(|c| c.id == id) else {
            return TurnEvent::NotHandled;
        };
        let contact = self.contacts.remove(index);
        let driven = self
            .turn
            .as_ref()
            .is_some_and(|turn| turn.driver == Some(id) && turn.settle.is_none());
        if !driven {
            return TurnEvent::NotHandled;
        }
        match self.release(contact.x, contact.y, now) {
            Some(completes) => TurnEvent::Released { completes },
            None => TurnEvent::NotHandled,
        }
    }

    /// Cancels a drag because a second pointer arrived. The first pointer goes back to the
    /// gesture recognizer where it was last seen, so a pinch can start from it.
    fn abandon_drag(&mut self, now: f64) {
        let Some(turn) = self.turn.as_ref() else {
            return;
        };
        if turn.settle.is_some() {
            return;
        }
        let driver = turn.driver;
        self.turn = None;
        let Some(id) = driver else {
            return;
        };
        if let Some(contact) = self.contacts.iter().find(|c| c.id == id).copied() {
            self.gestures.handle(
                Pointer::Down {
                    id,
                    x: contact.x,
                    y: contact.y,
                },
                now,
            );
        }
    }

    fn finish_turn(&mut self, completes: bool) {
        let Some(turn) = self.turn.take() else {
            return;
        };
        if completes {
            self.go(turn.target());
        }
    }

    fn book_turns_enabled(&self) -> bool {
        self.flip == FlipEffect::Book
            && matches!(
                self.mode,
                PageMode::Book | PageMode::Dual | PageMode::SingleHorizontal
            )
    }

    fn notebook_enabled(&self) -> bool {
        self.mode == PageMode::Notebook
    }

    fn in_current_page(&self, x: f64, y: f64) -> bool {
        self.layout()
            .first()
            .is_some_and(|slot| rect_of(slot).contains(x, y))
    }

    fn notebook_target(&self, direction: Direction) -> Option<usize> {
        let last = self.doc.pages.len().checked_sub(1)?;
        match direction {
            Direction::Up if self.current < last => Some(self.current + 1),
            Direction::Down if self.current > 0 => Some(self.current - 1),
            _ => None,
        }
    }

    /// The leaves a flipbook turn can move on the current layout, forward and backward.
    fn book_leaves(&self) -> Vec<TurnLeaf> {
        if !self.book_turns_enabled() {
            return Vec::new();
        }
        let slots = self.layout();
        let slot_of = |page: usize| slots.iter().find(|slot| slot.index == page).copied();
        let pages = self.doc.pages.len();
        let mut leaves = Vec::new();
        if self.mode == PageMode::SingleHorizontal {
            let Some(slot) = slot_of(self.current) else {
                return leaves;
            };
            if self.current + 1 < pages {
                let next = self.current + 1;
                let raw = TurnFaces {
                    front: Some(self.current),
                    back: Some(next),
                    under_left: None,
                    under_right: Some(next),
                };
                leaves.push(self.make_leaf(&slot, FlipDirection::Forward, raw, next));
            }
            if self.current > 0 {
                let prev = self.current - 1;
                let raw = TurnFaces {
                    front: Some(self.current),
                    back: Some(prev),
                    under_left: Some(prev),
                    under_right: None,
                };
                leaves.push(self.make_leaf(&slot, FlipDirection::Backward, raw, prev));
            }
            return leaves;
        }

        let spreads = self.spreads();
        let Some(k) = spreads.iter().position(|s| s.contains(&self.current)) else {
            return leaves;
        };
        let (left, right) = self.spread_pages(&spreads[k]);
        if let (Some(front), Some(next)) = (right, spreads.get(k + 1)) {
            let (next_left, next_right) = self.spread_pages(next);
            if let Some(slot) = slot_of(front) {
                let raw = TurnFaces {
                    front: Some(front),
                    back: next_left,
                    under_left: left,
                    under_right: next_right,
                };
                leaves.push(self.make_leaf(&slot, FlipDirection::Forward, raw, next[0]));
            }
        }
        if let (Some(front), Some(prev)) = (left, k.checked_sub(1).map(|j| &spreads[j])) {
            if let Some(slot) = slot_of(front) {
                let (prev_left, prev_right) = self.spread_pages(prev);
                let raw = TurnFaces {
                    front: Some(front),
                    back: prev_right,
                    under_left: prev_left,
                    under_right: right,
                };
                leaves.push(self.make_leaf(&slot, FlipDirection::Backward, raw, prev[0]));
            }
        }
        leaves
    }

    /// The left and right page of a spread. A lone cover in Book sits on the right.
    fn spread_pages(&self, spread: &[usize]) -> (Option<usize>, Option<usize>) {
        match spread {
            [a, b] => (Some(*a), Some(*b)),
            [a] if self.mode == PageMode::Book && *a == 0 => (None, Some(0)),
            [a] => (Some(*a), None),
            _ => (None, None),
        }
    }

    /// A leaf with its spine and kind. A leaf is rigid when either of its faces is a hard cover or
    /// a divider. A divider face shows no content.
    fn make_leaf(
        &self,
        slot: &PageSlot,
        direction: FlipDirection,
        raw: TurnFaces,
        target: usize,
    ) -> TurnLeaf {
        let rect = rect_of(slot);
        let (outer, spine_x) = match direction {
            FlipDirection::Forward => (PageEdge::Right, rect.left),
            FlipDirection::Backward => (PageEdge::Left, rect.left + rect.width),
        };
        let rigid = [raw.front, raw.back]
            .into_iter()
            .flatten()
            .any(|page| self.page_kind(page) != PageKind::Soft);
        TurnLeaf {
            direction,
            outer,
            rect,
            spine_x,
            faces: TurnFaces {
                front: self.visible_face(raw.front),
                back: self.visible_face(raw.back),
                under_left: self.visible_face(raw.under_left),
                under_right: self.visible_face(raw.under_right),
            },
            rigid,
            target,
        }
    }

    fn visible_face(&self, page: Option<usize>) -> Option<usize> {
        page.filter(|&p| self.page_kind(p) != PageKind::Divider)
    }
}
