//! The route table: nested and named routes, matching, and URL building.

use std::rc::Rc;

use crate::guard::Guard;
use crate::pattern::{BuildError, Matched, ParamError, Params, Pattern, PatternError};
use crate::url::Location;

/// Identifies a registered route. Ids are never reused within one table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RouteId(u32);

/// A route to register: a path relative to its parent, a name, meta, a guard, and children.
pub struct RouteSpec<M> {
    path: String,
    name: Option<String>,
    meta: M,
    guard: Option<Guard<M>>,
    children: Vec<RouteSpec<M>>,
}

impl<M> RouteSpec<M> {
    /// A route at `path` with the given meta. A child path is joined onto its parent's.
    pub fn with_meta(path: &str, meta: M) -> Self {
        Self {
            path: path.to_owned(),
            name: None,
            meta,
            guard: None,
            children: Vec::new(),
        }
    }

    /// Gives the route a stable name. Code builds URLs from names, not from path strings.
    #[must_use]
    pub fn name(mut self, name: &str) -> Self {
        self.name = Some(name.to_owned());
        self
    }

    /// Runs `guard` before the route is entered. Children inherit it.
    #[must_use]
    pub fn guard(
        mut self,
        guard: impl Fn(&crate::guard::RouteContext<'_, M>) -> Result<(), crate::guard::Redirect>
            + 'static,
    ) -> Self {
        self.guard = Some(Rc::new(guard));
        self
    }

    /// Adds a nested route.
    #[must_use]
    pub fn child(mut self, child: RouteSpec<M>) -> Self {
        self.children.push(child);
        self
    }
}

impl<M: Default> RouteSpec<M> {
    /// A route at `path` with default meta.
    pub fn new(path: &str) -> Self {
        Self::with_meta(path, M::default())
    }
}

/// Why a route could not be registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteError {
    /// The path is not a valid pattern.
    Pattern(PatternError),
    /// Another route already has this name.
    DuplicateName(String),
    /// Another route matches the same URL shape, so a match would be ambiguous.
    Conflict {
        /// The path being registered.
        path: String,
        /// The path of the route that already has this shape.
        existing: String,
    },
    /// The named parent is not registered.
    UnknownParent(String),
}

impl std::fmt::Display for RouteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pattern(e) => e.fmt(f),
            Self::DuplicateName(name) => write!(f, "a route named `{name}` already exists"),
            Self::Conflict { path, existing } => {
                write!(f, "route `{path}` is ambiguous with `{existing}`")
            }
            Self::UnknownParent(name) => write!(f, "no route named `{name}` to nest under"),
        }
    }
}

impl std::error::Error for RouteError {}

/// Why a URL could not be built for a named route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UrlError {
    /// No route has this name.
    UnknownRoute(String),
    /// A parameter is missing, invalid, or the route cannot be built.
    Build(BuildError),
}

impl std::fmt::Display for UrlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownRoute(name) => write!(f, "no route named `{name}`"),
            Self::Build(BuildError::Missing(name)) => write!(f, "missing parameter `{name}`"),
            Self::Build(BuildError::Invalid(e)) => e.fmt(f),
            Self::Build(BuildError::Glob(path)) => {
                write!(f, "`{path}` has a glob segment, which cannot be built")
            }
        }
    }
}

impl std::error::Error for UrlError {}

struct Entry<M> {
    id: RouteId,
    parent: Option<RouteId>,
    name: Option<String>,
    path: String,
    pattern: Pattern,
    meta: M,
    guard: Option<Guard<M>>,
}

/// A route as listed by [`RouteTable::routes`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteInfo {
    /// The route's name, if it has one.
    pub name: Option<String>,
    /// The full path pattern.
    pub path: String,
    /// True when the pattern has no parameters, globs, or rest, so it is one fixed path.
    pub is_static: bool,
}

