//! Sheet: a dialog that slides in from the left or right edge of the screen.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Ties the sheet to its title with `aria-labelledby`. |
//! | `title` | required | The visible heading and the accessible name. |
//! | `open` | required | Reactive `Signal<bool>`. When closed, the sheet gets the `hidden` attribute. |
//! | `side` | `Right` | `Left` or `Right`: the physical screen edge the sheet is attached to. |
//! | `on_close` | none | Runs when Escape is pressed while open. The handler should set `open` to false. |
//! | `resizable` | none | Adds a resize handle on the inner edge. The sheet's width is the `Signal<f64>` passed to it, in pixels. |
//! | `snap_points` | none | Pixel widths. A pointer drag that ends snaps the width to the nearest point. |
//!
//! Accessibility: `role="dialog"` with `aria-modal="true"`, named by its title. Escape closes it.
//! Focus moves into the sheet when it opens, stays inside it, and returns to the trigger on close.
//! The resize handle is a focusable `separator` with `aria-valuenow`. Its arrow keys change the
//! width by 16 px, and a drag works through the pointer port, so it also works on touch screens.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_platform::{Drag, Pointer, PointerPress};
use penoos_ui_reactive::{Signal, on_cleanup};
use penoos_ui_view::{
    KeyEvent, Prop, Renderer, Shared, Slot, add_key_listener, append_child, set_style,
};

use crate::dialog::{
    SharedClose, close_on_escape, close_on_outside_press, focus_when_opened, keep_focus_inside,
    return_focus_on_close, trap_tab, with_backdrop,
};
use crate::util::{bind, bind_attr, classes, el, html_bool, text_in};

/// How far, in pixels, one arrow key press moves the resize handle.
const RESIZE_STEP_PX: f64 = 16.0;

/// The screen edge a sheet is attached to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    /// The left edge.
    Left,
    /// The right edge.
    #[default]
    Right,
}

impl SheetSide {
    fn class(self) -> &'static str {
        match self {
            Self::Left => "penoos-sheet--left",
            Self::Right => "penoos-sheet--right",
        }
    }
}

/// The props of [`sheet`]. `N` is the backend's node type; it is inferred from [`sheet`].
pub struct SheetProps<N = ()> {
    id: String,
    title: String,
    open: Signal<bool>,
    side: SheetSide,
    on_close: Option<Box<dyn FnMut()>>,
    outside: Option<Rc<dyn Pointer<Target = N>>>,
    resize: Option<(Signal<f64>, Rc<dyn Pointer<Target = N>>)>,
    snaps: Vec<f64>,
    backdrop: bool,
}

impl<N: Clone + 'static> SheetProps<N> {
    /// Props for a sheet with `id`, a `title`, and a reactive `open` state.
    pub fn new(id: &str, title: &str, open: Signal<bool>) -> Self {
        Self {
            id: id.to_owned(),
            title: title.to_owned(),
            open,
            side: SheetSide::default(),
            on_close: None,
            outside: None,
            resize: None,
            snaps: Vec::new(),
            backdrop: false,
        }
    }

    /// Closes the sheet when a press lands outside it, through the `pointer` port. It needs an
    /// `on_close` handler. Focus that moves outside the sheet also returns to it.
    #[must_use]
    pub fn close_on_outside_press(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.outside = Some(pointer);
        self
    }

    /// Adds a resize handle on the sheet's inner edge. The sheet's width in pixels is `width`:
    /// the arrow keys on the handle move it by 16 px, and a press on the handle followed by a drag
    /// through the `pointer` port sets it until the release.
    #[must_use]
    pub fn resizable(mut self, width: Signal<f64>, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.resize = Some((width, pointer));
        self
    }

    /// Sets snap points in pixels. A drag that ends snaps the width to the nearest point. Keys do
    /// not snap, so each press moves by one step.
    #[must_use]
    pub fn snap_points(mut self, points: &[f64]) -> Self {
        self.snaps = points.to_vec();
        self
    }

    /// Sets the screen edge.
    #[must_use]
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the handler that runs when Escape closes the sheet.
    #[must_use]
    pub fn on_close(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_close = Some(Box::new(handler));
        self
    }

    /// Adds a backdrop behind the sheet, shown while it is open. A press on the backdrop runs
    /// `on_close`, when it is set. The sheet is then returned inside a `penoos-dialog-layer`
    /// wrapper that holds the backdrop before the sheet.
    #[must_use]
    pub fn backdrop(mut self, backdrop: bool) -> Self {
        self.backdrop = backdrop;
        self
    }
}

