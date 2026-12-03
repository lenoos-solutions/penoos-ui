//! Media queries as signals: the Penoos `use_media_query`, and the responsive helpers built on it.
//!
//! The platform supplies a [`MediaSource`]. On the web it wraps `matchMedia`, in tests it is
//! [`FakeMedia`]. [`use_media_query`] turns a query into a signal that follows the source, and
//! removes its listener when the scope is disposed.
//!
//! [`ThemeProvider::follow_system`] and [`LayoutProvider::follow_media`] connect the providers to
//! the source, so dark mode and the form factor follow the device with no polling.
//! [`Responsive`] picks one value per form factor, and [`layout_switch`] builds a different view
//! per form factor. The view that is not shown is not built.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{Branch, Renderer, Shared, switch};

use crate::layout::{FormFactor, LayoutProvider};
use crate::theme::ThemeProvider;

/// Stops listening when called.
pub type Unsubscribe = Box<dyn FnOnce()>;

/// Where media query answers come from.
pub trait MediaSource: 'static {
    /// Returns whether `query` matches now.
    fn matches(&self, query: &str) -> bool;
    /// Calls `on_change` with the new answer whenever `query` flips. Calling the returned
    /// function stops it.
    fn listen(&self, query: &str, on_change: Box<dyn FnMut(bool)>) -> Unsubscribe;
}

/// A signal that is true while `query` matches. Inside a scope the listener is removed when the
/// scope is disposed.
pub fn use_media_query(source: &Rc<dyn MediaSource>, query: &str) -> Signal<bool> {
    let signal = Signal::new(source.matches(query));
    let unsubscribe = source.listen(query, Box::new(move |matches| signal.set(matches)));
    // Outside a scope nothing disposes the listener, so it lives as long as the source does.
    let _ = penoos_ui_reactive::on_cleanup(unsubscribe);
    signal
}

type Listener = (u64, String, Rc<RefCell<Box<dyn FnMut(bool)>>>);

/// A media source for tests. Set an answer with [`FakeMedia::set`], and listeners are called.
#[derive(Default)]
pub struct FakeMedia {
    answers: RefCell<HashMap<String, bool>>,
    listeners: RefCell<Vec<Listener>>,
    next: RefCell<u64>,
}

impl FakeMedia {
    /// A source where every query is false.
    pub fn new() -> Rc<Self> {
        Rc::new(Self::default())
    }

    /// Sets the answer for `query` and tells its listeners.
    pub fn set(&self, query: &str, matches: bool) {
        self.answers.borrow_mut().insert(query.to_owned(), matches);
        let listeners: Vec<_> = self
            .listeners
            .borrow()
            .iter()
            .filter(|(_, q, _)| q == query)
            .map(|(_, _, f)| Rc::clone(f))
            .collect();
        for listener in listeners {
            (listener.borrow_mut())(matches);
        }
    }

    /// The number of listeners that are still attached.
    pub fn listener_count(&self) -> usize {
        self.listeners.borrow().len()
    }
}

/// `FakeMedia` is shared through an `Rc`, so the trait is implemented on the `Rc`.
impl MediaSource for Rc<FakeMedia> {
    fn matches(&self, query: &str) -> bool {
        self.answers.borrow().get(query).copied().unwrap_or(false)
    }

    fn listen(&self, query: &str, on_change: Box<dyn FnMut(bool)>) -> Unsubscribe {
        let id = {
            let mut next = self.next.borrow_mut();
            *next += 1;
            *next
        };
        self.listeners
            .borrow_mut()
            .push((id, query.to_owned(), Rc::new(RefCell::new(on_change))));
        let media = Rc::clone(self);
        Box::new(move || media.listeners.borrow_mut().retain(|(l, _, _)| *l != id))
    }
}

/// The query for the dark system theme.
pub const PREFERS_DARK: &str = "(prefers-color-scheme: dark)";
/// The query that matches from the medium breakpoint up (600 px).
pub const MIN_MEDIUM: &str = "(min-width: 600px)";
/// The query that matches from the expanded breakpoint up (840 px).
pub const MIN_EXPANDED: &str = "(min-width: 840px)";

impl ThemeProvider {
    /// Keeps the system preference in step with `(prefers-color-scheme: dark)`.
    pub fn follow_system(&self, source: &Rc<dyn MediaSource>) {
        let signal = use_media_query(source, PREFERS_DARK);
        let theme = *self;
        penoos_ui_reactive::effect(move || theme.set_system_dark(signal.get()));
    }
}

impl LayoutProvider {
    /// Keeps the form factor in step with the width breakpoints (600 px and 840 px).
    pub fn follow_media(&self, source: &Rc<dyn MediaSource>) {
        let medium = use_media_query(source, MIN_MEDIUM);
        let expanded = use_media_query(source, MIN_EXPANDED);
        let layout = *self;
        penoos_ui_reactive::effect(move || {
            let width = if expanded.get() {
                840.0
            } else if medium.get() {
                600.0
            } else {
                0.0
            };
            layout.set_width(width);
        });
    }
}

/// One value per form factor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Responsive<T> {
    /// The value on compact widths.
    pub compact: T,
    /// The value on medium widths. It defaults to the compact value.
    pub medium: T,
    /// The value on expanded widths. It defaults to the medium value.
    pub expanded: T,
}

impl<T: Copy> Responsive<T> {
    /// The same value everywhere.
    pub fn all(value: T) -> Self {
        Self {
            compact: value,
            medium: value,
            expanded: value,
        }
    }

    /// Mobile first: `compact` everywhere, then `medium` from 600 px, then `expanded` from 840 px.
    pub fn new(compact: T, medium: Option<T>, expanded: Option<T>) -> Self {
        let medium = medium.unwrap_or(compact);
        Self {
            compact,
            medium,
            expanded: expanded.unwrap_or(medium),
        }
    }

    /// The value for a form factor.
    pub fn at(&self, factor: FormFactor) -> T {
        match factor {
            FormFactor::Compact => self.compact,
            FormFactor::Medium => self.medium,
            FormFactor::Expanded => self.expanded,
        }
    }

    /// The value for the layout's current form factor. Reading it in an effect subscribes.
    pub fn pick(&self, layout: &LayoutProvider) -> T {
        self.at(layout.form_factor())
    }
}

/// Builds a different view per form factor inside `parent`. Only the view for the current form
/// factor exists, and a form factor change swaps it. `medium` and `expanded` fall back to the
/// nearest smaller view when they are `None`.
pub fn layout_switch<R: Renderer>(
    r: &Shared<R>,
    parent: &R::Node,
    layout: &LayoutProvider,
    compact: Branch<R>,
    medium: Option<Branch<R>>,
    expanded: Option<Branch<R>>,
) {
    // Branch 0 is compact. The others are added only when given, and `index_for` maps a form
    // factor to the last view that is at or below it.
    let mut branches = vec![compact];
    let medium_index = medium.map(|b| {
        branches.push(b);
        branches.len() - 1
    });
    let expanded_index = expanded.map(|b| {
        branches.push(b);
        branches.len() - 1
    });
    let layout = *layout;
    switch(
        r,
        parent,
        move || {
            Some(match layout.form_factor() {
                FormFactor::Compact => 0,
                FormFactor::Medium => medium_index.unwrap_or(0),
                FormFactor::Expanded => expanded_index.or(medium_index).unwrap_or(0),
            })
        },
        branches,
    );
}