/// The routes that match a location.
#[derive(Clone, Debug, PartialEq)]
pub struct Match<M> {
    /// The most specific route.
    pub id: RouteId,
    /// The route's name, if it has one.
    pub name: Option<String>,
    /// The full pattern of the route, such as `/users/:id<u64>`.
    pub path: String,
    /// The captured parameters.
    pub params: Params,
    /// The meta of the most specific route.
    pub meta: M,
    /// The route and its ancestors, outermost first. A layout renders each into an outlet.
    pub chain: Vec<RouteId>,
}

/// The result of resolving a location.
#[derive(Clone, Debug, PartialEq)]
pub enum Resolution<M> {
    /// A route matched.
    Found(Match<M>),
    /// The shape matched, but a typed parameter did not parse. The route's error view shows it.
    BadParam {
        /// The route that matched the shape.
        name: Option<String>,
        /// The parameter that failed.
        error: ParamError,
    },
    /// Nothing matched.
    NotFound,
}

/// All registered routes.
pub struct RouteTable<M> {
    entries: Vec<Entry<M>>,
    next: u32,
}

impl<M> Default for RouteTable<M> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            next: 0,
        }
    }
}

impl<M: Clone> RouteTable<M> {
    /// An empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `spec` and its children at the top level.
    ///
    /// Registration is atomic: when any route is rejected, none of `spec` is added.
    ///
    /// # Errors
    ///
    /// Returns a [`RouteError`] for a bad pattern, a duplicate name, or an ambiguous shape.
    pub fn add(&mut self, spec: RouteSpec<M>) -> Result<RouteId, RouteError> {
        self.add_under(None, spec)
    }

    /// Registers `spec` under the route named `parent`, or at the top level for `None`.
    ///
    /// # Errors
    ///
    /// As [`RouteTable::add`], plus [`RouteError::UnknownParent`].
    pub fn add_under(
        &mut self,
        parent: Option<&str>,
        spec: RouteSpec<M>,
    ) -> Result<RouteId, RouteError> {
        let parent_id = match parent {
            Some(name) => Some(
                self.id_of(name)
                    .ok_or_else(|| RouteError::UnknownParent(name.to_owned()))?,
            ),
            None => None,
        };
        let before = self.entries.len();
        let next = self.next;
        let result = self.insert(parent_id, spec);
        if result.is_err() {
            self.entries.truncate(before);
            self.next = next;
        }
        result
    }

    fn insert(
        &mut self,
        parent: Option<RouteId>,
        spec: RouteSpec<M>,
    ) -> Result<RouteId, RouteError> {
        let parent_path = parent
            .and_then(|id| self.entry(id))
            .map_or(String::new(), |e| e.path.clone());
        let path = format!(
            "{}/{}",
            parent_path.trim_end_matches('/'),
            spec.path.trim_start_matches('/')
        );
        let path = if path.len() > 1 {
            path.trim_end_matches('/').to_owned()
        } else {
            "/".to_owned()
        };
        let pattern = Pattern::parse(&path).map_err(RouteError::Pattern)?;
        if let Some(name) = &spec.name {
            if self.id_of(name).is_some() {
                return Err(RouteError::DuplicateName(name.clone()));
            }
        }
        let shape = pattern.shape();
        if let Some(other) = self.entries.iter().find(|e| e.pattern.shape() == shape) {
            return Err(RouteError::Conflict {
                path,
                existing: other.path.clone(),
            });
        }
        let id = RouteId(self.next);
        self.next += 1;
        self.entries.push(Entry {
            id,
            parent,
            name: spec.name,
            path,
            pattern,
            meta: spec.meta,
            guard: spec.guard,
        });
        for child in spec.children {
            self.insert(Some(id), child)?;
        }
        Ok(id)
    }

    /// Removes the route named `name` and every route nested under it. Returns the names that
    /// were removed, so a caller can drop anything keyed by them.
    pub fn remove(&mut self, name: &str) -> Vec<String> {
        let Some(root) = self.id_of(name) else {
            return Vec::new();
        };
        let mut doomed = vec![root];
        let mut i = 0;
        while i < doomed.len() {
            let parent = doomed[i];
            doomed.extend(
                self.entries
                    .iter()
                    .filter(|e| e.parent == Some(parent))
                    .map(|e| e.id),
            );
            i += 1;
        }
        let removed = self
            .entries
            .iter()
            .filter(|e| doomed.contains(&e.id))
            .filter_map(|e| e.name.clone())
            .collect();
        self.entries.retain(|e| !doomed.contains(&e.id));
        removed
    }