/// The width of the snap point nearest to `width`. With no points, the width is kept.
fn nearest_snap(points: &[f64], width: f64) -> f64 {
    points
        .iter()
        .copied()
        .min_by(|a, b| (a - width).abs().total_cmp(&(b - width).abs()))
        .unwrap_or(width)
}

/// Builds the resize handle. Its arrow keys and its drag change `width`, and the drag snaps to
/// `snaps` when it ends.
fn resize_handle<R: Renderer>(
    r: &Shared<R>,
    root: &R::Node,
    side: SheetSide,
    width: Signal<f64>,
    pointer: Rc<dyn Pointer<Target = R::Node>>,
    snaps: Vec<f64>,
) -> R::Node {
    // Pointer movement in this direction makes the sheet wider: its handle sits on the inner edge.
    let outward = match side {
        SheetSide::Left => 1.0,
        SheetSide::Right => -1.0,
    };
    let handle = el(
        r,
        "div",
        &[
            ("role", "separator"),
            ("tabindex", "0"),
            ("aria-orientation", "vertical"),
            ("aria-label", "Resize sheet"),
            ("class", "penoos-sheet__resize"),
        ],
    );
    bind_attr(r, &handle, "aria-valuenow", move || {
        Some(format!("{:.0}", width.get()))
    });
    bind(r, root, move |r, node| {
        set_style(r, node, "inline-size", &format!("{}px", width.get()));
    });

    add_key_listener(r, &handle, move |event: &KeyEvent| {
        let step = match event.key.as_str() {
            "ArrowLeft" => -RESIZE_STEP_PX,
            "ArrowRight" => RESIZE_STEP_PX,
            _ => return,
        };
        event.prevent_default();
        width.set((width.get() + outward * step).max(0.0));
    });

    // The pointer position and the width when the drag started. `None` outside a drag.
    let origin: Rc<Cell<Option<(f64, f64)>>> = Rc::default();
    let (press_origin, press_pointer, press_handle) =
        (Rc::clone(&origin), Rc::clone(&pointer), handle.clone());
    let press = pointer.listen(Box::new(move |press: &PointerPress<R::Node>| {
        if press_pointer.contains(&press_handle, &press.target) {
            press_origin.set(Some((press.x, width.get())));
        }
    }));
    let drag_origin = Rc::clone(&origin);
    let drag = pointer.listen_drag(Box::new(move |event: &Drag| {
        let Some((start_x, start_width)) = drag_origin.get() else {
            return;
        };
        let (x, released) = match *event {
            Drag::Move { x, .. } => (x, false),
            Drag::End { x, .. } => (x, true),
        };
        let next = (start_width + outward * (x - start_x)).max(0.0);
        if released {
            drag_origin.set(None);
            width.set(nearest_snap(&snaps, next));
        } else {
            width.set(next);
        }
    }));
    let _ = on_cleanup(move || {
        pointer.unlisten(press);
        pointer.unlisten(drag);
    });
    handle
}

