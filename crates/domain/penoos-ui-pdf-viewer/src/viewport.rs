//! Renderer-neutral viewport: zoom, pan, pinch, wheel, and double-tap, in device units.
//!
//! [`Viewport::pan`] is the screen position of the content origin. Content smaller than the view
//! is centred, and larger content can be panned only until its edge reaches the edge of the view.

/// Lowest zoom the viewport allows, 10%.
pub const MIN_ZOOM: f64 = 0.1;
/// Highest zoom the viewport allows, 800%.
pub const MAX_ZOOM: f64 = 8.0;
/// Longest time between the two taps of a double tap, in milliseconds.
pub const DOUBLE_TAP_MS: f64 = 300.0;
/// Largest distance between the two taps of a double tap, in device units.
pub const DOUBLE_TAP_PX: f64 = 24.0;
/// How far a touch may travel and still count as a tap, in device units.
const TAP_SLOP_PX: f64 = 10.0;
/// Zoom change per unit of wheel delta: a wheel step of `delta` scales by `e^(-delta * this)`.
const WHEEL_SENSITIVITY: f64 = 0.002;
/// Largest scale factor one wheel event may apply, so a fast wheel cannot jump the zoom.
const WHEEL_FACTOR_LIMIT: (f64, f64) = (0.5, 2.0);

/// Zoom and pan of the view. Pan is the device-unit position of the content origin on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub(crate) zoom: f64,
    pub(crate) pan_x: f64,
    pub(crate) pan_y: f64,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

impl Viewport {
    /// The zoom, 1.0 is 100%.
    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    /// The pan as `(x, y)`: the screen position of the content origin.
    pub fn pan(&self) -> (f64, f64) {
        (self.pan_x, self.pan_y)
    }

    /// Multiplies the zoom by `factor` and keeps the content point under `(focal_x, focal_y)` where
    /// it is on screen. The zoom stays within [`MIN_ZOOM`]..=[`MAX_ZOOM`]. Returns `false` when the
    /// zoom does not change, for a factor that is not positive and finite, or a non-finite focal.
    pub fn zoom_at(&mut self, factor: f64, focal_x: f64, focal_y: f64) -> bool {
        if !(factor.is_finite() && factor > 0.0 && focal_x.is_finite() && focal_y.is_finite()) {
            return false;
        }
        let zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        if zoom == self.zoom {
            return false;
        }
        let ratio = zoom / self.zoom;
        self.pan_x = focal_x - (focal_x - self.pan_x) * ratio;
        self.pan_y = focal_y - (focal_y - self.pan_y) * ratio;
        self.zoom = zoom;
        true
    }

    /// Moves the content by `(dx, dy)` device units. Returns `false` for a zero or non-finite move.
    /// Call [`Viewport::clamp`] to keep the content on screen.
    pub fn pan_by(&mut self, dx: f64, dy: f64) -> bool {
        if !(dx.is_finite() && dy.is_finite()) || (dx == 0.0 && dy == 0.0) {
            return false;
        }
        self.pan_x += dx;
        self.pan_y += dy;
        true
    }

    /// Keeps the content of size `content` inside a view of size `view`. Content wider or taller
    /// than the view may move only until its edge reaches the edge of the view. Smaller content is
    /// centred on that axis. Sizes are `(width, height)` in device units.
    pub fn clamp(&mut self, content: (f64, f64), view: (f64, f64)) {
        self.pan_x = clamp_axis(self.pan_x, content.0, view.0);
        self.pan_y = clamp_axis(self.pan_y, content.1, view.1);
    }

    /// Sets the zoom so a page of `page_width` fills `view_width`, and moves the origin to the top
    /// left. Returns `false` when either width is not positive and finite.
    pub fn fit_width(&mut self, page_width: f64, view_width: f64) -> bool {
        match fit_width_zoom(page_width, view_width) {
            Some(zoom) => self.set_fit(zoom),
            None => false,
        }
    }

    /// Sets the zoom so a page of `page_width` by `page_height` fits inside a view of
    /// `view_width` by `view_height`, and moves the origin to the top left. Returns `false` when a
    /// size is not positive and finite.
    pub fn fit_page(
        &mut self,
        page_width: f64,
        page_height: f64,
        view_width: f64,
        view_height: f64,
    ) -> bool {
        match fit_page_zoom(page_width, page_height, view_width, view_height) {
            Some(zoom) => self.set_fit(zoom),
            None => false,
        }
    }

    /// Returns to 100% with the origin at the top left.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn set_fit(&mut self, zoom: f64) -> bool {
        self.zoom = zoom;
        self.pan_x = 0.0;
        self.pan_y = 0.0;
        true
    }
}

