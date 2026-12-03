//! The router: reactive current location, navigation with guards, and runtime route changes.
//!
//! Navigation is synchronous: guards run to completion, so a newer navigation can never be
//! overtaken by an older one. Loaders are async and arrive with the SSR work, where pending
//! navigations also become cancellable.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_reactive::{Signal, batch, untrack};

use crate::guard::{Guard, Redirect, RouteContext};
use crate::history::History;
use crate::table::{Resolution, RouteError, RouteSpec, RouteTable, UrlError};
use crate::url::Location;

/// A navigation follows at most this many redirects before it is reported as a loop.
const MAX_REDIRECTS: usize = 10;

/// Where the router is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Current<M> {
    /// The location, as entered.
    pub location: Location,
    /// What the location resolved to.
    pub resolution: Resolution<M>,
}

/// How a navigation ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The navigation committed. The final location may differ from the request after redirects.
    Navigated,
    /// A guard or a leave hook cancelled it. The router stays where it was.
    Cancelled,
    /// `back` or `forward` had nowhere to go.
    NoHistory,
    /// Guards kept redirecting. The router stays where it was.
    RedirectLoop,
}

/// Identifies a registered hook, so it can be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HookId(u64);

type AfterHook = Rc<dyn Fn(&Location, Option<&Location>)>;
type LeaveHook = Rc<dyn Fn(&Location) -> bool>;

enum Kind {
    Push,
    Replace,
    Traverse(i32),
    /// The environment already moved the history.
    External,
}

struct Inner<M: 'static> {
    table: RefCell<RouteTable<M>>,
    history: RefCell<Box<dyn History>>,
    current: Signal<Current<M>>,
    before_each: RefCell<Vec<(HookId, Guard<M>)>>,
    after_each: RefCell<Vec<(HookId, AfterHook)>>,
    leave: RefCell<Vec<(HookId, LeaveHook)>>,
    next_hook: Cell<u64>,
}

/// A router over a route table and a history. Clones share the same state.
pub struct Router<M: Clone + 'static> {
    inner: Rc<Inner<M>>,
}

