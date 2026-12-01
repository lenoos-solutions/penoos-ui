//! Dropzone: a labelled area that opens a file picker on activation and takes dropped files.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The visible text and the accessible name. |
//! | `accept` | any type | Accepted types, such as `image/*,.pdf`. Written to `data-accept` for the platform layer. |
//! | `disabled` | `false` | Reactive. Sets `aria-disabled`, leaves the tab order, and ignores activation. |
//! | `drag_over` | `false` | Reactive. Toggles `is-drag-over` while a file hovers over the area. |
//! | `on_activate` | none | Runs on click, Enter, or Space. The handler opens the file picker. |
//! | `files` | none | A `Signal<Vec<DroppedFile>>`. Accepted files are appended to it, and each file is listed with its name and an optional `progress` bar. |
//! | `incoming` | none | A `Signal<Vec<FileCandidate>>` that the platform layer sets with the files from a drop or the picker. Each candidate is validated once per set. |
//! | `max_bytes` | none | Rejects a candidate larger than this. |
//! | `allowed_types` | none | Rejects a candidate that matches none of these: a MIME type, a wildcard such as `image/*`, or an extension such as `.pdf`. |
//! | `on_reject` | none | Runs with the [`Rejection`]s of a set of candidates. The rejections are also listed under the dropzone. |
//!
//! Accessibility: a `role="button"` that is focusable unless disabled. Enter and Space activate it
//! like a native button. The file list and the error list sit inside the button, so their text is
//! read as part of it. Platform step: the browser's file drop and file picker are handled by the
//! platform layer, which reads `data-accept`, sets `drag_over`, and sets `incoming`.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_reactive::{effect, untrack, Signal};
use penoos_view::{
    add_key_listener, add_listener, append_child, create_text, for_each, set_class, set_text,
    KeyEvent, Prop, Renderer, Shared,
};

use crate::util::{aria_bool, bind, bind_attr, el, html_bool, text_in};

/// A file offered to a dropzone by the platform layer.
#[derive(Clone)]
pub struct FileCandidate {
    /// The file name, such as `photo.png`.
    pub name: String,
    /// The size in bytes.
    pub size: u64,
    /// The MIME type, such as `image/png`. It may be empty when the browser does not know it.
    pub mime: String,
    /// The upload progress from 0 to 1, when the host tracks it. It is copied to the accepted file.
    pub progress: Option<Signal<f64>>,
}

/// A file the dropzone accepted, as listed in its `files` signal.
pub struct DroppedFile {
    /// The file name.
    pub name: String,
    /// The upload progress from 0 to 1. The list shows a progress bar when it is set.
    pub progress: Option<Signal<f64>>,
}

/// A candidate that the dropzone rejected, with the reason in `message`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection {
    /// The name of the rejected file.
    pub name: String,
    /// Why it was rejected, in words the user can read.
    pub message: String,
}

/// The client-side checks that a candidate must pass.
#[derive(Default)]
struct Rules {
    max_bytes: Option<u64>,
    allowed: Vec<String>,
}

impl Rules {
    fn check(&self, file: &FileCandidate) -> Result<(), String> {
        if let Some(max) = self.max_bytes {
            if file.size > max {
                return Err(format!("{} is larger than {max} bytes", file.name));
            }
        }
        if !self.allowed.is_empty() && !self.allowed.iter().any(|t| matches_type(t, file)) {
            return Err(format!("{} is not an accepted type", file.name));
        }
        Ok(())
    }
}

/// Whether `file` matches one accepted type. A pattern is `*/*`, a wildcard such as `image/*`, a
/// full MIME type, or an extension that starts with a dot.
fn matches_type(pattern: &str, file: &FileCandidate) -> bool {
    let pattern = pattern.trim().to_ascii_lowercase();
    if pattern == "*/*" {
        return true;
    }
    if pattern.starts_with('.') {
        return file.name.to_ascii_lowercase().ends_with(&pattern);
    }
    let mime = file.mime.to_ascii_lowercase();
    match pattern.strip_suffix("/*") {
        Some(major) => mime.split('/').next() == Some(major),
        None => mime == pattern,
    }
}

