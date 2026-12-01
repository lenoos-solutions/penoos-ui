//! Sheet: a dialog that slides in from the left or right edge of the screen.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Ties the sheet to its title with `aria-labelledby`. |
//! | `title` | required | The visible heading and the accessible name. |
//! | `open` | required | Reactive `Signal<bool>`. When closed, the sheet gets the `hidden` attribute. |
//! | `side` | `Right` | `Left` or `Right`: the physical screen edge the sheet is attached to. |
//! | `on_close` | none | Runs when Escape is pressed while open. The handler should set `open` to false. |
//!
//! Accessibility: `role="dialog"` with `aria-modal="true"`, named by its title. Escape closes it.
//! Not yet: focus moves and stays inside the sheet (a focus trap), and focus returns to the
//! trigger on close. Both need the platform focus API.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_platform::Pointer;
use penoos_reactive::Signal;
use penoos_view::{append_child, Prop, Renderer, Shared, Slot};

use crate::dialog::{
    close_on_escape, close_on_outside_press, focus_when_opened, keep_focus_inside,
    return_focus_on_close, trap_tab, SharedClose,
};
use crate::util::{bind_attr, classes, el, html_bool, text_in};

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
        }
    }

    /// Closes the sheet when a press lands outside it, through the `pointer` port. It needs an
    /// `on_close` handler. Focus that moves outside the sheet also returns to it.
    #[must_use]
    pub fn close_on_outside_press(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.outside = Some(pointer);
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
    } = props;
    let on_close: Option<SharedClose> = on_close.map(|close| Rc::new(RefCell::new(close)) as _);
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
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::RecordingRenderer;
    use penoos_view::{create_text, mount, KeyEvent};
    use std::cell::Cell;
    use std::rc::Rc;

    fn body() -> Slot<RecordingRenderer> {
        Slot::new(|r| create_text(r, "body"))
    }

    fn has_class(
        r: &RecordingRenderer,
        node: penoos_view::testing::RecordedNode,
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
        use penoos_platform::fake::FakePointer;
        use penoos_view::testing::RecordedNode;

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
}
