//! Dialog: a modal with an accessible title, a body slot, and Escape to close.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | Ties the dialog to its title with `aria-labelledby`. |
//! | `title` | required | The visible heading and the accessible name. |
//! | `open` | required | Reactive `Signal<bool>`. When closed, the dialog gets `aria-hidden="true"` and is hidden. |
//! | `on_close` | none | Runs when Escape is pressed while open. The handler should set `open` to false. |
//! | `stack` | none | A [`DialogStack`] shared with the dialogs that can open this one. Escape closes only the top dialog of the stack. |
//!
//! Accessibility: `role="dialog"` with `aria-modal="true"`, named by its title. Escape closes it.
//! Opening moves focus into the dialog, Tab stays inside while focus is there, and closing returns
//! focus to the element that had it before. A dialog opened from another dialog returns focus to
//! that dialog's control when it closes, so focus moves back through the stack.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_platform::Pointer;
use penoos_ui_reactive::{Signal, effect, on_cleanup};
use penoos_ui_view::{
    KeyEvent, Prop, Renderer, Shared, Slot, active_element, add_key_listener, add_listener,
    append_child, focus, focusable_within, same_node,
};

use crate::util::{bind, bind_attr, el, html_bool, text_in};

/// A close handler shared by the Escape key, the outside press, and the caller.
pub(crate) type SharedClose = Rc<RefCell<Box<dyn FnMut()>>>;

/// The dialogs that are open, innermost last. Share one stack between the dialogs that can open
/// one another. Escape then closes only the innermost dialog, and focus returns through the stack.
#[derive(Clone, Default)]
pub struct DialogStack {
    open: Rc<RefCell<Vec<usize>>>,
    next_id: Rc<Cell<usize>>,
}

impl DialogStack {
    /// An empty stack.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many dialogs are open in this stack.
    pub fn depth(&self) -> usize {
        self.open.borrow().len()
    }

    fn register(&self) -> usize {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        id
    }

    fn push(&self, id: usize) {
        let mut open = self.open.borrow_mut();
        if !open.contains(&id) {
            open.push(id);
        }
    }

    fn remove(&self, id: usize) {
        self.open.borrow_mut().retain(|&open| open != id);
    }

    fn is_top(&self, id: usize) -> bool {
        self.open.borrow().last() == Some(&id)
    }
}

/// Joins `stack` for as long as `open` is true, and leaves when the scope ends. The returned
/// check tells whether this dialog is the innermost one open in the stack.
fn join_stack(stack: &DialogStack, open: Signal<bool>) -> impl Fn() -> bool + 'static + use<> {
    let id = stack.register();
    let (track, leave) = (stack.clone(), stack.clone());
    effect(move || {
        if open.get() {
            track.push(id);
        } else {
            track.remove(id);
        }
    });
    let _ = on_cleanup(move || leave.remove(id));
    let top = stack.clone();
    move || top.is_top(id)
}

/// The props of [`dialog`]. `N` is the backend's node handle, which the pointer port needs.
pub struct DialogProps<N> {
    id: String,
    title: String,
    open: Signal<bool>,
    on_close: Option<SharedClose>,
    outside: Option<Rc<dyn Pointer<Target = N>>>,
    stack: Option<DialogStack>,
    backdrop: bool,
}

