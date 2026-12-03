//! Router: navigation, history, guards, hooks, reactivity, and runtime route changes.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_reactive::{Scope, effect};
use penoos_ui_router::{
    MemoryHistory, Outcome, Redirect, Resolution, RouteSpec, RouteTable, Router,
};

type Spec = RouteSpec<Meta>;

#[derive(Clone, Debug, Default, PartialEq)]
struct Meta {
    needs_login: bool,
}

fn public() -> Meta {
    Meta { needs_login: false }
}

fn private() -> Meta {
    Meta { needs_login: true }
}

fn router(start: &str) -> Router<Meta> {
    let mut table = RouteTable::new();
    table
        .add(Spec::with_meta("/", public()).name("home"))
        .unwrap();
    table
        .add(Spec::with_meta("/login", public()).name("login"))
        .unwrap();
    table
        .add(Spec::with_meta("/about", public()).name("about"))
        .unwrap();
    table
        .add(
            Spec::with_meta("/admin", private())
                .name("admin")
                .child(Spec::with_meta("/users", private()).name("admin.users")),
        )
        .unwrap();
    table
        .add(Spec::with_meta("/users/:id<u64>", public()).name("user"))
        .unwrap();
    Router::new(table, MemoryHistory::new(start))
}

fn path(r: &Router<Meta>) -> String {
    r.current().location.path().to_owned()
}

fn name(r: &Router<Meta>) -> Option<String> {
    match r.current().resolution {
        Resolution::Found(m) => m.name,
        _ => None,
    }
}

#[test]
fn starts_at_the_history_location() {
    let r = router("/about?x=1");
    assert_eq!(path(&r), "/about");
    assert_eq!(name(&r).as_deref(), Some("about"));
    assert_eq!(r.current().location.query().get("x"), Some("1"));
}

#[test]
fn navigate_back_and_forward_walk_the_history() {
    let r = router("/");
    assert_eq!(r.navigate("/about"), Outcome::Navigated);
    assert_eq!(r.navigate("/login"), Outcome::Navigated);
    assert_eq!(r.back(), Outcome::Navigated);
    assert_eq!(path(&r), "/about");
    assert_eq!(r.back(), Outcome::Navigated);
    assert_eq!(path(&r), "/");
    assert_eq!(r.back(), Outcome::NoHistory);
    assert_eq!(r.forward(), Outcome::Navigated);
    assert_eq!(path(&r), "/about");

    // A new navigation drops the forward entries.
    r.navigate("/login");
    assert_eq!(r.forward(), Outcome::NoHistory);
}

#[test]
fn replace_does_not_add_an_entry_and_repeating_a_location_does_not_stack() {
    let r = router("/");
    r.replace("/about");
    assert_eq!(r.back(), Outcome::NoHistory);
    r.navigate("/about");
    r.navigate("/about");
    r.back();
    assert_eq!(
        path(&r),
        "/about",
        "the duplicate replaced instead of stacking"
    );
}

#[test]
fn a_guard_can_redirect_and_the_redirect_replaces_the_push() {
    let r = router("/");
    r.before_each(|ctx| match ctx.route {
        Some(m) if m.meta.needs_login => Err(Redirect::To("/login".into())),
        _ => Ok(()),
    });
    assert_eq!(r.navigate("/admin/users"), Outcome::Navigated);
    assert_eq!(path(&r), "/login");
    assert_eq!(r.back(), Outcome::Navigated);
    assert_eq!(
        path(&r),
        "/",
        "one entry was pushed, for the final location"
    );
}

#[test]
fn route_guards_run_outermost_first_and_children_inherit() {
    let mut table = RouteTable::new();
    let order = Rc::new(RefCell::new(Vec::new()));
    let (a, b) = (Rc::clone(&order), Rc::clone(&order));
    table
        .add(
            Spec::with_meta("/a", public())
                .guard(move |_| {
                    a.borrow_mut().push("parent");
                    Ok(())
                })
                .child(Spec::with_meta("/b", public()).guard(move |_| {
                    b.borrow_mut().push("child");
                    Ok(())
                })),
        )
        .unwrap();
    let r = Router::new(table, MemoryHistory::new("/"));
    r.navigate("/a/b");
    assert_eq!(*order.borrow(), ["parent", "child"]);
}

#[test]
fn global_guards_run_before_route_guards_and_abort_stops_the_rest() {
    let mut table = RouteTable::new();
    let ran = Rc::new(Cell::new(false));
    let flag = Rc::clone(&ran);
    table
        .add(Spec::with_meta("/", public()))
        .and_then(|_| {
            table.add(Spec::with_meta("/x", public()).guard(move |_| {
                flag.set(true);
                Ok(())
            }))
        })
        .unwrap();
    let r = Router::new(table, MemoryHistory::new("/"));
    r.before_each(|_| Err(Redirect::Abort));
    assert_eq!(r.navigate("/x"), Outcome::Cancelled);
    assert!(!ran.get());
    assert_eq!(path(&r), "/");
}

#[test]
fn redirect_loops_are_reported() {
    let r = router("/");
    r.before_each(|ctx| {
        let next = if ctx.to.path() == "/a" { "/b" } else { "/a" };
        Err(Redirect::To(next.into()))
    });
    assert_eq!(r.navigate("/a"), Outcome::RedirectLoop);
    assert_eq!(path(&r), "/", "a loop leaves the router where it was");
}

