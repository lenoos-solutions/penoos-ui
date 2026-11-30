//! Guards: functions that run before a navigation commits and may redirect or cancel it.

use std::rc::Rc;

use crate::table::Match;
use crate::url::Location;

/// What a guard asks the router to do instead of entering the route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Redirect {
    /// Navigate to this location instead.
    To(String),
    /// Cancel the navigation and stay where we are.
    Abort,
}

/// What a guard can see about the navigation in progress.
pub struct RouteContext<'a, M> {
    /// The location being entered.
    pub to: &'a Location,
    /// The location being left.
    pub from: Option<&'a Location>,
    /// The route that matched `to`, or `None` when nothing matched.
    pub route: Option<&'a Match<M>>,
}

/// A guard function. Run order is: global guards, then route guards from the outermost route
/// inwards. The first redirect or abort wins.
pub type Guard<M> = Rc<dyn Fn(&RouteContext<'_, M>) -> Result<(), Redirect>>;