impl<N: Clone + 'static> DialogProps<N> {
    /// Props for a dialog with `id`, a `title`, and a reactive `open` state.
    pub fn new(id: &str, title: &str, open: Signal<bool>) -> Self {
        Self {
            id: id.to_owned(),
            title: title.to_owned(),
            open,
            on_close: None,
            outside: None,
            stack: None,
            backdrop: false,
        }
    }

    /// Sets the handler that runs when Escape closes the dialog.
    #[must_use]
    pub fn on_close(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_close = Some(Rc::new(RefCell::new(Box::new(handler))));
        self
    }

    /// Closes the dialog when a press lands outside it, through the `pointer` port. It needs an
    /// `on_close` handler, which should set `open` to false. Focus that moves outside the dialog
    /// also returns to the dialog, so keyboard users stay in it.
    #[must_use]
    pub fn close_on_outside_press(mut self, pointer: Rc<dyn Pointer<Target = N>>) -> Self {
        self.outside = Some(pointer);
        self
    }

    /// Joins the dialog to `stack`, so it can be opened from another dialog in the same stack. While
    /// it is open, Escape closes only the innermost dialog of the stack.
    #[must_use]
    pub fn stack(mut self, stack: DialogStack) -> Self {
        self.stack = Some(stack);
        self
    }

    /// Adds a backdrop: a full-screen layer behind the dialog, shown while it is open. A press on
    /// the backdrop runs `on_close`, when it is set. The dialog is then returned inside a
    /// `penoos-dialog-layer` wrapper that holds the backdrop before the dialog.
    #[must_use]
    pub fn backdrop(mut self, backdrop: bool) -> Self {
        self.backdrop = backdrop;
        self
    }
}

/// Builds a dialog.
pub fn dialog<R: Renderer>(r: &Shared<R>, props: DialogProps<R::Node>, body: &Slot<R>) -> R::Node {
    let DialogProps {
        id,
        title,
        open,
        on_close,
        outside,
        stack,
        backdrop,
    } = props;
    let backdrop_close = on_close.clone();
    let title_id = format!("{id}-title");
    let root = el(
        r,
        "div",
        &[
            ("role", "dialog"),
            ("aria-modal", "true"),
            ("class", "penoos-dialog"),
            ("aria-labelledby", &title_id),
            ("tabindex", "-1"),
        ],
    );
    let heading = el(r, "h2", &[("id", &title_id)]);
    text_in(r, &heading, &title);
    penoos_ui_view::append_child(r, &root, &heading);
    if let Some(body) = body.render(r) {
        penoos_ui_view::append_child(r, &root, &body);
    }

    bind_attr(r, &root, "aria-hidden", move || {
        Some(if open.get() { "false" } else { "true" }.to_owned())
    });
    bind(r, &root, move |r, node| {
        penoos_ui_view::set_class(r, node, "is-open", open.get());
    });
    return_focus_on_close(r, open);
    focus_when_opened(r, &root, open);
    let top = stack.map(|stack| join_stack(&stack, open));
    if let Some(close) = &on_close {
        let close = Rc::clone(close);
        close_on_escape_while(
            r,
            &root,
            open,
            move || top.as_ref().is_none_or(|is_top| is_top()),
            Box::new(move || (close.borrow_mut())()),
        );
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

/// Wraps `panel` in a `penoos-dialog-layer` with a backdrop before it. The backdrop is a sibling
/// that is hidden while `open` is false, and a press on it runs `close`. Dialogs and sheets share
/// it.
pub(crate) fn with_backdrop<R: Renderer>(
    r: &Shared<R>,
    panel: R::Node,
    open: Signal<bool>,
    close: Option<SharedClose>,
) -> R::Node {
    let layer = el(r, "div", &[("class", "penoos-dialog-layer")]);
    let backdrop = el(
        r,
        "div",
        &[("class", "penoos-backdrop"), ("aria-hidden", "true")],
    );
    bind_attr(r, &backdrop, "hidden", move || html_bool(!open.get()));
    if let Some(close) = close {
        add_listener(
            r,
            &backdrop,
            "click",
            Box::new(move || (close.borrow_mut())()),
        );
    }
    append_child(r, &layer, &backdrop);
    append_child(r, &layer, &panel);
    layer
}

/// Runs `close` when a press lands outside `node` while `open` is true. The listener is removed
/// when the scope ends. Dialogs and palettes share it.
pub(crate) fn close_on_outside_press<N: Clone + 'static>(
    node: &N,
    open: Prop<bool>,
    pointer: Rc<dyn Pointer<Target = N>>,
    close: SharedClose,
) {
    let container = node.clone();
    let checker = Rc::clone(&pointer);
    let id = pointer.listen(Box::new(move |press| {
        if open.get() && !checker.contains(&container, &press.target) {
            (close.borrow_mut())();
        }
    }));
    let _ = on_cleanup(move || pointer.unlisten(id));
}

/// Calls `close` when a press, or a focus move, lands outside `node` while `is_open` returns true.
/// The listeners are removed when the scope ends. Menu bars and navigation menus share it.
pub(crate) fn close_when_outside<N: Clone + 'static>(
    node: &N,
    pointer: Rc<dyn Pointer<Target = N>>,
    is_open: impl Fn() -> bool + 'static,
    close: impl Fn() + 'static,
) {
    let (is_open, close) = (Rc::new(is_open), Rc::new(close));
    let (press_box, focus_box) = (node.clone(), node.clone());
    let (press_pointer, focus_pointer) = (Rc::clone(&pointer), Rc::clone(&pointer));
    let (press_open, press_close) = (Rc::clone(&is_open), Rc::clone(&close));
    let press = pointer.listen(Box::new(move |press| {
        if press_open() && !press_pointer.contains(&press_box, &press.target) {
            press_close();
        }
    }));
    let focus = pointer.listen_focus(Box::new(move |target| {
        if is_open() && !focus_pointer.contains(&focus_box, target) {
            close();
        }
    }));
    let _ = on_cleanup(move || {
        pointer.unlisten(press);
        pointer.unlisten(focus);
    });
}