/// Builds a side sheet.
pub fn sheet<R: Renderer>(r: &Shared<R>, props: SheetProps<R::Node>, body: &Slot<R>) -> R::Node {
    let SheetProps {
        id,
        title,
        open,
        side,
        on_close,
        outside,
        resize,
        snaps,
        backdrop,
    } = props;
    let on_close: Option<SharedClose> = on_close.map(|close| Rc::new(RefCell::new(close)) as _);
    let backdrop_close = on_close.clone();
    let title_id = format!("{id}-title");
    let class = classes(["penoos-sheet", side.class()]);
    let root = el(
        r,
        "div",
        &[
            ("role", "dialog"),
            ("aria-modal", "true"),
            ("class", &class),
            ("aria-labelledby", &title_id),
            ("tabindex", "-1"),
        ],
    );
    let heading = el(r, "h2", &[("id", &title_id)]);
    text_in(r, &heading, &title);
    append_child(r, &root, &heading);
    if let Some(body) = body.render(r) {
        append_child(r, &root, &body);
    }
    if let Some((width, pointer)) = resize {
        let handle = resize_handle(r, &root, side, width, pointer, snaps);
        append_child(r, &root, &handle);
    }

    bind_attr(r, &root, "hidden", move || html_bool(!open.get()));
    return_focus_on_close(r, open);
    focus_when_opened(r, &root, open);
    if let Some(close) = &on_close {
        let close = Rc::clone(close);
        close_on_escape(r, &root, open, Box::new(move || (close.borrow_mut())()));
    }
    if let Some(pointer) = outside {
        keep_focus_inside(r, &root, Prop::new(open), Rc::clone(&pointer));
        if let Some(close) = on_close {
            close_on_outside_press(&root, Prop::new(open), pointer, close);
        }
    }
    trap_tab(r, &root, open);
    if backdrop {
        with_backdrop(r, root, open, backdrop_close)
    } else {
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::RecordingRenderer;
    use penoos_ui_view::{KeyEvent, create_text, mount};
    use std::cell::Cell;
    use std::rc::Rc;

    fn body() -> Slot<RecordingRenderer> {
        Slot::new(|r| create_text(r, "body"))
    }

    fn has_class(
        r: &RecordingRenderer,
        node: penoos_ui_view::testing::RecordedNode,
        class: &str,
    ) -> bool {
        r.attr(node, "class")
            .is_some_and(|list| list.split_whitespace().any(|name| name == class))
    }

    #[test]
    fn side_selects_the_left_or_right_variant() {
        let open = Signal::new(true);
        let left = mount(
            |r| {
                sheet(
                    r,
                    SheetProps::new("s", "Menu", open).side(SheetSide::Left),
                    &body(),
                )
            },
            RecordingRenderer::new(),
        );
        assert!(has_class(
            &left.renderer.borrow(),
            left.root,
            "penoos-sheet--left"
        ));
        let right = mount(
            |r| sheet(r, SheetProps::new("s", "Menu", open), &body()),
            RecordingRenderer::new(),
        );
        assert!(has_class(
            &right.renderer.borrow(),
            right.root,
            "penoos-sheet--right"
        ));
    }

    #[test]
    fn is_a_modal_dialog_named_by_its_title() {
        let m = mount(
            |r| {
                sheet(
                    r,
                    SheetProps::new("s", "Details", Signal::new(true)),
                    &body(),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("dialog"));
        assert_eq!(r.attr(m.root, "aria-modal"), Some("true"));
        assert_eq!(r.attr(m.root, "aria-labelledby"), Some("s-title"));
        let heading = r.children(m.root)[0];
        assert_eq!(r.text(r.children(heading)[0]), Some("Details"));
    }

    #[test]
    fn open_state_toggles_the_hidden_attribute() {
        let open = Signal::new(false);
        let m = mount(
            |r| sheet(r, SheetProps::new("s", "Details", open), &body()),
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), Some(""));
        open.set(true);
        assert_eq!(m.renderer.borrow().attr(m.root, "hidden"), None);
    }

    #[test]
    fn escape_closes_only_while_open() {
        let open = Signal::new(true);
        let closes = Rc::new(Cell::new(0));
        let seen = Rc::clone(&closes);
        let m = mount(
            |r| {
                let props = SheetProps::new("s", "Details", open)
                    .on_close(move || seen.set(seen.get() + 1));
                sheet(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire_key(&m.renderer, m.root, "Tab");
        assert_eq!(closes.get(), 0);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Escape");
        assert_eq!(closes.get(), 1);
        open.set(false);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Escape");
        assert_eq!(closes.get(), 1);
    }

    #[test]
    fn opening_moves_focus_to_the_sheet() {
        let open = Signal::new(false);
        let m = mount(
            |r| sheet(r, SheetProps::new("s", "Details", open), &body()),
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().focused(), None);
        open.set(true);
        assert_eq!(m.renderer.borrow().focused(), Some(m.root));
    }

    #[test]
    fn escape_prevents_the_default_action_only_when_it_closes() {
        let open = Signal::new(true);
        let m = mount(
            |r| {
                let props = SheetProps::new("s", "Details", open).on_close(|| {});
                sheet(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        let escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &escape);
        assert!(escape.is_default_prevented());

        open.set(false);
        let closed_escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &closed_escape);
        assert!(!closed_escape.is_default_prevented());
    }

    #[test]
    fn a_press_outside_closes_the_sheet_and_a_press_inside_does_not() {
        use penoos_ui_platform::fake::FakePointer;
        use penoos_ui_view::testing::RecordedNode;

        let open = Signal::new(true);
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let props = SheetProps::new("s", "Details", open)
            .on_close(move || open.set(false))
            .close_on_outside_press(pointer.clone());
        let m = mount(
            |r| sheet(r, props, &Slot::new(|r| create_text(r, "body"))),
            RecordingRenderer::new(),
        );
        pointer.press(0.0, 0.0, m.root);
        assert!(open.get(), "a press inside the sheet keeps it open");

        let outside = m.renderer.borrow_mut().create_element("div");
        pointer.press(0.0, 0.0, outside);
        assert!(!open.get());
    }

    /// A right-hand (or left-hand) sheet with a resize handle, its width signal, and the fake
    /// pointer that drives the drag.
    fn resizable(
        side: SheetSide,
        width: Signal<f64>,
        snaps: &[f64],
    ) -> (
        penoos_ui_view::Mounted<RecordingRenderer>,
        Rc<penoos_ui_platform::fake::FakePointer<penoos_ui_view::testing::RecordedNode>>,
    ) {
        use penoos_ui_platform::fake::FakePointer;
        let pointer = Rc::new(FakePointer::new());
        let shared = Rc::clone(&pointer);
        let snaps = snaps.to_vec();
        let m = mount(
            move |r| {
                let props = SheetProps::new("s", "Details", Signal::new(true))
                    .side(side)
                    .resizable(width, shared.clone())
                    .snap_points(&snaps);
                sheet(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        (m, pointer)
    }

    fn handle_of(
        m: &penoos_ui_view::Mounted<RecordingRenderer>,
    ) -> penoos_ui_view::testing::RecordedNode {
        let r = m.renderer.borrow();
        *r.children(m.root)
            .last()
            .expect("the handle is the last child")
    }

    #[test]
    fn resize_handle_is_a_focusable_separator_that_reports_the_width() {
        let (m, _) = resizable(SheetSide::Right, Signal::new(320.0), &[]);
        let handle = handle_of(&m);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(handle, "role"), Some("separator"));
        assert_eq!(r.attr(handle, "tabindex"), Some("0"));
        assert_eq!(r.attr(handle, "aria-valuenow"), Some("320"));
        assert_eq!(r.style(m.root, "inline-size"), Some("320px"));
    }

    #[test]
    fn arrow_keys_move_the_handle_outward_by_one_step() {
        let width = Signal::new(300.0);
        let (m, _) = resizable(SheetSide::Right, width, &[]);
        let handle = handle_of(&m);
        RecordingRenderer::fire_key(&m.renderer, handle, "ArrowLeft");
        assert_eq!(
            width.get(),
            316.0,
            "on the right, moving left widens the sheet"
        );
        RecordingRenderer::fire_key(&m.renderer, handle, "ArrowRight");
        RecordingRenderer::fire_key(&m.renderer, handle, "ArrowRight");
        assert_eq!(width.get(), 284.0);
        assert_eq!(
            m.renderer.borrow().style(m.root, "inline-size"),
            Some("284px")
        );
    }

    #[test]
    fn dragging_the_handle_resizes_the_sheet_from_the_press_point() {
        let width = Signal::new(300.0);
        let (m, pointer) = resizable(SheetSide::Right, width, &[]);
        let handle = handle_of(&m);
        pointer.press(500.0, 0.0, handle);
        pointer.move_to(450.0, 0.0);
        assert_eq!(width.get(), 350.0);
        pointer.release_at(400.0, 0.0);
        assert_eq!(width.get(), 400.0);
    }

    #[test]
    fn release_snaps_the_width_to_the_nearest_snap_point() {
        let width = Signal::new(300.0);
        let (m, pointer) = resizable(SheetSide::Right, width, &[240.0, 340.0]);
        let handle = handle_of(&m);
        pointer.press(500.0, 0.0, handle);
        pointer.move_to(450.0, 0.0);
        assert_eq!(width.get(), 350.0, "a drag in progress is not snapped");
        pointer.release_at(400.0, 0.0);
        assert_eq!(width.get(), 340.0);
    }

    #[test]
    fn a_press_away_from_the_handle_does_not_start_a_drag() {
        let width = Signal::new(300.0);
        let (m, pointer) = resizable(SheetSide::Right, width, &[]);
        pointer.press(500.0, 0.0, m.root);
        pointer.move_to(100.0, 0.0);
        pointer.release_at(100.0, 0.0);
        assert_eq!(width.get(), 300.0);
    }

    #[test]
    fn a_left_sheet_grows_when_the_drag_moves_right() {
        let width = Signal::new(300.0);
        let (m, pointer) = resizable(SheetSide::Left, width, &[]);
        let handle = handle_of(&m);
        pointer.press(100.0, 0.0, handle);
        pointer.release_at(140.0, 0.0);
        assert_eq!(width.get(), 340.0);
    }

    #[test]
    fn nearest_snap_point_wins_and_no_points_keep_the_width() {
        assert_eq!(nearest_snap(&[240.0, 480.0], 300.0), 240.0);
        assert_eq!(nearest_snap(&[240.0, 480.0], 420.0), 480.0);
        assert_eq!(nearest_snap(&[], 300.0), 300.0);
    }

    #[test]
    fn backdrop_is_a_hidden_sibling_before_the_sheet_and_a_press_closes_it() {
        let open = Signal::new(true);
        let closes = Rc::new(Cell::new(0));
        let seen = Rc::clone(&closes);
        let m = mount(
            |r| {
                let props = SheetProps::new("side", "Menu", open)
                    .on_close(move || seen.set(seen.get() + 1))
                    .backdrop(true);
                sheet(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        let (backdrop, panel) = {
            let r = m.renderer.borrow();
            (r.children(m.root)[0], r.children(m.root)[1])
        };
        {
            let r = m.renderer.borrow();
            assert!(crate::util::has_class_attr(&r, backdrop, "penoos-backdrop"));
            assert_eq!(r.attr(backdrop, "aria-hidden"), Some("true"));
            assert_eq!(r.attr(panel, "role"), Some("dialog"));
        }

        RecordingRenderer::fire(&m.renderer, backdrop, "click");
        assert_eq!(closes.get(), 1);

        open.set(false);
        assert!(m.renderer.borrow().attr(backdrop, "hidden").is_some());
    }
}