/// The handler that receives the rejected candidates of a set.
type RejectHandler = Box<dyn FnMut(&[Rejection])>;

/// The props of [`dropzone`].
pub struct DropzoneProps {
    label: String,
    accept: Option<String>,
    disabled: Option<Prop<bool>>,
    drag_over: Option<Prop<bool>>,
    on_activate: Option<Box<dyn FnMut()>>,
    files: Option<Signal<Vec<DroppedFile>>>,
    incoming: Option<Signal<Vec<FileCandidate>>>,
    max_bytes: Option<u64>,
    allowed: Vec<String>,
    on_reject: Option<RejectHandler>,
}

impl DropzoneProps {
    /// Props for a dropzone with a visible `label`.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            accept: None,
            disabled: None,
            drag_over: None,
            on_activate: None,
            files: None,
            incoming: None,
            max_bytes: None,
            allowed: Vec::new(),
            on_reject: None,
        }
    }

    /// Sets the accepted file types, such as `image/*,.pdf`.
    #[must_use]
    pub fn accept(mut self, types: &str) -> Self {
        self.accept = Some(types.to_owned());
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Binds the drag-over state to the parent's signal.
    #[must_use]
    pub fn drag_over(mut self, drag_over: Signal<bool>) -> Self {
        self.drag_over = Some(Prop::new(drag_over));
        self
    }

    /// Sets the activation handler, which opens the file picker.
    #[must_use]
    pub fn on_activate(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_activate = Some(Box::new(handler));
        self
    }

    /// Lists the accepted files in `files`. The dropzone appends each accepted candidate to it.
    #[must_use]
    pub fn files(mut self, files: Signal<Vec<DroppedFile>>) -> Self {
        self.files = Some(files);
        self
    }

    /// Validates the candidates that the platform layer sets in `incoming`. Each set is checked
    /// once, so the host should set a new list for each drop or pick.
    #[must_use]
    pub fn incoming(mut self, incoming: Signal<Vec<FileCandidate>>) -> Self {
        self.incoming = Some(incoming);
        self
    }

    /// Rejects a file larger than `bytes`.
    #[must_use]
    pub fn max_bytes(mut self, bytes: u64) -> Self {
        self.max_bytes = Some(bytes);
        self
    }

    /// Accepts only files that match one of `types`. A type is a MIME type such as `application/pdf`,
    /// a wildcard such as `image/*`, or an extension such as `.pdf`.
    #[must_use]
    pub fn allowed_types(mut self, types: &[&str]) -> Self {
        self.allowed = types.iter().map(|t| (*t).to_owned()).collect();
        self
    }

    /// Runs `handler` with the rejections of each set of candidates that has any.
    #[must_use]
    pub fn on_reject(mut self, handler: impl FnMut(&[Rejection]) + 'static) -> Self {
        self.on_reject = Some(Box::new(handler));
        self
    }
}