/// Runs `close` when focus moves to a node outside `node` while `open` is true. Menus use it, so
/// that focus leaving an open menu closes it.
pub(crate) fn close_on_outside_focus<N: Clone + 'static>(
    node: &N,
    open: Prop<bool>,
    pointer: Rc<dyn Pointer<Target = N>>,
    close: SharedClose,
) {
    let container = node.clone();
    let checker = Rc::clone(&pointer);
    let id = pointer.listen_focus(Box::new(move |target| {
        if open.get() && !checker.contains(&container, target) {
            (close.borrow_mut())();
        }
    }));
    let _ = on_cleanup(move || pointer.unlisten(id));
}

/// While `open` is true, focus that moves outside `node` returns to `node`. Modal dialogs and
/// sheets share it, so a press on the page behind them cannot take keyboard focus out.
pub(crate) fn keep_focus_inside<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    open: Prop<bool>,
    pointer: Rc<dyn Pointer<Target = R::Node>>,
) {
    let (handle, container) = (Shared::clone(r), node.clone());
    let checker = Rc::clone(&pointer);
    let id = pointer.listen_focus(Box::new(move |target| {
        if open.get() && !checker.contains(&container, target) {
            focus(&handle, &container);
        }
    }));
    let _ = on_cleanup(move || pointer.unlisten(id));
}

/// Saves the focused element each time `open` becomes true, and moves focus back to it when
/// `open` becomes false. Register it before [`focus_when_opened`], so the saved element is the
/// trigger and not the opened content. Dialogs and sheets share it.
pub(crate) fn return_focus_on_close<R: Renderer>(r: &Shared<R>, open: Signal<bool>) {
    let (r, saved) = (Shared::clone(r), Rc::new(RefCell::new(None::<R::Node>)));
    effect(move || {
        if open.get() {
            *saved.borrow_mut() = active_element(&r);
        } else if let Some(node) = saved.borrow_mut().take() {
            focus(&r, &node);
        }
    });
}