/// The scale factor of a wheel step, kept between 0.5 and 2.0 so one event cannot jump the zoom.
/// Positive `delta_y` zooms out, as a wheel scrolls down. A non-finite delta gives 1.0. The caller
/// decides whether the wheel zooms (for example with Ctrl) or pans, and passes the factor to
/// [`crate::PdfViewer::zoom_at`].
pub fn wheel_factor(delta_y: f64) -> f64 {
    if !delta_y.is_finite() {
        return 1.0;
    }
    (-delta_y * WHEEL_SENSITIVITY)
        .exp()
        .clamp(WHEEL_FACTOR_LIMIT.0, WHEEL_FACTOR_LIMIT.1)
}

/// The zoom at which a page `page_width` wide fills `view_width`, within the zoom limits.
pub(crate) fn fit_width_zoom(page_width: f64, view_width: f64) -> Option<f64> {
    fit_zoom(&[(page_width, view_width)])
}

/// The zoom at which a page fits inside the view, within the zoom limits.
pub(crate) fn fit_page_zoom(
    page_width: f64,
    page_height: f64,
    view_width: f64,
    view_height: f64,
) -> Option<f64> {
    fit_zoom(&[(page_width, view_width), (page_height, view_height)])
}

/// The smallest `view / size` over the pairs, clamped to the zoom limits. `None` when a size or a
/// view is not positive and finite.
fn fit_zoom(pairs: &[(f64, f64)]) -> Option<f64> {
    let mut zoom = f64::INFINITY;
    for &(size, view) in pairs {
        if !(size.is_finite() && size > 0.0 && view.is_finite() && view > 0.0) {
            return None;
        }
        zoom = zoom.min(view / size);
    }
    Some(zoom.clamp(MIN_ZOOM, MAX_ZOOM))
}

fn clamp_axis(pan: f64, content: f64, view: f64) -> f64 {
    let content = non_negative(content);
    let view = non_negative(view);
    let pan = if pan.is_finite() { pan } else { 0.0 };
    if content <= view {
        (view - content) / 2.0
    } else {
        pan.clamp(view - content, 0.0)
    }
}

fn non_negative(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

/// One pointer event. `id` identifies a finger or a mouse button for as long as it is down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    /// A pointer went down at `(x, y)`.
    Down {
        /// Pointer identifier.
        id: u32,
        /// Horizontal position in device units.
        x: f64,
        /// Vertical position in device units.
        y: f64,
    },
    /// A pointer moved to `(x, y)`.
    Move {
        /// Pointer identifier.
        id: u32,
        /// Horizontal position in device units.
        x: f64,
        /// Vertical position in device units.
        y: f64,
    },
    /// A pointer went up.
    Up {
        /// Pointer identifier.
        id: u32,
    },
}

/// What a pointer event means for the view. The viewer applies it with [`crate::PdfViewer::pointer`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    /// The event changes nothing.
    None,
    /// One pointer moved by `(dx, dy)`.
    Pan {
        /// Horizontal move in device units.
        dx: f64,
        /// Vertical move in device units.
        dy: f64,
    },
    /// Two pointers changed their distance by `factor`, and their midpoint moved by `(dx, dy)`.
    /// `(focal_x, focal_y)` is the midpoint before the move, which stays under the fingers.
    Pinch {
        /// Ratio of the new distance to the old one.
        factor: f64,
        /// Horizontal position of the focal point.
        focal_x: f64,
        /// Vertical position of the focal point.
        focal_y: f64,
        /// Horizontal move of the midpoint.
        dx: f64,
        /// Vertical move of the midpoint.
        dy: f64,
    },
    /// Two taps close in time and place. The viewer toggles fit-width and 100% at `(x, y)`.
    DoubleTap {
        /// Horizontal position of the second tap.
        x: f64,
        /// Vertical position of the second tap.
        y: f64,
    },
}

#[derive(Clone, Copy, Debug)]
struct Contact {
    id: u32,
    x: f64,
    y: f64,
    start_x: f64,
    start_y: f64,
    /// Set once the contact has travelled past the tap slop, or shared the screen with another.
    moved: bool,
}

impl Contact {
    fn position(&self) -> (f64, f64) {
        (self.x, self.y)
    }
}

#[derive(Clone, Copy, Debug)]
struct Tap {
    time: f64,
    x: f64,
    y: f64,
}

/// Recognizes one-pointer pan, two-pointer pinch, and double tap from pointer events.
///
/// It tracks at most two pointers. A third pointer is ignored until one of the first two lifts.
#[derive(Clone, Debug, Default)]
pub struct GestureState {
    contacts: Vec<Contact>,
    last_tap: Option<Tap>,
}

