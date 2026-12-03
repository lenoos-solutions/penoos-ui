//! Route table: nesting, priority, conflicts, URL building, and removal.

use penoos_ui_router::{Location, Resolution, RouteError, RouteSpec, RouteTable, UrlError};

type Spec = RouteSpec<&'static str>;
type Table = RouteTable<&'static str>;

fn name_of(table: &Table, path: &str) -> Option<String> {
    match table.resolve(&Location::parse(path)) {
        Resolution::Found(m) => m.name,
        _ => None,
    }
}

fn app() -> Table {
    let mut table = Table::new();
    table
        .add(Spec::with_meta("/", "home").name("home"))
        .unwrap();
    table
        .add(
            Spec::with_meta("/users", "users").name("users").child(
                Spec::with_meta("/:id<u64>", "detail")
                    .name("user.detail")
                    .child(Spec::with_meta("/edit", "edit").name("user.edit")),
            ),
        )
        .unwrap();
    table
        .add(Spec::with_meta("/users/new", "new").name("user.new"))
        .unwrap();
    table
        .add(Spec::with_meta("/files/*.pdf", "pdf").name("pdf"))
        .unwrap();
    table
        .add(Spec::with_meta("/docs/**", "docs").name("docs"))
        .unwrap();
    table
        .add(Spec::with_meta("/**", "missing").name("not-found"))
        .unwrap();
    table
}

#[test]
fn resolves_nested_routes_with_a_chain_from_the_outside_in() {
    let table = app();
    let Resolution::Found(m) = table.resolve(&Location::parse("/users/7/edit")) else {
        panic!("expected a match");
    };
    assert_eq!(m.name.as_deref(), Some("user.edit"));
    assert_eq!(m.params.parse::<u64>("id"), Some(7));
    assert_eq!(m.meta, "edit");
    let paths: Vec<_> = m
        .chain
        .iter()
        .map(|id| table.path_of(*id).unwrap())
        .collect();
    assert_eq!(paths, ["/users", "/users/:id<u64>", "/users/:id<u64>/edit"]);
}

#[test]
fn the_most_specific_route_wins() {
    let table = app();
    assert_eq!(name_of(&table, "/").as_deref(), Some("home"));
    assert_eq!(name_of(&table, "/users").as_deref(), Some("users"));
    assert_eq!(
        name_of(&table, "/users/new").as_deref(),
        Some("user.new"),
        "static beats a typed parameter"
    );
    assert_eq!(name_of(&table, "/users/12").as_deref(), Some("user.detail"));
    assert_eq!(name_of(&table, "/files/a.pdf").as_deref(), Some("pdf"));
    assert_eq!(name_of(&table, "/docs").as_deref(), Some("docs"));
    assert_eq!(name_of(&table, "/docs/a/b").as_deref(), Some("docs"));
    assert_eq!(
        name_of(&table, "/files/a.png").as_deref(),
        Some("not-found"),
        "a glob miss falls through to the catch-all"
    );
    assert_eq!(
        name_of(&table, "/users/abc").as_deref(),
        Some("not-found"),
        "a bad typed parameter yields to another route that matches"
    );
}

#[test]
fn a_bad_typed_parameter_is_reported_when_nothing_else_matches() {
    let mut table = Table::new();
    table
        .add(Spec::with_meta("/users/:id<u64>", "d").name("user.detail"))
        .unwrap();
    let Resolution::BadParam { name, error } = table.resolve(&Location::parse("/users/x")) else {
        panic!("expected a parameter error");
    };
    assert_eq!(name.as_deref(), Some("user.detail"));
    assert_eq!(error.name, "id");
    assert_eq!(
        table.resolve(&Location::parse("/other")),
        Resolution::NotFound
    );
}

#[test]
fn ambiguous_routes_are_a_registration_error() {
    let mut table = Table::new();
    table.add(Spec::with_meta("/users/:id", "a")).unwrap();
    let error = table.add(Spec::with_meta("/users/:uid", "b")).unwrap_err();
    assert!(matches!(error, RouteError::Conflict { .. }));
    // A typed parameter is a different, more specific shape, so it may coexist.
    table.add(Spec::with_meta("/users/:id<u64>", "c")).unwrap();
    let error = table
        .add(Spec::with_meta("/a/**", "d"))
        .and_then(|_| table.add(Spec::with_meta("/a/*rest", "e")));
    assert!(matches!(error, Err(RouteError::Conflict { .. })));
}

#[test]
fn names_are_unique_and_registration_is_atomic() {
    let mut table = Table::new();
    table.add(Spec::with_meta("/a", "a").name("a")).unwrap();
    assert_eq!(
        table.add(Spec::with_meta("/b", "b").name("a")).unwrap_err(),
        RouteError::DuplicateName("a".into())
    );
    let before = table.len();
    let bad = Spec::with_meta("/p", "p")
        .name("p")
        .child(Spec::with_meta("/ok", "ok").name("p.ok"))
        .child(Spec::with_meta("/bad/**/x", "bad"));
    assert!(matches!(table.add(bad), Err(RouteError::Pattern(_))));
    assert_eq!(table.len(), before, "a rejected spec adds nothing");
    assert!(name_of(&table, "/p").is_none());
    table.add(Spec::with_meta("/p", "p").name("p")).unwrap();
}

#[test]
fn urls_are_built_from_names_and_typed_params() {
    let table = app();
    assert_eq!(table.url_for("home", &[]).unwrap(), "/");
    assert_eq!(
        table.url_for("user.edit", &[("id", "7")]).unwrap(),
        "/users/7/edit"
    );
    assert!(matches!(
        table.url_for("user.detail", &[]),
        Err(UrlError::Build(_))
    ));
    assert!(matches!(
        table.url_for("user.detail", &[("id", "x")]),
        Err(UrlError::Build(_))
    ));
    assert_eq!(
        table.url_for("nope", &[]),
        Err(UrlError::UnknownRoute("nope".into()))
    );
    assert!(table.url_for("pdf", &[]).is_err(), "globs cannot be built");
    assert_eq!(
        table.url_for("docs", &[("rest", "a b/c")]).unwrap(),
        "/docs/a%20b/c"
    );
}

#[test]
fn built_urls_always_resolve_back_to_their_route() {
    let mut table = Table::new();
    table
        .add(Spec::with_meta("/s/:slug", "s").name("s"))
        .unwrap();
    for slug in ["plain", "a b", "a/b", "ü", "100%", "?x=1#y"] {
        let url = table.url_for("s", &[("slug", slug)]).unwrap();
        let Resolution::Found(m) = table.resolve(&Location::parse(&url)) else {
            panic!("{url} did not resolve");
        };
        assert_eq!(m.params.get("slug"), Some(slug), "round trip of {slug:?}");
    }
}

#[test]
fn removing_a_route_removes_its_children() {
    let mut table = app();
    let removed = table.remove("users");
    assert_eq!(removed.len(), 3);
    assert!(removed.contains(&"user.edit".to_owned()));
    assert_eq!(name_of(&table, "/users/7").as_deref(), Some("not-found"));
    assert!(table.remove("users").is_empty());
}

#[test]
fn runtime_nesting_attaches_under_a_named_parent() {
    let mut table = app();
    table
        .add_under(Some("users"), Spec::with_meta("/me", "me").name("user.me"))
        .unwrap();
    assert_eq!(name_of(&table, "/users/me").as_deref(), Some("user.me"));
    assert_eq!(
        table
            .add_under(Some("ghost"), Spec::with_meta("/x", "x"))
            .unwrap_err(),
        RouteError::UnknownParent("ghost".into())
    );
}