    /// The number of registered routes, including nested ones.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns true when no route is registered.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn entry(&self, id: RouteId) -> Option<&Entry<M>> {
        self.entries.iter().find(|e| e.id == id)
    }

    fn id_of(&self, name: &str) -> Option<RouteId> {
        self.entries
            .iter()
            .find(|e| e.name.as_deref() == Some(name))
            .map(|e| e.id)
    }

    /// Finds the most specific route for `location`.
    pub fn resolve(&self, location: &Location) -> Resolution<M> {
        let segments = location.segments();
        let mut best: Option<(Vec<u8>, &Entry<M>, Params)> = None;
        let mut bad: Option<(Vec<u8>, &Entry<M>, ParamError)> = None;
        for entry in &self.entries {
            match entry.pattern.matches(&segments) {
                Matched::Yes(params) => {
                    let ranks = padded(entry.pattern.ranks());
                    if best.as_ref().is_none_or(|(r, _, _)| ranks > *r) {
                        best = Some((ranks, entry, params));
                    }
                }
                Matched::BadParam(error) => {
                    let ranks = padded(entry.pattern.ranks());
                    if bad.as_ref().is_none_or(|(r, _, _)| ranks > *r) {
                        bad = Some((ranks, entry, error));
                    }
                }
                Matched::No => {}
            }
        }
        if let Some((_, entry, params)) = best {
            return Resolution::Found(Match {
                id: entry.id,
                name: entry.name.clone(),
                path: entry.path.clone(),
                params,
                meta: entry.meta.clone(),
                chain: self.chain(entry.id),
            });
        }
        match bad {
            Some((_, entry, error)) => Resolution::BadParam {
                name: entry.name.clone(),
                error,
            },
            None => Resolution::NotFound,
        }
    }

    /// The route and its ancestors, outermost first.
    fn chain(&self, id: RouteId) -> Vec<RouteId> {
        let mut chain = vec![id];
        let mut cursor = self.entry(id).and_then(|e| e.parent);
        while let Some(parent) = cursor {
            chain.push(parent);
            cursor = self.entry(parent).and_then(|e| e.parent);
        }
        chain.reverse();
        chain
    }

    /// The guards of a chain, outermost first.
    pub(crate) fn guards(&self, chain: &[RouteId]) -> Vec<Guard<M>> {
        chain
            .iter()
            .filter_map(|id| self.entry(*id)?.guard.clone())
            .collect()
    }

    /// Every registered route, in registration order. A static site generator walks this list to
    /// find the pages it can render without parameters.
    pub fn routes(&self) -> Vec<RouteInfo> {
        self.entries
            .iter()
            .map(|e| RouteInfo {
                name: e.name.clone(),
                path: e.path.clone(),
                is_static: e.pattern.is_static(),
            })
            .collect()
    }

    /// The path pattern of a route, or `None` when it was removed.
    pub fn path_of(&self, id: RouteId) -> Option<&str> {
        self.entry(id).map(|e| e.path.as_str())
    }

    /// Builds the URL for the route named `name`. Values are percent-encoded and typed
    /// parameters are checked, so the result always matches the route.
    ///
    /// # Errors
    ///
    /// Returns [`UrlError`] for an unknown name or a missing or invalid parameter.
    pub fn url_for(&self, name: &str, params: &[(&str, &str)]) -> Result<String, UrlError> {
        let entry = self
            .id_of(name)
            .and_then(|id| self.entry(id))
            .ok_or_else(|| UrlError::UnknownRoute(name.to_owned()))?;
        entry
            .pattern
            .build(|key| {
                params
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| (*v).to_owned())
            })
            .map_err(UrlError::Build)
    }
}

/// Pads with the highest rank so a pattern that ends beats one that continues with a rest.
fn padded(mut ranks: Vec<u8>) -> Vec<u8> {
    ranks.push(5);
    ranks
}
