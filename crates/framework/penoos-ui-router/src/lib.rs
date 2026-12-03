//! Router for Penoos UI.
//!
//! - [`Location`] parses paths, queries, and hashes with percent decoding.
//! - [`Pattern`] compiles route patterns: static text, typed `:id<u64>` parameters, segment
//!   globs, and a trailing `**` rest.
//! - [`RouteTable`] holds nested, named routes and finds the most specific match. Two routes with
//!   the same URL shape are a registration error, never a silent first match.
//! - [`Router`] adds a reactive current location, guards, hooks, history, and runtime route
//!   changes over a [`History`].
//!
//! The crate depends only on `penoos-ui-reactive` and `penoos-ui-view` (ADR-003). [`Outlet`] renders
//! the matched route's view and [`link`] builds an anchor that navigates without a reload.
//!
//! ```
//! use penoos_ui_router::{MemoryHistory, Outcome, Resolution, RouteSpec, RouteTable, Router};
//!
//! let mut table = RouteTable::<()>::new();
//! table
//!     .add(RouteSpec::new("/users").name("users").child(
//!         RouteSpec::new("/:id<u64>").name("user.detail"),
//!     ))
//!     .unwrap();
//! let router = Router::new(table, MemoryHistory::new("/"));
//!
//! assert_eq!(router.navigate("/users/7"), Outcome::Navigated);
//! assert!(matches!(router.current().resolution, Resolution::Found(_)));
//! assert_eq!(router.url_for("user.detail", &[("id", "7")]).unwrap(), "/users/7");
//! ```

mod guard;
mod history;
mod pattern;
mod router;
mod table;
mod url;
mod view;

pub use guard::{Guard, Redirect, RouteContext};
pub use history::{History, MemoryHistory};
pub use pattern::{BuildError, Matched, ParamError, ParamType, Params, Pattern, PatternError};
pub use router::{Current, HookId, Outcome, Router};
pub use table::{
    Match, Resolution, RouteError, RouteId, RouteInfo, RouteSpec, RouteTable, UrlError,
};
pub use url::{Location, Query, decode, encode};
pub use view::{Outlet, link};