/// Builds a dropzone.
pub fn dropzone<R: Renderer>(r: &Shared<R>, props: DropzoneProps) -> R::Node {
    let DropzoneProps {
        label,
        accept,
        disabled,
        drag_over,
        on_activate,
        files,
        incoming,
        max_bytes,
        allowed,
        on_reject,
    } = props;
    let node = el(
        r,
        "div",
        &[
            ("role", "button"),
            ("class", "penoos-dropzone"),
            ("aria-label", &label),
        ],
    );
    if let Some(types) = &accept {
        penoos_view::set_attribute(r, &node, "data-accept", types);
    }
    let text = el(r, "span", &[("class", "penoos-dropzone__label")]);
    text_in(r, &text, &label);
    penoos_view::append_child(r, &node, &text);

    let is_disabled = move || disabled.is_some_and(|d| d.get());
    bind_attr(r, &node, "aria-disabled", move || aria_bool(is_disabled()));
    bind_attr(r, &node, "tabindex", move || {
        (!is_disabled()).then(|| "0".to_owned())
    });
    bind(r, &node, move |r, node| {
        set_class(r, node, "is-drag-over", drag_over.is_some_and(|d| d.get()));
    });

    let handler = Rc::new(RefCell::new(on_activate.unwrap_or_else(|| Box::new(|| {}))));
    let by_click = Rc::clone(&handler);
    add_listener(
        r,
        &node,
        "click",
        Box::new(move || {
            if !untrack(is_disabled) {
                run(&by_click);
            }
        }),
    );
    add_key_listener(r, &node, move |event: &KeyEvent| {
        if matches!(event.key.as_str(), "Enter" | " ") && !untrack(is_disabled) {
            event.prevent_default();
            run(&handler);
        }
    });

    let errors: Signal<Vec<String>> = Signal::new(Vec::new());
    if let Some(files) = files {
        let list = el(r, "ul", &[("class", "penoos-dropzone__files")]);
        for_each(
            r,
            &list,
            move || (0..files.with(Vec::len)).collect::<Vec<usize>>(),
            |i: &usize| *i,
            move |r, i: &usize| file_row(r, files, *i),
        );
        append_child(r, &node, &list);
    }
    let error_list = el(
        r,
        "ul",
        &[("class", "penoos-dropzone__errors"), ("role", "alert")],
    );
    for_each(
        r,
        &error_list,
        move || (0..errors.with(Vec::len)).collect::<Vec<usize>>(),
        |i: &usize| *i,
        move |r, i: &usize| error_row(r, errors, *i),
    );
    bind_attr(r, &error_list, "hidden", move || {
        html_bool(errors.with(Vec::is_empty))
    });
    append_child(r, &node, &error_list);

    if let Some(incoming) = incoming {
        let rules = Rules { max_bytes, allowed };
        let handler = on_reject.map(|handler| Rc::new(RefCell::new(handler)));
        effect(move || {
            let mut rejected = Vec::new();
            for candidate in incoming.get() {
                match rules.check(&candidate) {
                    Ok(()) => {
                        if let Some(files) = files {
                            let accepted = DroppedFile {
                                name: candidate.name,
                                progress: candidate.progress,
                            };
                            files.update(|list| list.push(accepted));
                        }
                    }
                    Err(message) => rejected.push(Rejection {
                        name: candidate.name,
                        message,
                    }),
                }
            }
            errors.set(rejected.iter().map(|r| r.message.clone()).collect());
            if !rejected.is_empty() {
                if let Some(handler) = &handler {
                    (handler.borrow_mut())(&rejected);
                }
            }
        });
    }
    node
}

/// One row of the file list: the file's name and, when the file has one, its progress bar.
fn file_row<R: Renderer>(r: &Shared<R>, files: Signal<Vec<DroppedFile>>, index: usize) -> R::Node {
    let row = el(r, "li", &[("class", "penoos-dropzone__file")]);
    let name = el(r, "span", &[("class", "penoos-dropzone__file-name")]);
    let name_text = create_text(r, "");
    append_child(r, &name, &name_text);
    bind(r, &name_text, move |r, node| {
        let text = files.with(|list| {
            list.get(index)
                .map(|file| file.name.clone())
                .unwrap_or_default()
        });
        set_text(r, node, &text);
    });
    append_child(r, &row, &name);

    let current = move || files.with(|list| list.get(index).and_then(|file| file.progress));
    let progress = el(r, "progress", &[("max", "1")]);
    bind_attr(r, &progress, "hidden", move || {
        html_bool(current().is_none())
    });
    bind_attr(r, &progress, "value", move || {
        current().map(|progress| progress.get().to_string())
    });
    append_child(r, &row, &progress);
    row
}

/// One row of the error list.
fn error_row<R: Renderer>(r: &Shared<R>, errors: Signal<Vec<String>>, index: usize) -> R::Node {
    let item = el(r, "li", &[("class", "penoos-dropzone__error")]);
    let text = create_text(r, "");
    append_child(r, &item, &text);
    bind(r, &text, move |r, node| {
        let message = errors.with(|list| list.get(index).cloned().unwrap_or_default());
        set_text(r, node, &message);
    });
    item
}