/// While `open` is true, Tab and Shift+Tab stay inside `node`: Tab on the last element goes to the
/// first, and Shift+Tab on the first goes to the last. The trap works while focus is inside
/// `node`, because key events reach only the element that has focus. Dialogs and sheets share it.
pub(crate) fn trap_tab<R: Renderer>(r: &Shared<R>, node: &R::Node, open: Signal<bool>) {
    let (handle, container) = (Shared::clone(r), node.clone());
    add_key_listener(r, node, move |event: &KeyEvent| {
        if event.key != "Tab" || !open.get() {
            return;
        }
        let items = focusable_within(&handle, &container);
        let (Some(first), Some(last)) = (items.first().cloned(), items.last().cloned()) else {
            event.prevent_default();
            return;
        };
        let index = active_element(&handle).and_then(|current| {
            items
                .iter()
                .position(|item| same_node(&handle, item, &current))
        });
        let target = match (index, event.shift) {
            (None, false) => Some(first),
            (None, true) => Some(last),
            (Some(0), true) => Some(last),
            (Some(i), false) if i + 1 == items.len() => Some(first),
            _ => None,
        };
        if let Some(target) = target {
            event.prevent_default();
            focus(&handle, &target);
        }
    });
}

/// Moves focus to `node` each time `open` becomes true, so the opened content is reached first.
/// Dialogs and sheets share it.
pub(crate) fn focus_when_opened<R: Renderer>(r: &Shared<R>, node: &R::Node, open: Signal<bool>) {
    let (r, node) = (Shared::clone(r), node.clone());
    effect(move || {
        if open.get() {
            focus(&r, &node);
        }
    });
}

/// Runs `close` when Escape is pressed while `open` is true, and stops the browser's default
/// Escape action. Dialogs and sheets share it.
pub(crate) fn close_on_escape<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    open: Signal<bool>,
    close: Box<dyn FnMut()>,
) {
    close_on_escape_while(r, node, open, || true, close);
}

