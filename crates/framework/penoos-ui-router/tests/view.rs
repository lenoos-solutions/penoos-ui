//! Outlet and link components against the recording renderer.

use std::cell::Cell;
use std::rc::Rc;

use penoos_ui_router::{MemoryHistory, Outlet, RouteSpec, RouteTable, Router, link};
use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
use penoos_ui_view::{Mounted, Shared, append_child, create_element, create_text, mount};

type R = RecordingRenderer;

fn router(start: &str) -> Router<()> {
    let mut table = RouteTable::<()>::new();
    table.add(RouteSpec::new("/")).unwrap();
    table
        .add(
            RouteSpec::new("/users")
                .child(RouteSpec::new("/:id<u64>"))
                .child(RouteSpec::new("/new")),
        )
        .unwrap();
    Router::new(table, MemoryHistory::new(start))
}

/// Routes without nesting, so every view sits at depth 0.
fn flat(start: &str) -> Router<()> {
    let mut table = RouteTable::<()>::new();
    for path in ["/", "/users", "/users/:id<u64>", "/users/new"] {
        table.add(RouteSpec::new(path)).unwrap();
    }
    Router::new(table, MemoryHistory::new(start))
}

fn text_node(r: &Shared<R>, text: &str) -> RecordedNode {
    create_text(r, text)
}

/// The visible text of the outlet host, skipping the empty marker nodes.
fn shown(m: &Mounted<R>) -> String {
    let r = m.renderer.borrow();
    let mut out = String::new();
    collect(&r, m.root, &mut out);
    out
}

fn collect(r: &R, node: RecordedNode, out: &mut String) {
    if let Some(text) = r.text(node) {
        out.push_str(text);
    }
    for child in r.children(node) {
        collect(r, *child, out);
    }
}

#[test]
fn an_outlet_renders_the_matching_route_and_follows_navigation() {
    let router = flat("/");
    let r2 = router.clone();
    let m = mount(
        move |r| {
            let host = create_element(r, "main");
            Outlet::<R>::new()
                .route("/", |r| text_node(r, "home"))
                .route("/users/new", |r| text_node(r, "new user"))
                .not_found(|r| text_node(r, "nothing here"))
                .mount(r, &host, &r2, 0);
            host
        },
        RecordingRenderer::new(),
    );
    assert_eq!(shown(&m), "home");

    router.navigate("/users/new");
    assert_eq!(shown(&m), "new user");

    router.navigate("/elsewhere");
    assert_eq!(shown(&m), "nothing here");

    router.navigate("/");
    assert_eq!(shown(&m), "home");
}

#[test]
fn nested_outlets_render_a_layout_around_the_child() {
    let router = router("/users/7");
    let (outer, inner) = (router.clone(), router.clone());
    let m = mount(
        move |r| {
            let host = create_element(r, "main");
            Outlet::<R>::new()
                .route("/users", move |r| {
                    let layout = create_element(r, "section");
                    append_child(r, &layout, &create_text(r, "[users]"));
                    Outlet::<R>::new()
                        .route("/users/:id<u64>", |r| text_node(r, "detail"))
                        .route("/users/new", |r| text_node(r, "new"))
                        .mount(r, &layout, &inner, 1);
                    layout
                })
                .mount(r, &host, &outer, 0);
            host
        },
        RecordingRenderer::new(),
    );
    assert_eq!(shown(&m), "[users]detail");
    router.navigate("/users/new");
    assert_eq!(shown(&m), "[users]new");
}

#[test]
fn changing_only_the_params_keeps_the_same_view_mounted() {
    let router = flat("/users/1");
    let r2 = router.clone();
    let builds = Rc::new(Cell::new(0));
    let counter = Rc::clone(&builds);
    let m = mount(
        move |r| {
            let host = create_element(r, "main");
            Outlet::<R>::new()
                .route("/users", |r| text_node(r, "list"))
                .route("/users/:id<u64>", move |r| {
                    counter.set(counter.get() + 1);
                    text_node(r, "detail")
                })
                .mount(r, &host, &r2, 0);
            host
        },
        RecordingRenderer::new(),
    );
    assert_eq!(builds.get(), 1);
    router.navigate("/users/2");
    router.navigate("/users/3");
    assert_eq!(builds.get(), 1, "the detail view was not rebuilt");
    assert_eq!(shown(&m), "detail");
}

#[test]
fn a_bad_param_shows_the_error_view() {
    let router = flat("/users/x");
    let r2 = router.clone();
    let m = mount(
        move |r| {
            let host = create_element(r, "main");
            Outlet::<R>::new()
                .route("/users/:id<u64>", |r| text_node(r, "detail"))
                .error(|r| text_node(r, "bad id"))
                .not_found(|r| text_node(r, "404"))
                .mount(r, &host, &r2, 0);
            host
        },
        RecordingRenderer::new(),
    );
    assert_eq!(shown(&m), "bad id");
    router.navigate("/users/5");
    assert_eq!(shown(&m), "detail");
}

#[test]
fn a_link_navigates_on_click_and_marks_itself_active() {
    let router = router("/");
    let r2 = router.clone();
    let m = mount(
        move |r| link(r, &r2, "/users", "Users"),
        RecordingRenderer::new(),
    );
    let anchor = m.root;
    {
        let r = m.renderer.borrow();
        assert_eq!(r.attr(anchor, "href"), Some("/users"));
        assert!(!r.has_class(anchor, "active"));
        assert_eq!(r.attr(anchor, "aria-current"), Some("false"));
        let options = r.listener_options(anchor, "click").unwrap();
        assert!(
            options.prevent_default,
            "the browser must not follow the href"
        );
    }

    assert_eq!(RecordingRenderer::fire(&m.renderer, anchor, "click"), 1);
    assert_eq!(router.current().location.path(), "/users");
    let r = m.renderer.borrow();
    assert!(r.has_class(anchor, "active"));
    assert_eq!(r.attr(anchor, "aria-current"), Some("page"));
}

#[test]
fn a_parent_link_stays_active_on_nested_paths_without_being_current() {
    let router = router("/users/3");
    let r2 = router.clone();
    let m = mount(
        move |r| link(r, &r2, "/users", "Users"),
        RecordingRenderer::new(),
    );
    let r = m.renderer.borrow();
    assert!(r.has_class(m.root, "active"));
    assert_eq!(r.attr(m.root, "aria-current"), Some("false"));
}