impl GestureState {
    /// A recognizer with no pointers down.
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds one event at `now_ms`, in milliseconds on any clock that only grows, and returns the
    /// gesture it makes. Non-finite positions and times give [`Gesture::None`].
    pub fn handle(&mut self, pointer: Pointer, now_ms: f64) -> Gesture {
        if !now_ms.is_finite() {
            return Gesture::None;
        }
        match pointer {
            Pointer::Down { id, x, y } => {
                self.down(id, x, y);
                Gesture::None
            }
            Pointer::Move { id, x, y } => self.drag(id, x, y),
            Pointer::Up { id } => self.up(id, now_ms),
        }
    }

    fn down(&mut self, id: u32, x: f64, y: f64) {
        if !(x.is_finite() && y.is_finite())
            || self.contacts.len() >= 2
            || self.contacts.iter().any(|c| c.id == id)
        {
            return;
        }
        let shared = !self.contacts.is_empty();
        for contact in &mut self.contacts {
            contact.moved = true;
        }
        self.contacts.push(Contact {
            id,
            x,
            y,
            start_x: x,
            start_y: y,
            moved: shared,
        });
    }

    fn drag(&mut self, id: u32, x: f64, y: f64) -> Gesture {
        if !(x.is_finite() && y.is_finite()) {
            return Gesture::None;
        }
        let Some(index) = self.contacts.iter().position(|c| c.id == id) else {
            return Gesture::None;
        };
        if self.contacts.len() == 1 {
            let contact = &mut self.contacts[0];
            let (dx, dy) = (x - contact.x, y - contact.y);
            contact.x = x;
            contact.y = y;
            if distance((contact.start_x, contact.start_y), (x, y)) > TAP_SLOP_PX {
                contact.moved = true;
            }
            return if dx == 0.0 && dy == 0.0 {
                Gesture::None
            } else {
                Gesture::Pan { dx, dy }
            };
        }

        let (before_a, before_b) = (self.contacts[0].position(), self.contacts[1].position());
        let previous_mid = midpoint(before_a, before_b);
        let previous_distance = distance(before_a, before_b);
        self.contacts[index].x = x;
        self.contacts[index].y = y;
        let after_a = self.contacts[0].position();
        let after_b = self.contacts[1].position();
        let mid = midpoint(after_a, after_b);
        let (dx, dy) = (mid.0 - previous_mid.0, mid.1 - previous_mid.1);
        if previous_distance > 0.0 {
            Gesture::Pinch {
                factor: distance(after_a, after_b) / previous_distance,
                focal_x: previous_mid.0,
                focal_y: previous_mid.1,
                dx,
                dy,
            }
        } else {
            Gesture::Pan { dx, dy }
        }
    }