/// Like [`close_on_escape`], but Escape closes only while `may_close` returns true. A stacked
/// dialog uses it, so that only the innermost dialog reacts.
pub(crate) fn close_on_escape_while<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    open: Signal<bool>,
    may_close: impl Fn() -> bool + 'static,
    mut close: Box<dyn FnMut()>,
) {
    add_key_listener(r, node, move |event: &KeyEvent| {
        if event.key == "Escape" && open.get() && may_close() {
            event.prevent_default();
            close();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{create_text, mount};
    use std::cell::Cell;
    use std::rc::Rc;

    fn body() -> Slot<RecordingRenderer> {
        Slot::new(|r| create_text(r, "body"))
    }

    #[test]
    fn is_a_modal_dialog_named_by_its_title() {
        let open = Signal::new(true);
        let m = mount(
            |r| dialog(r, DialogProps::new("dlg", "Delete file", open), &body()),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("dialog"));
        assert_eq!(r.attr(m.root, "aria-modal"), Some("true"));
        assert_eq!(r.attr(m.root, "aria-labelledby"), Some("dlg-title"));
        let heading: RecordedNode = r.children(m.root)[0];
        assert_eq!(r.attr(heading, "id"), Some("dlg-title"));
        assert_eq!(r.text(r.children(heading)[0]), Some("Delete file"));
    }

    #[test]
    fn open_state_drives_visibility_and_the_is_open_class() {
        let open = Signal::new(false);
        let m = mount(
            |r| dialog(r, DialogProps::new("dlg", "Title", open), &body()),
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-hidden"),
            Some("true")
        );
        assert!(!m.renderer.borrow().has_class(m.root, "is-open"));
        open.set(true);
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-hidden"),
            Some("false")
        );
        assert!(m.renderer.borrow().has_class(m.root, "is-open"));
    }

    #[test]
    fn escape_while_open_calls_on_close() {
        let open = Signal::new(true);
        let closes = Rc::new(Cell::new(0));
        let seen = Rc::clone(&closes);
        let m = mount(
            |r| {
                let props = DialogProps::new("dlg", "Title", open)
                    .on_close(move || seen.set(seen.get() + 1));
                dialog(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        assert_eq!(closes.get(), 0);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Escape");
        assert_eq!(closes.get(), 1);
    }

    #[test]
    fn escape_while_closed_does_nothing() {
        let open = Signal::new(false);
        let closes = Rc::new(Cell::new(0));
        let seen = Rc::clone(&closes);
        let m = mount(
            |r| {
                let props = DialogProps::new("dlg", "Title", open)
                    .on_close(move || seen.set(seen.get() + 1));
                dialog(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire_key(&m.renderer, m.root, "Escape");
        assert_eq!(closes.get(), 0);
    }

    #[test]
    fn backdrop_is_a_hidden_sibling_before_the_dialog_and_a_press_closes_it() {
        let open = Signal::new(true);
        let closes = Rc::new(Cell::new(0));
        let seen = Rc::clone(&closes);
        let m = mount(
            |r| {
                let props = DialogProps::new("dlg", "Title", open)
                    .on_close(move || seen.set(seen.get() + 1))
                    .backdrop(true);
                dialog(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        let (backdrop, panel) = {
            let r = m.renderer.borrow();
            (r.children(m.root)[0], r.children(m.root)[1])
        };
        let r = m.renderer.borrow();
        assert!(crate::util::has_class_attr(&r, backdrop, "penoos-backdrop"));
        assert_eq!(r.attr(backdrop, "aria-hidden"), Some("true"));
        assert_eq!(r.attr(panel, "role"), Some("dialog"));
        drop(r);

        RecordingRenderer::fire(&m.renderer, backdrop, "click");
        assert_eq!(closes.get(), 1);

        open.set(false);
        assert!(m.renderer.borrow().attr(backdrop, "hidden").is_some());
    }

    #[test]
    fn opening_moves_focus_to_the_dialog() {
        let open = Signal::new(false);
        let m = mount(
            |r| dialog(r, DialogProps::new("dlg", "Title", open), &body()),
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().focused(), None);
        open.set(true);
        assert_eq!(m.renderer.borrow().focused(), Some(m.root));
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), Some("-1"));
    }

    #[test]
    fn escape_prevents_the_default_action_only_when_it_closes() {
        let open = Signal::new(true);
        let m = mount(
            |r| {
                let props = DialogProps::new("dlg", "Title", open).on_close(|| {});
                dialog(r, props, &body())
            },
            RecordingRenderer::new(),
        );
        let escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &escape);
        assert!(escape.is_default_prevented());

        let enter = KeyEvent::new("Enter");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &enter);
        assert!(!enter.is_default_prevented());

        open.set(false);
        let closed_escape = KeyEvent::new("Escape");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &closed_escape);
        assert!(!closed_escape.is_default_prevented());
    }

    /// A trigger button, then a dialog whose body holds two buttons. Returns the mounted tree.
    fn trigger_and_dialog(open: Signal<bool>) -> penoos_ui_view::Mounted<RecordingRenderer> {
        use penoos_ui_view::{append_child, create_element};
        mount(
            move |r| {
                let wrap = create_element(r, "div");
                let trigger = create_element(r, "button");
                append_child(r, &wrap, &trigger);
                let body = Slot::new(|r| {
                    let inner = create_element(r, "div");
                    for _ in 0..2 {
                        let button = create_element(r, "button");
                        append_child(r, &inner, &button);
                    }
                    inner
                });
                let dlg = dialog(r, DialogProps::new("dlg", "Title", open), &body);
                append_child(r, &wrap, &dlg);
                wrap
            },
            RecordingRenderer::new(),
        )
    }

    /// The dialog root and its two body buttons.
    fn dialog_parts(
        m: &penoos_ui_view::Mounted<RecordingRenderer>,
    ) -> (RecordedNode, Vec<RecordedNode>) {
        let r = m.renderer.borrow();
        let dlg = r.children(m.root)[1];
        let body = r.children(dlg)[1];
        (dlg, r.children(body).to_vec())
    }

    fn press_tab(
        m: &penoos_ui_view::Mounted<RecordingRenderer>,
        node: RecordedNode,
        shift: bool,
    ) -> bool {
        let mut key = KeyEvent::new("Tab");
        key.shift = shift;
        RecordingRenderer::fire_key_event(&m.renderer, node, &key);
        key.is_default_prevented()
    }

    #[test]
    fn tab_from_the_last_control_wraps_to_the_first() {
        let m = trigger_and_dialog(Signal::new(true));
        let (dlg, buttons) = dialog_parts(&m);
        penoos_ui_view::focus(&m.renderer, &buttons[1]);
        assert!(press_tab(&m, dlg, false));
        assert_eq!(m.renderer.borrow().focused(), Some(buttons[0]));
    }

    #[test]
    fn shift_tab_from_the_first_control_wraps_to_the_last() {
        let m = trigger_and_dialog(Signal::new(true));
        let (dlg, buttons) = dialog_parts(&m);
        penoos_ui_view::focus(&m.renderer, &buttons[0]);
        assert!(press_tab(&m, dlg, true));
        assert_eq!(m.renderer.borrow().focused(), Some(buttons[1]));
    }

    #[test]
    fn tab_between_controls_is_left_to_the_browser() {
        let m = trigger_and_dialog(Signal::new(true));
        let (dlg, buttons) = dialog_parts(&m);
        penoos_ui_view::focus(&m.renderer, &buttons[0]);
        assert!(!press_tab(&m, dlg, false));
        assert_eq!(m.renderer.borrow().focused(), Some(buttons[0]));
    }

    #[test]
    fn closing_returns_focus_to_the_trigger() {
        let open = Signal::new(false);
        let m = trigger_and_dialog(open);
        let trigger = m.renderer.borrow().children(m.root)[0];
        penoos_ui_view::focus(&m.renderer, &trigger);
        open.set(true);
        let (dlg, _) = dialog_parts(&m);
        assert_eq!(m.renderer.borrow().focused(), Some(dlg));
        open.set(false);
        assert_eq!(m.renderer.borrow().focused(), Some(trigger));
    }

    #[test]
    fn a_press_outside_closes_the_dialog_and_a_press_inside_does_not() {
        use penoos_ui_platform::fake::FakePointer;

        let open = Signal::new(true);
        let closes = Rc::new(Cell::new(0));
        let seen = Rc::clone(&closes);
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let props = DialogProps::new("dlg", "Title", open)
            .on_close(move || {
                seen.set(seen.get() + 1);
                open.set(false);
            })
            .close_on_outside_press(pointer.clone());
        let m = mount(|r| dialog(r, props, &body()), RecordingRenderer::new());
        let outside = m.renderer.borrow_mut().create_element("div");

        pointer.press(0.0, 0.0, m.root);
        assert_eq!(
            closes.get(),
            0,
            "a press on the dialog itself keeps it open"
        );
        pointer.press(0.0, 0.0, outside);
        assert_eq!(closes.get(), 1);
        assert!(!open.get());
        pointer.press(0.0, 0.0, outside);
        assert_eq!(closes.get(), 1, "a closed dialog does not close again");
    }

    #[test]
    fn focus_that_moves_outside_an_open_dialog_returns_to_it() {
        use penoos_ui_platform::fake::FakePointer;
        use penoos_ui_view::focus;

        let open = Signal::new(true);
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let props = DialogProps::new("d", "Title", open)
            .on_close(|| {})
            .close_on_outside_press(pointer.clone());
        let m = mount(|r| dialog(r, props, &body()), RecordingRenderer::new());
        let outside = m.renderer.borrow_mut().create_element("button");
        focus(&m.renderer, &outside);

        pointer.focus_moved_to(outside);
        assert_eq!(active_element(&m.renderer), Some(m.root));
    }

    #[test]
    fn focus_moving_outside_a_popover_closes_it_without_moving_focus() {
        use penoos_ui_platform::fake::FakePointer;

        let open = Signal::new(true);
        let pointer = Rc::new(FakePointer::<RecordedNode>::new());
        let m = mount(
            |r| {
                let trigger = Slot::new(|r| create_text(r, "trigger"));
                crate::popover::popover_closing_outside(r, open, &trigger, &body(), pointer.clone())
            },
            RecordingRenderer::new(),
        );
        let outside = m.renderer.borrow_mut().create_element("button");

        pointer.focus_moved_to(outside);
        assert!(!open.get());
    }

    /// Two dialogs that share `stack`: `a` is open from the start, and `b` starts closed. The
    /// dialog roots are the first and second children of the returned node.
    fn stacked_pair(
        stack: &DialogStack,
        a_open: Signal<bool>,
        b_open: Signal<bool>,
        a_closes: Rc<Cell<u32>>,
        b_closes: Rc<Cell<u32>>,
    ) -> penoos_ui_view::Mounted<RecordingRenderer> {
        use penoos_ui_view::{append_child, create_element};
        let (stack_a, stack_b) = (stack.clone(), stack.clone());
        mount(
            move |r| {
                let wrap = create_element(r, "div");
                let a_seen = Rc::clone(&a_closes);
                let a = dialog(
                    r,
                    DialogProps::new("a", "A", a_open)
                        .on_close(move || a_seen.set(a_seen.get() + 1))
                        .stack(stack_a.clone()),
                    &body(),
                );
                let b_seen = Rc::clone(&b_closes);
                let b = dialog(
                    r,
                    DialogProps::new("b", "B", b_open)
                        .on_close(move || {
                            b_seen.set(b_seen.get() + 1);
                            b_open.set(false);
                        })
                        .stack(stack_b.clone()),
                    &body(),
                );
                append_child(r, &wrap, &a);
                append_child(r, &wrap, &b);
                wrap
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn escape_closes_only_the_innermost_dialog_of_a_stack() {
        let stack = DialogStack::new();
        let (a_open, b_open) = (Signal::new(true), Signal::new(false));
        let (a_closes, b_closes) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let m = stacked_pair(
            &stack,
            a_open,
            b_open,
            Rc::clone(&a_closes),
            Rc::clone(&b_closes),
        );
        let (a, b) = {
            let r = m.renderer.borrow();
            (r.children(m.root)[0], r.children(m.root)[1])
        };
        assert_eq!(stack.depth(), 1);

        b_open.set(true);
        assert_eq!(stack.depth(), 2);
        RecordingRenderer::fire_key(&m.renderer, a, "Escape");
        assert_eq!(a_closes.get(), 0, "a is not the innermost dialog");

        RecordingRenderer::fire_key(&m.renderer, b, "Escape");
        assert_eq!(b_closes.get(), 1);
        assert!(a_open.get());
        assert_eq!(stack.depth(), 1);

        RecordingRenderer::fire_key(&m.renderer, a, "Escape");
        assert_eq!(a_closes.get(), 1, "a is the innermost again");
    }

    #[test]
    fn closing_a_dialog_opened_from_another_returns_focus_through_the_stack() {
        use penoos_ui_view::{append_child, create_element, focus};
        let stack = DialogStack::new();
        let (a_open, b_open) = (Signal::new(true), Signal::new(false));
        let stack_b = stack.clone();
        let m = mount(
            move |r| {
                let wrap = create_element(r, "div");
                let a_body = Slot::new(|r| create_element(r, "button"));
                let a = dialog(
                    r,
                    DialogProps::new("a", "A", a_open).stack(stack.clone()),
                    &a_body,
                );
                let b = dialog(
                    r,
                    DialogProps::new("b", "B", b_open).stack(stack_b.clone()),
                    &body(),
                );
                append_child(r, &wrap, &a);
                append_child(r, &wrap, &b);
                wrap
            },
            RecordingRenderer::new(),
        );
        let (b, a_button) = {
            let r = m.renderer.borrow();
            let a = r.children(m.root)[0];
            (r.children(m.root)[1], r.children(a)[1])
        };
        focus(&m.renderer, &a_button);

        b_open.set(true);
        assert_eq!(m.renderer.borrow().focused(), Some(b));
        b_open.set(false);
        assert_eq!(m.renderer.borrow().focused(), Some(a_button));
    }
}