#[test]
fn a_cancelled_back_navigation_leaves_the_history_alone() {
    let r = router("/");
    r.navigate("/about");
    r.navigate("/login");
    let allow = Rc::new(Cell::new(false));
    let gate = Rc::clone(&allow);
    r.before_each(move |_| {
        if gate.get() {
            Ok(())
        } else {
            Err(Redirect::Abort)
        }
    });
    assert_eq!(r.back(), Outcome::Cancelled);
    assert_eq!(path(&r), "/login");
    allow.set(true);
    assert_eq!(r.back(), Outcome::Navigated);
    assert_eq!(
        path(&r),
        "/about",
        "the failed attempt did not move the history"
    );
}

#[test]
fn before_leave_can_cancel_and_is_removed_with_its_scope() {
    let r = router("/about");
    let scope = Scope::new();
    scope.run(|| {
        r.on_before_leave(|_| false);
    });
    assert_eq!(r.navigate("/login"), Outcome::Cancelled);
    assert_eq!(path(&r), "/about");

    scope.dispose();
    assert_eq!(r.navigate("/login"), Outcome::Navigated);
}

#[test]
fn after_each_sees_the_new_and_old_location_and_can_be_removed() {
    let r = router("/");
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let id = r.after_each(move |to, from| {
        sink.borrow_mut()
            .push((to.path().to_owned(), from.map(|l| l.path().to_owned())));
    });
    r.navigate("/about");
    assert_eq!(
        *seen.borrow(),
        [("/about".to_owned(), Some("/".to_owned()))]
    );
    r.remove_hook(id);
    r.navigate("/login");
    assert_eq!(seen.borrow().len(), 1);
}

#[test]
fn effects_follow_the_current_location() {
    let r = router("/");
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&log);
    let reader = r.clone();
    effect(move || {
        sink.borrow_mut()
            .push(reader.current().location.path().to_owned())
    });
    r.navigate("/about");
    r.navigate("/login");
    assert_eq!(*log.borrow(), ["/", "/about", "/login"]);
}

#[test]
fn is_active_matches_prefixes_by_segment() {
    let r = router("/admin/users");
    assert!(r.is_active("/"));
    assert!(r.is_active("/admin"));
    assert!(r.is_active("/admin/users"));
    assert!(!r.is_active("/adm"), "prefixes match whole segments");
    assert!(r.is_exact("/admin/users"));
    assert!(!r.is_exact("/admin"));
}

#[test]
fn start_runs_guards_for_the_first_location() {
    let r = router("/admin");
    r.before_each(|ctx| match ctx.route {
        Some(m) if m.meta.needs_login => Err(Redirect::To("/login".into())),
        _ => Ok(()),
    });
    assert_eq!(r.start(), Outcome::Navigated);
    assert_eq!(path(&r), "/login");
    assert_eq!(r.back(), Outcome::NoHistory, "the first entry was replaced");
}

#[test]
fn a_typed_param_failure_is_visible_in_the_resolution() {
    let r = router("/");
    r.navigate("/users/abc");
    assert!(matches!(
        r.current().resolution,
        Resolution::BadParam { .. }
    ));
    r.navigate("/users/9");
    let Resolution::Found(m) = r.current().resolution else {
        panic!("expected a match");
    };
    assert_eq!(m.params.parse::<u64>("id"), Some(9));
}

#[test]
fn routes_added_at_runtime_resolve_a_location_that_was_not_found() {
    let r = router("/");
    r.navigate("/late");
    assert!(matches!(r.current().resolution, Resolution::NotFound));
    r.add_route(Spec::with_meta("/late", public()).name("late"))
        .unwrap();
    assert_eq!(name(&r).as_deref(), Some("late"));
}

#[test]
fn removing_the_current_route_replaces_the_location_with_the_fallback() {
    let r = router("/");
    r.navigate("/admin/users");
    let removed = r.remove_route("admin", "/");
    assert_eq!(removed, ["admin", "admin.users"]);
    assert_eq!(path(&r), "/");
    // The entry was replaced, so going back lands on `/` and not on the removed route.
    assert_eq!(r.back(), Outcome::Navigated);
    assert_eq!(path(&r), "/");
}

#[test]
fn urls_are_built_through_the_router() {
    let r = router("/");
    assert_eq!(r.url_for("user", &[("id", "5")]).unwrap(), "/users/5");
}

#[test]
fn an_external_history_move_runs_guards_and_a_cancel_undoes_it() {
    let r = router("/");
    r.navigate("/about");
    r.navigate("/login");

    // The environment (the browser's back button) moved to `/about`.
    assert_eq!(r.handle_external("/about"), Outcome::Navigated);
    assert_eq!(path(&r), "/about");
    assert_eq!(
        r.forward(),
        Outcome::Navigated,
        "the move kept its place in the stack"
    );
    assert_eq!(path(&r), "/login");

    let id = r.before_each(|_| Err(Redirect::Abort));
    assert_eq!(r.handle_external("/about"), Outcome::Cancelled);
    assert_eq!(path(&r), "/login");
    r.remove_hook(id);
    assert_eq!(
        r.back(),
        Outcome::Navigated,
        "the cancelled move was undone"
    );
    assert_eq!(path(&r), "/about");
}
