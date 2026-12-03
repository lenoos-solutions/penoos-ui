//! A route guard that checks an action before the router enters a route.

use penoos_ui_router::{Redirect, RouteContext};

use crate::acl::{Access, Acl};

/// Builds a guard for `Access::action(action)`: allowed passes, denied redirects to
/// `fallback`, and a pending async check cancels the navigation, so a route is never entered
/// before its decision.
///
/// Register it per route with `RouteSpec::guard`, or globally with `Router::before_each`.
pub fn access_guard<M>(
    acl: &Acl,
    action: &str,
    fallback: &str,
) -> impl Fn(&RouteContext<'_, M>) -> Result<(), Redirect> + 'static + use<M> {
    let (acl, action, fallback) = (acl.clone(), action.to_owned(), fallback.to_owned());
    move |_| match acl.check(&action, None) {
        Access::Allow => Ok(()),
        Access::Deny => Err(Redirect::To(fallback.clone())),
        Access::Pending => Err(Redirect::Abort),
    }
}
