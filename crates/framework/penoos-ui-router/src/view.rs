//! Router components: [`Outlet`] renders the matched route and [`link`] navigates without a
//! page reload.

use penoos_ui_view::{
    Branch, ListenerOptions, Renderer, Shared, add_listener_with, append_child, create_element,
    create_text, set_attribute, set_class, switch,
};

use crate::router::Router;
use crate::table::Resolution;

/// Maps routes to views and renders the one that matches at one nesting depth.
///
/// A route's view is chosen by the route's full path pattern, such as `/users/:id<u64>`. When
/// only the params change, the same view stays mounted, so a component reacts to new params
/// instead of being rebuilt. A nested layout places a second outlet at `depth + 1`.
pub struct Outlet<R: Renderer> {
    routes: Vec<(String, Branch<R>)>,
    not_found: Option<Branch<R>>,
    error: Option<Branch<R>>,
}

impl<R: Renderer> Default for Outlet<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Renderer> Outlet<R> {
    /// An outlet with no views.
    pub fn new() -> Self {
        Self {
            routes: Vec::new(),
            not_found: None,
            error: None,
        }
    }

    /// Renders `build` for the route whose full pattern is `path`.
    #[must_use]
    pub fn route(mut self, path: &str, build: impl FnMut(&Shared<R>) -> R::Node + 'static) -> Self {
        self.routes.push((path.to_owned(), Box::new(build)));
        self
    }

    /// Renders `build` when no route matches.
    #[must_use]
    pub fn not_found(mut self, build: impl FnMut(&Shared<R>) -> R::Node + 'static) -> Self {
        self.not_found = Some(Box::new(build));
        self
    }

    /// Renders `build` when a route matched its shape but a typed parameter did not parse.
    #[must_use]
    pub fn error(mut self, build: impl FnMut(&Shared<R>) -> R::Node + 'static) -> Self {
        self.error = Some(Box::new(build));
        self
    }

    /// Places the outlet in `parent`. `depth` is 0 for the outermost outlet.
    pub fn mount<M: Clone + 'static>(
        self,
        r: &Shared<R>,
        parent: &R::Node,
        router: &Router<M>,
        depth: usize,
    ) {
        let mut branches: Vec<Branch<R>> = Vec::new();
        let mut patterns = Vec::new();
        for (path, build) in self.routes {
            patterns.push(path);
            branches.push(build);
        }
        let not_found = self.not_found.map(|build| {
            branches.push(build);
            branches.len() - 1
        });
        let error = self.error.map(|build| {
            branches.push(build);
            branches.len() - 1
        });
        let router = router.clone();
        switch(
            r,
            parent,
            move || match router.current().resolution {
                Resolution::Found(m) => {
                    let id = *m.chain.get(depth)?;
                    let path = router.route_path(id)?;
                    patterns.iter().position(|p| *p == path)
                }
                Resolution::BadParam { .. } => error,
                Resolution::NotFound => not_found,
            },
            branches,
        );
    }
}

/// Builds an `<a href>` that navigates through `router` when clicked.
///
/// The link marks itself with the `active` class while the current path is `to` or nested under
/// it, and with `aria-current="page"` on an exact match. The click handler stops the browser
/// from following the `href`, so the page does not reload. The `href` still lets a visitor open
/// the link in a new tab, and crawlers follow it.
pub fn link<R: Renderer, M: Clone + 'static>(
    r: &Shared<R>,
    router: &Router<M>,
    to: &str,
    label: &str,
) -> R::Node {
    let anchor = create_element(r, "a");
    set_attribute(r, &anchor, "href", to);
    append_child(r, &anchor, &create_text(r, label));
    {
        let (r, node, router, to) = (
            Shared::clone(r),
            anchor.clone(),
            router.clone(),
            to.to_owned(),
        );
        penoos_ui_reactive::effect(move || {
            set_class(&r, &node, "active", router.is_active(&to));
            let exact = if router.is_exact(&to) {
                "page"
            } else {
                "false"
            };
            set_attribute(&r, &node, "aria-current", exact);
        });
    }
    let (router, to) = (router.clone(), to.to_owned());
    add_listener_with(
        r,
        &anchor,
        "click",
        Box::new(move || {
            router.navigate(&to);
        }),
        ListenerOptions {
            prevent_default: true,
            ..ListenerOptions::default()
        },
    );
    anchor
}