fn run(handler: &RefCell<Box<dyn FnMut()>>) {
    let mut call = handler.borrow_mut();
    call();
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::mount;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use std::cell::Cell;

    fn counter() -> (Rc<Cell<u32>>, impl FnMut() + 'static) {
        let count = Rc::new(Cell::new(0));
        let seen = Rc::clone(&count);
        (count, move || seen.set(seen.get() + 1))
    }

    fn fire_click(m: &penoos_view::Mounted<RecordingRenderer>, node: RecordedNode) {
        RecordingRenderer::fire(&m.renderer, node, "click");
    }

    #[test]
    fn is_a_labelled_button_that_carries_accepted_types() {
        let m = mount(
            |r| dropzone(r, DropzoneProps::new("Drop files").accept("image/*,.pdf")),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("button"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Drop files"));
        assert_eq!(r.attr(m.root, "data-accept"), Some("image/*,.pdf"));
        assert_eq!(r.attr(m.root, "tabindex"), Some("0"));
    }

    #[test]
    fn click_and_enter_or_space_activate_but_other_keys_do_not() {
        let (count, handler) = counter();
        let m = mount(
            |r| dropzone(r, DropzoneProps::new("Upload").on_activate(handler)),
            RecordingRenderer::new(),
        );
        fire_click(&m, m.root);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        RecordingRenderer::fire_key(&m.renderer, m.root, " ");
        RecordingRenderer::fire_key(&m.renderer, m.root, "a");
        assert_eq!(count.get(), 3);
    }

    #[test]
    fn disabled_state_leaves_the_tab_order_and_ignores_activation() {
        let (count, handler) = counter();
        let disabled = Signal::new(true);
        let m = mount(
            |r| {
                dropzone(
                    r,
                    DropzoneProps::new("Upload")
                        .disabled(disabled)
                        .on_activate(handler),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), None);
        assert_eq!(
            m.renderer.borrow().attr(m.root, "aria-disabled"),
            Some("true")
        );
        fire_click(&m, m.root);
        RecordingRenderer::fire_key(&m.renderer, m.root, "Enter");
        assert_eq!(count.get(), 0);

        disabled.set(false);
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), Some("0"));
        assert_eq!(m.renderer.borrow().attr(m.root, "aria-disabled"), None);
        fire_click(&m, m.root);
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn drag_over_state_toggles_its_class() {
        let drag_over = Signal::new(false);
        let m = mount(
            |r| dropzone(r, DropzoneProps::new("Upload").drag_over(drag_over)),
            RecordingRenderer::new(),
        );
        assert!(!m.renderer.borrow().has_class(m.root, "is-drag-over"));
        drag_over.set(true);
        assert!(m.renderer.borrow().has_class(m.root, "is-drag-over"));
    }

    #[test]
    fn enter_and_space_prevent_the_default_action_only_when_enabled() {
        let disabled = Signal::new(false);
        let m = mount(
            |r| dropzone(r, DropzoneProps::new("Upload").disabled(disabled)),
            RecordingRenderer::new(),
        );
        let space = KeyEvent::new(" ");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &space);
        assert!(space.is_default_prevented());

        let other = KeyEvent::new("a");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &other);
        assert!(!other.is_default_prevented());

        disabled.set(true);
        let enter = KeyEvent::new("Enter");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &enter);
        assert!(!enter.is_default_prevented());
    }

    fn candidate(name: &str, size: u64, mime: &str) -> FileCandidate {
        FileCandidate {
            name: name.to_owned(),
            size,
            mime: mime.to_owned(),
            progress: None,
        }
    }

    /// The `li` rows among the children of `node`.
    fn rows(m: &penoos_view::Mounted<RecordingRenderer>, node: RecordedNode) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        r.children(node)
            .iter()
            .copied()
            .filter(|child| r.tag(*child) == Some("li"))
            .collect()
    }

    fn texts(m: &penoos_view::Mounted<RecordingRenderer>, node: RecordedNode) -> Vec<String> {
        let r = m.renderer.borrow();
        r.children(node)
            .iter()
            .filter(|child| r.tag(**child) == Some("li"))
            .map(|row| r.text(r.children(*row)[0]).unwrap_or_default().to_owned())
            .collect()
    }

    /// A dropzone with a file list, an incoming signal, and the given rules. Its children are the
    /// label, the file list, and the error list.
    fn listed(
        rules: DropzoneProps,
    ) -> (
        penoos_view::Mounted<RecordingRenderer>,
        Signal<Vec<DroppedFile>>,
        Signal<Vec<FileCandidate>>,
    ) {
        let files = Signal::new(Vec::new());
        let incoming = Signal::new(Vec::new());
        let props = rules.files(files).incoming(incoming);
        let m = mount(move |r| dropzone(r, props), RecordingRenderer::new());
        (m, files, incoming)
    }

    #[test]
    fn accepted_files_are_listed_with_a_progress_bar_that_follows_the_signal() {
        let (m, _, incoming) = listed(DropzoneProps::new("Upload"));
        let progress = Signal::new(0.5);
        let mut file = candidate("a.png", 10, "image/png");
        file.progress = Some(progress);
        incoming.set(vec![file, candidate("b.txt", 10, "text/plain")]);

        let list = m.renderer.borrow().children(m.root)[1];
        let names: Vec<String> = rows(&m, list)
            .iter()
            .map(|row| {
                let r = m.renderer.borrow();
                r.text(r.children(r.children(*row)[0])[0])
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        assert_eq!(names, ["a.png", "b.txt"]);
        let bar = m.renderer.borrow().children(rows(&m, list)[0])[1];
        assert_eq!(m.renderer.borrow().attr(bar, "value"), Some("0.5"));
        assert_eq!(m.renderer.borrow().attr(bar, "hidden"), None);
        progress.set(1.0);
        assert_eq!(m.renderer.borrow().attr(bar, "value"), Some("1"));

        let no_bar = m.renderer.borrow().children(rows(&m, list)[1])[1];
        assert_eq!(m.renderer.borrow().attr(no_bar, "hidden"), Some(""));
    }

    #[test]
    fn rejected_candidates_are_reported_and_listed_as_errors() {
        let reported = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&reported);
        let (m, files, incoming) = listed(
            DropzoneProps::new("Upload")
                .max_bytes(100)
                .allowed_types(&["image/*", ".pdf"])
                .on_reject(move |rejections| seen.borrow_mut().extend_from_slice(rejections)),
        );
        incoming.set(vec![
            candidate("big.png", 200, "image/png"),
            candidate("note.txt", 10, "text/plain"),
            candidate("ok.pdf", 10, "application/pdf"),
            candidate("small.png", 10, "image/png"),
        ]);

        assert_eq!(files.with(Vec::len), 2);
        let errors = m.renderer.borrow().children(m.root)[2];
        assert_eq!(
            texts(&m, errors),
            [
                "big.png is larger than 100 bytes",
                "note.txt is not an accepted type"
            ]
        );
        assert_eq!(reported.borrow().len(), 2);
        assert_eq!(reported.borrow()[0].name, "big.png");
        assert_eq!(m.renderer.borrow().attr(errors, "hidden"), None);
    }

    #[test]
    fn a_set_without_rejections_clears_the_error_list() {
        let (m, _, incoming) = listed(DropzoneProps::new("Upload").max_bytes(5));
        incoming.set(vec![candidate("big.png", 9, "image/png")]);
        let errors = m.renderer.borrow().children(m.root)[2];
        assert_eq!(m.renderer.borrow().attr(errors, "hidden"), None);

        incoming.set(vec![candidate("tiny.png", 1, "image/png")]);
        assert_eq!(m.renderer.borrow().attr(errors, "hidden"), Some(""));
    }

    #[test]
    fn type_patterns_match_wildcards_mime_types_and_extensions() {
        let png = candidate("photo.PNG", 1, "image/png");
        assert!(matches_type("image/*", &png));
        assert!(matches_type("IMAGE/PNG", &png));
        assert!(matches_type("*/*", &png));
        assert!(matches_type(".png", &png));
        assert!(!matches_type("video/*", &png));
        assert!(!matches_type(".pdf", &png));
        assert!(!matches_type("image/jpeg", &png));
    }
}