impl<M: Clone + 'static> Clone for Router<M> {
    fn clone(&self) -> Self {
        Self {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl<M: Clone + 'static> Router<M> {
    /// Creates a router at the history's current location. Guards do not run yet. Call
    /// [`Router::start`] to run them for the first location.
    pub fn new(table: RouteTable<M>, history: impl History) -> Self {
        let location = Location::parse(&history.current());
        let resolution = table.resolve(&location);
        Self {
            inner: Rc::new(Inner {
                table: RefCell::new(table),
                history: RefCell::new(Box::new(history)),
                current: Signal::new(Current {
                    location,
                    resolution,
                }),
                before_each: RefCell::new(Vec::new()),
                after_each: RefCell::new(Vec::new()),
                leave: RefCell::new(Vec::new()),
                next_hook: Cell::new(0),
            }),
        }
    }

    /// Runs the guards for the history's current location, replacing it when redirected.
    pub fn start(&self) -> Outcome {
        let url = self.inner.history.borrow().current();
        self.run(&url, Kind::Replace)
    }

    /// The current location and resolution. Reading it inside an effect subscribes to changes.
    pub fn current(&self) -> Current<M> {
        self.inner.current.get()
    }

    /// The signal behind [`Router::current`], for effects and memos.
    pub fn signal(&self) -> Signal<Current<M>> {
        self.inner.current
    }

    /// Navigates to `target` and adds a history entry. Navigating to the current location
    /// replaces the entry instead of stacking a duplicate.
    pub fn navigate(&self, target: &str) -> Outcome {
        self.run(target, Kind::Push)
    }

    /// Navigates to `target` and replaces the current history entry.
    pub fn replace(&self, target: &str) -> Outcome {
        self.run(target, Kind::Replace)
    }

    /// Goes one entry back, running guards for that location.
    pub fn back(&self) -> Outcome {
        self.traverse(-1)
    }

    /// Goes one entry forward, running guards for that location.
    pub fn forward(&self) -> Outcome {
        self.traverse(1)
    }

    /// Handles a history move made outside the router, such as the browser's back button.
    ///
    /// Guards run for `url`. When one cancels, the move is undone. Call it from the `popstate`
    /// handler with the new location.
    pub fn handle_external(&self, url: &str) -> Outcome {
        let delta = self.inner.history.borrow_mut().sync_external(url);
        let outcome = self.run(url, Kind::External);
        if outcome == Outcome::Cancelled && delta != 0 {
            self.inner.history.borrow_mut().go(-delta);
        }
        outcome
    }

    fn traverse(&self, delta: i32) -> Outcome {
        let target = self.inner.history.borrow().peek(delta);
        match target {
            Some(url) => self.run(&url, Kind::Traverse(delta)),
            None => Outcome::NoHistory,
        }
    }

    /// Returns true when the current path equals `path` or is nested under it.
    ///
    /// Reading it inside an effect subscribes to location changes, so a link can style itself.
    pub fn is_active(&self, path: &str) -> bool {
        let wanted = Location::parse(path);
        let current = self.inner.current.with(|c| c.location.clone());
        let (wanted, have) = (wanted.segments(), current.segments());
        have.starts_with(&wanted)
    }

    /// Returns true when the current path equals `path`.
    pub fn is_exact(&self, path: &str) -> bool {
        let wanted = Location::parse(path).segments();
        self.inner.current.with(|c| c.location.segments()) == wanted
    }

    /// The full path pattern of a route in the current table, or `None` once it was removed.
    pub fn route_path(&self, id: crate::table::RouteId) -> Option<String> {
        self.inner.table.borrow().path_of(id).map(str::to_owned)
    }

    /// Builds the URL for a named route.
    ///
    /// # Errors
    ///
    /// See [`RouteTable::url_for`].
    pub fn url_for(&self, name: &str, params: &[(&str, &str)]) -> Result<String, UrlError> {
        self.inner.table.borrow().url_for(name, params)
    }

    /// Runs `guard` before every navigation, ahead of route guards.
    pub fn before_each(
        &self,
        guard: impl Fn(&RouteContext<'_, M>) -> Result<(), Redirect> + 'static,
    ) -> HookId {
        let id = self.hook_id();
        self.inner
            .before_each
            .borrow_mut()
            .push((id, Rc::new(guard)));
        id
    }

    /// Runs `hook` after every committed navigation with the new and the old location.
    pub fn after_each(&self, hook: impl Fn(&Location, Option<&Location>) + 'static) -> HookId {
        let id = self.hook_id();
        self.inner.after_each.borrow_mut().push((id, Rc::new(hook)));
        id
    }

    /// Asks `hook` before the router leaves the current location. Returning `false` cancels the
    /// navigation, for example to keep unsaved changes. Inside a reactive scope the hook is
    /// removed when the scope is disposed.
    pub fn on_before_leave(&self, hook: impl Fn(&Location) -> bool + 'static) -> HookId {
        let id = self.hook_id();
        self.inner.leave.borrow_mut().push((id, Rc::new(hook)));
        let router = self.clone();
        // Outside a scope the hook lives until `remove_hook`, so `NoOwner` is fine.
        let _ = penoos_ui_reactive::on_cleanup(move || router.remove_hook(id));
        id
    }

    /// Removes a hook registered with `before_each`, `after_each`, or `on_before_leave`.
    pub fn remove_hook(&self, id: HookId) {
        self.inner
            .before_each
            .borrow_mut()
            .retain(|(h, _)| *h != id);
        self.inner.after_each.borrow_mut().retain(|(h, _)| *h != id);
        self.inner.leave.borrow_mut().retain(|(h, _)| *h != id);
    }

    fn hook_id(&self) -> HookId {
        let id = self.inner.next_hook.get();
        self.inner.next_hook.set(id + 1);
        HookId(id)
    }

    /// Registers a route at runtime. A location that did not resolve is resolved again.
    ///
    /// # Errors
    ///
    /// See [`RouteTable::add`].
    pub fn add_route(&self, spec: RouteSpec<M>) -> Result<(), RouteError> {
        self.add_route_under(None, spec)
    }

    /// Registers a route under the route named `parent`.
    ///
    /// # Errors
    ///
    /// See [`RouteTable::add_under`].
    pub fn add_route_under(
        &self,
        parent: Option<&str>,
        spec: RouteSpec<M>,
    ) -> Result<(), RouteError> {
        self.inner.table.borrow_mut().add_under(parent, spec)?;
        let unresolved = self
            .inner
            .current
            .with(|c| !matches!(c.resolution, Resolution::Found(_)));
        if unresolved {
            self.refresh();
        }
        Ok(())
    }

    /// Removes the route named `name` and its children. When the current location matched one of
    /// them, the router replaces it with `fallback`. Returns the names that were removed.
    pub fn remove_route(&self, name: &str, fallback: &str) -> Vec<String> {
        let removed = self.inner.table.borrow_mut().remove(name);
        let lost = self.inner.current.with(|c| match &c.resolution {
            Resolution::Found(m) => m
                .chain
                .iter()
                .any(|id| self.inner.table.borrow().path_of(*id).is_none()),
            _ => false,
        });
        if lost {
            self.replace(fallback);
        }
        removed
    }

    /// Resolves the current location again, without running guards.
    fn refresh(&self) {
        let location = self.inner.current.with(|c| c.location.clone());
        let resolution = self.inner.table.borrow().resolve(&location);
        self.inner.current.set(Current {
            location,
            resolution,
        });
    }

    /// Runs one navigation, following redirects.
    fn run(&self, target: &str, kind: Kind) -> Outcome {
        untrack(|| self.run_untracked(target, kind))
    }

    fn run_untracked(&self, target: &str, kind: Kind) -> Outcome {
        let from = self.inner.current.with(|c| c.location.clone());
        let mut target = target.to_owned();
        let mut redirected = false;
        for attempt in 0..=MAX_REDIRECTS {
            let to = Location::parse(&target);
            if attempt == 0 {
                let hooks: Vec<LeaveHook> = self
                    .inner
                    .leave
                    .borrow()
                    .iter()
                    .map(|(_, h)| Rc::clone(h))
                    .collect();
                if !hooks.iter().all(|hook| hook(&to)) {
                    return Outcome::Cancelled;
                }
            }
            let resolution = self.inner.table.borrow().resolve(&to);
            match self.check(&from, &to, &resolution) {
                Ok(()) => {
                    self.commit(&from, to, resolution, kind, redirected);
                    return Outcome::Navigated;
                }
                Err(Redirect::Abort) => return Outcome::Cancelled,
                Err(Redirect::To(next)) => {
                    target = next;
                    redirected = true;
                }
            }
        }
        Outcome::RedirectLoop
    }

    /// Runs global guards, then the guards of the matched routes.
    fn check(
        &self,
        from: &Location,
        to: &Location,
        resolution: &Resolution<M>,
    ) -> Result<(), Redirect> {
        let route = match resolution {
            Resolution::Found(m) => Some(m),
            _ => None,
        };
        let context = RouteContext {
            to,
            from: Some(from),
            route,
        };
        let mut guards: Vec<Guard<M>> = self
            .inner
            .before_each
            .borrow()
            .iter()
            .map(|(_, g)| Rc::clone(g))
            .collect();
        if let Some(m) = route {
            guards.extend(self.inner.table.borrow().guards(&m.chain));
        }
        guards.iter().try_for_each(|guard| guard(&context))
    }

    fn commit(
        &self,
        from: &Location,
        to: Location,
        resolution: Resolution<M>,
        kind: Kind,
        redirected: bool,
    ) {
        let url = to.to_string();
        {
            let mut history = self.inner.history.borrow_mut();
            match kind {
                Kind::Push if to == *from => history.replace(&url),
                Kind::Push => history.push(&url),
                Kind::Replace => history.replace(&url),
                Kind::Traverse(delta) => {
                    history.go(delta);
                    if redirected {
                        history.replace(&url);
                    }
                }
                Kind::External => {
                    if redirected {
                        history.replace(&url);
                    }
                }
            }
        }
        batch(|| {
            self.inner.current.set(Current {
                location: to.clone(),
                resolution,
            });
        });
        let hooks: Vec<AfterHook> = self
            .inner
            .after_each
            .borrow()
            .iter()
            .map(|(_, h)| Rc::clone(h))
            .collect();
        for hook in hooks {
            hook(&to, Some(from));
        }
    }
}
