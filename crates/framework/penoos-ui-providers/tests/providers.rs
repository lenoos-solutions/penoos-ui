//! Provider contract, theme, and layout.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_providers::{
    DEFAULT_SHELL, FormFactor, LayoutProvider, Provider, Resolved, SidebarMode, ThemeMode,
    ThemeProvider, install, nearest, use_layout, use_theme,
};
use penoos_ui_reactive::{Scope, effect};
use penoos_ui_router::{MemoryHistory, RouteSpec, RouteTable, Router};
use penoos_ui_view::testing::RecordingRenderer;
use penoos_ui_view::{create_element, mount};

#[derive(Clone, PartialEq, Debug)]
struct Greeting(&'static str);

impl Provider for Greeting {}

#[test]
fn the_nearest_provider_wins_and_the_parent_is_untouched() {
    assert!(
        nearest::<Greeting>().is_none(),
        "nothing is installed outside a scope"
    );

    let root = Scope::new();
    root.run(|| {
        install(&Greeting("root")).unwrap();
        assert_eq!(nearest::<Greeting>(), Some(Greeting("root")));

        let card = Scope::new();
        card.run(|| {
            install(&Greeting("card")).unwrap();
            assert_eq!(nearest::<Greeting>(), Some(Greeting("card")));
        });
        assert_eq!(nearest::<Greeting>(), Some(Greeting("root")));
    });
    root.dispose();
}

#[test]
fn a_subtree_can_override_the_theme() {
    let root = Scope::new();
    root.run(|| {
        ThemeProvider::new(ThemeMode::Light).install().unwrap();
        let panel = Scope::new();
        panel.run(|| {
            ThemeProvider::new(ThemeMode::Dark).install().unwrap();
            assert_eq!(use_theme().unwrap().resolved(), Resolved::Dark);
        });
        assert_eq!(use_theme().unwrap().resolved(), Resolved::Light);
    });
    root.dispose();
}

#[test]
fn system_mode_follows_the_system_preference_and_fixed_modes_ignore_it() {
    let theme = ThemeProvider::new(ThemeMode::System);
    assert_eq!(theme.resolved(), Resolved::Light);
    theme.set_system_dark(true);
    assert_eq!(theme.resolved(), Resolved::Dark);

    theme.set_mode(ThemeMode::Light);
    assert_eq!(
        theme.resolved(),
        Resolved::Light,
        "a fixed mode wins over the system"
    );
    theme.set_mode(ThemeMode::Dark);
    theme.set_system_dark(false);
    assert_eq!(theme.resolved(), Resolved::Dark);
    assert_eq!(ThemeMode::default(), ThemeMode::System);
}

#[test]
fn the_theme_is_written_to_a_node_and_follows_changes() {
    let theme = ThemeProvider::fake();
    let m = mount(
        |r| {
            let root = create_element(r, "html");
            theme.bind(r, &root);
            root
        },
        RecordingRenderer::new(),
    );
    let read = |m: &penoos_ui_view::Mounted<RecordingRenderer>| {
        let r = m.renderer.borrow();
        (
            r.attr(m.root, "data-theme").map(str::to_owned),
            r.style(m.root, "color-scheme").map(str::to_owned),
        )
    };
    assert_eq!(read(&m), (Some("light".into()), Some("light".into())));

    theme.set_mode(ThemeMode::System);
    theme.set_system_dark(true);
    assert_eq!(read(&m), (Some("dark".into()), Some("dark".into())));
}

#[test]
fn effects_react_to_theme_changes() {
    let theme = ThemeProvider::fake();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    effect(move || sink.borrow_mut().push(theme.resolved()));
    theme.set_mode(ThemeMode::Dark);
    theme.set_mode(ThemeMode::Dark);
    assert_eq!(seen.borrow()[0], Resolved::Light);
    assert_eq!(*seen.borrow().last().unwrap(), Resolved::Dark);
}

#[test]
fn form_factors_follow_the_width_breakpoints() {
    for (width, factor) in [
        (320.0, FormFactor::Compact),
        (599.9, FormFactor::Compact),
        (600.0, FormFactor::Medium),
        (839.9, FormFactor::Medium),
        (840.0, FormFactor::Expanded),
        (3840.0, FormFactor::Expanded),
    ] {
        assert_eq!(FormFactor::from_width(width), factor, "{width}");
    }
}

#[test]
fn the_sidebar_is_a_drawer_when_compact_and_a_column_otherwise() {
    let layout = LayoutProvider::fake();
    assert_eq!(layout.sidebar_mode(), SidebarMode::Persistent);
    assert!(layout.sidebar_visible());

    layout.set_width(375.0);
    assert_eq!(layout.sidebar_mode(), SidebarMode::Drawer);
    assert!(!layout.sidebar_visible());
    layout.toggle_sidebar();
    assert!(layout.sidebar_visible());

    layout.set_width(1024.0);
    assert!(layout.sidebar_visible(), "persistent now");
    layout.set_width(375.0);
    assert!(
        !layout.sidebar_visible(),
        "growing past compact closed the drawer"
    );
}

#[derive(Clone, Default)]
struct Meta {
    layout: Option<&'static str>,
}

fn router(start: &str) -> Router<Meta> {
    let mut table = RouteTable::new();
    table
        .add(RouteSpec::with_meta(
            "/",
            Meta {
                layout: Some("app"),
            },
        ))
        .unwrap();
    table
        .add(RouteSpec::with_meta(
            "/login",
            Meta {
                layout: Some("auth"),
            },
        ))
        .unwrap();
    table
        .add(RouteSpec::with_meta("/print", Meta::default()))
        .unwrap();
    Router::new(table, MemoryHistory::new(start))
}

#[test]
fn the_shell_follows_the_routes_layout_meta() {
    let router = router("/");
    let layout = LayoutProvider::new();
    layout.follow_router(&router, |meta| meta.layout);
    assert_eq!(layout.shell(), "app", "set at once for the current route");

    router.navigate("/login");
    assert_eq!(layout.shell(), "auth");
    router.navigate("/print");
    assert_eq!(
        layout.shell(),
        DEFAULT_SHELL,
        "a route without layout is bare"
    );
    router.navigate("/nowhere");
    assert_eq!(layout.shell(), DEFAULT_SHELL);
}

#[test]
fn navigating_closes_the_drawer() {
    let router = router("/");
    let layout = LayoutProvider::new();
    layout.set_width(400.0);
    layout.follow_router(&router, |meta| meta.layout);
    layout.toggle_sidebar();
    assert!(layout.sidebar_visible());
    router.navigate("/login");
    assert!(!layout.sidebar_visible());
}

#[test]
fn layout_is_found_through_context_and_absent_without_a_provider() {
    assert!(use_layout().is_none());
    let scope = Scope::new();
    scope.run(|| {
        LayoutProvider::new().install().unwrap();
        assert_eq!(use_layout().unwrap().shell(), DEFAULT_SHELL);
    });
    scope.dispose();
}