    fn up(&mut self, id: u32, now_ms: f64) -> Gesture {
        let Some(index) = self.contacts.iter().position(|c| c.id == id) else {
            return Gesture::None;
        };
        let alone = self.contacts.len() == 1;
        let contact = self.contacts.remove(index);
        if !alone || contact.moved {
            self.last_tap = None;
            return Gesture::None;
        }
        let tap = Tap {
            time: now_ms,
            x: contact.x,
            y: contact.y,
        };
        match self.last_tap.take() {
            Some(first)
                if (0.0..=DOUBLE_TAP_MS).contains(&(now_ms - first.time))
                    && distance((first.x, first.y), (tap.x, tap.y)) <= DOUBLE_TAP_PX =>
            {
                Gesture::DoubleTap { x: tap.x, y: tap.y }
            }
            _ => {
                self.last_tap = Some(tap);
                Gesture::None
            }
        }
    }
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn midpoint(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content_point(viewport: &Viewport, x: f64, y: f64) -> (f64, f64) {
        (
            (x - viewport.pan_x) / viewport.zoom,
            (y - viewport.pan_y) / viewport.zoom,
        )
    }

    #[test]
    fn zoom_at_keeps_the_focal_point_fixed() {
        let mut viewport = Viewport {
            zoom: 1.0,
            pan_x: 10.0,
            pan_y: 20.0,
        };
        let under = content_point(&viewport, 100.0, 50.0);
        assert!(viewport.zoom_at(2.5, 100.0, 50.0));
        let after = content_point(&viewport, 100.0, 50.0);
        assert!((after.0 - under.0).abs() < 1e-9 && (after.1 - under.1).abs() < 1e-9);
        assert_eq!(viewport.zoom(), 2.5);

        assert!(viewport.zoom_at(1e9, 0.0, 0.0));
        assert_eq!(viewport.zoom(), MAX_ZOOM, "the zoom stops at the limit");
        assert!(!viewport.zoom_at(2.0, 0.0, 0.0), "no change at the limit");
        assert!(!viewport.zoom_at(0.0, 0.0, 0.0), "a zero factor is refused");
    }

    #[test]
    fn clamp_keeps_large_content_on_screen_and_centres_small_content() {
        let mut viewport = Viewport {
            zoom: 1.0,
            pan_x: 50.0,
            pan_y: 50.0,
        };
        viewport.clamp((1000.0, 800.0), (300.0, 200.0));
        assert_eq!(viewport.pan(), (0.0, 0.0), "dragged past the top-left edge");

        viewport.pan_by(-2000.0, -2000.0);
        viewport.clamp((1000.0, 800.0), (300.0, 200.0));
        assert_eq!(
            viewport.pan(),
            (-700.0, -600.0),
            "stops at the bottom-right edge"
        );

        viewport.pan_by(0.0, f64::NAN);
        assert_eq!(
            viewport.pan(),
            (-700.0, -600.0),
            "a non-finite move is ignored"
        );

        viewport.clamp((100.0, 50.0), (300.0, 200.0));
        assert_eq!(viewport.pan(), (100.0, 75.0), "small content is centred");
    }

    #[test]
    fn pinch_zoom_factor_is_the_distance_ratio() {
        let mut gestures = GestureState::new();
        assert_eq!(
            gestures.handle(
                Pointer::Down {
                    id: 1,
                    x: 0.0,
                    y: 0.0
                },
                0.0
            ),
            Gesture::None
        );
        assert_eq!(
            gestures.handle(
                Pointer::Down {
                    id: 2,
                    x: 100.0,
                    y: 0.0
                },
                0.0
            ),
            Gesture::None
        );
        let Gesture::Pinch {
            factor,
            focal_x,
            focal_y,
            dx,
            dy,
        } = gestures.handle(
            Pointer::Move {
                id: 2,
                x: 200.0,
                y: 0.0,
            },
            10.0,
        )
        else {
            panic!("a two-pointer move is a pinch");
        };
        assert!(
            (factor - 2.0).abs() < 1e-12,
            "100 px to 200 px is a factor of 2"
        );
        assert_eq!(
            (focal_x, focal_y),
            (50.0, 0.0),
            "the old midpoint is the focal point"
        );
        assert_eq!((dx, dy), (50.0, 0.0), "the midpoint moved 50 px");
    }

    #[test]
    fn a_drag_is_a_pan_and_never_a_tap() {
        let mut gestures = GestureState::new();
        gestures.handle(
            Pointer::Down {
                id: 1,
                x: 0.0,
                y: 0.0,
            },
            0.0,
        );
        assert_eq!(
            gestures.handle(
                Pointer::Move {
                    id: 1,
                    x: 40.0,
                    y: 0.0
                },
                5.0
            ),
            Gesture::Pan { dx: 40.0, dy: 0.0 }
        );
        assert_eq!(gestures.handle(Pointer::Up { id: 1 }, 10.0), Gesture::None);
        gestures.handle(
            Pointer::Down {
                id: 1,
                x: 40.0,
                y: 0.0,
            },
            100.0,
        );
        assert_eq!(
            gestures.handle(Pointer::Up { id: 1 }, 110.0),
            Gesture::None,
            "a tap after a drag is the first tap of a new pair"
        );
    }

    #[test]
    fn double_tap_needs_both_the_time_and_the_distance_thresholds() {
        let tap = |gestures: &mut GestureState, x: f64, y: f64, t: f64| {
            gestures.handle(Pointer::Down { id: 7, x, y }, t);
            gestures.handle(Pointer::Up { id: 7 }, t + 20.0)
        };
        let mut gestures = GestureState::new();
        assert_eq!(tap(&mut gestures, 10.0, 10.0, 0.0), Gesture::None);
        assert_eq!(
            tap(&mut gestures, 10.0 + DOUBLE_TAP_PX, 10.0, 280.0),
            Gesture::DoubleTap {
                x: 10.0 + DOUBLE_TAP_PX,
                y: 10.0
            },
            "the thresholds are inclusive"
        );

        let mut gestures = GestureState::new();
        tap(&mut gestures, 10.0, 10.0, 0.0);
        assert_eq!(
            tap(&mut gestures, 10.0, 10.0, 400.0),
            Gesture::None,
            "too slow"
        );
        let mut gestures = GestureState::new();
        tap(&mut gestures, 10.0, 10.0, 0.0);
        assert_eq!(
            tap(&mut gestures, 10.0 + DOUBLE_TAP_PX + 1.0, 10.0, 100.0),
            Gesture::None,
            "too far apart"
        );
    }

    #[test]
    fn fit_methods_size_the_zoom_and_refuse_empty_sizes() {
        let mut viewport = Viewport::default();
        assert!(viewport.fit_width(612.0, 306.0));
        assert_eq!(viewport.zoom(), 0.5);
        assert!(viewport.fit_page(612.0, 792.0, 306.0, 500.0));
        assert_eq!(viewport.zoom(), 0.5, "the width is the tighter limit");
        assert!(!viewport.fit_page(0.0, 792.0, 306.0, 500.0));
        assert_eq!(viewport.zoom(), 0.5, "a refused fit changes nothing");
        viewport.reset();
        assert_eq!(viewport, Viewport::default());
    }
}
