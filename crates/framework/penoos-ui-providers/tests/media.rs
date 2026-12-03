//! Media queries as signals, and the responsive helpers.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_providers::{
    FakeMedia, FormFactor, LayoutProvider, MIN_EXPANDED, MIN_MEDIUM, MediaSource, PREFERS_DARK,
    Resolved, Responsive, ThemeMode, ThemeProvider, layout_switch, use_media_query,
};
use penoos_ui_reactive::{Scope, effect};
use penoos_ui_view::testing::RecordingRenderer;
use penoos_ui_view::{Branch, Mounted, Shared, create_element, create_text, mount};

type R = RecordingRenderer;

fn source() -> (Rc<FakeMedia>, Rc<dyn MediaSource>) {
    let fake = FakeMedia::new();
    let dynamic: Rc<dyn MediaSource> = Rc::new(Rc::clone(&fake));
    (fake, dynamic)
}

#[test]
fn a_query_becomes_a_signal_that_follows_the_source() {
    let (fake, media) = source();
    fake.set("(min-width: 100px)", true);
    let signal = use_media_query(&media, "(min-width: 100px)");
    assert!(signal.get(), "it starts with the current answer");

    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    effect(move || sink.borrow_mut().push(signal.get()));
    fake.set("(min-width: 100px)", false);
    fake.set("(min-width: 100px)", true);
    fake.set("(other)", true);
    assert_eq!(
        *seen.borrow(),
        [true, false, true],
        "other queries do not disturb it"
    );
}

#[test]
fn the_listener_is_removed_when_the_scope_is_disposed() {
    let (fake, media) = source();
    let scope = Scope::new();
    let signal = scope.run(|| use_media_query(&media, "(q)"));
    assert_eq!(fake.listener_count(), 1);
    fake.set("(q)", true);
    assert!(signal.get());

    scope.dispose();
    assert_eq!(fake.listener_count(), 0);
}

#[test]
fn the_theme_follows_the_system_preference() {
    let (fake, media) = source();
    let theme = ThemeProvider::new(ThemeMode::System);
    theme.follow_system(&media);
    assert_eq!(theme.resolved(), Resolved::Light);
    fake.set(PREFERS_DARK, true);
    assert_eq!(theme.resolved(), Resolved::Dark);
    fake.set(PREFERS_DARK, false);
    assert_eq!(theme.resolved(), Resolved::Light);
}

#[test]
fn the_form_factor_follows_the_width_breakpoints() {
    let (fake, media) = source();
    let layout = LayoutProvider::new();
    layout.follow_media(&media);
    assert_eq!(layout.form_factor(), FormFactor::Compact);

    fake.set(MIN_MEDIUM, true);
    assert_eq!(layout.form_factor(), FormFactor::Medium);
    fake.set(MIN_EXPANDED, true);
    assert_eq!(layout.form_factor(), FormFactor::Expanded);
    fake.set(MIN_EXPANDED, false);
    assert_eq!(layout.form_factor(), FormFactor::Medium);
    fake.set(MIN_MEDIUM, false);
    assert_eq!(layout.form_factor(), FormFactor::Compact);
}

#[test]
fn a_responsive_value_is_picked_per_form_factor_and_falls_back_mobile_first() {
    let all = Responsive::all(1);
    assert_eq!((all.compact, all.medium, all.expanded), (1, 1, 1));
    let cols = Responsive::new(1, Some(2), Some(4));
    assert_eq!(cols.at(FormFactor::Compact), 1);
    assert_eq!(cols.at(FormFactor::Medium), 2);
    assert_eq!(cols.at(FormFactor::Expanded), 4);
    let sparse = Responsive::new(1, None, Some(4));
    assert_eq!(
        (sparse.medium, sparse.expanded),
        (1, 4),
        "medium inherits compact"
    );
    let tablet = Responsive::new(1, Some(2), None);
    assert_eq!(tablet.expanded, 2, "expanded inherits medium");

    let layout = LayoutProvider::new();
    layout.set_width(700.0);
    assert_eq!(cols.pick(&layout), 2);
}

fn text(m: &Mounted<R>) -> String {
    let r = m.renderer.borrow();
    r.children(m.root)
        .iter()
        .filter_map(|c| r.text(*c))
        .filter(|t| !t.is_empty())
        .collect()
}

fn branch(label: &'static str) -> Branch<R> {
    Box::new(move |r: &Shared<R>| create_text(r, label))
}

#[test]
fn the_layout_switch_builds_only_the_view_for_the_current_form_factor() {
    let layout = LayoutProvider::new();
    layout.set_width(400.0);
    let built = Rc::new(RefCell::new(Vec::new()));
    let (b1, b2, b3) = (Rc::clone(&built), Rc::clone(&built), Rc::clone(&built));
    let m = mount(
        move |r| {
            let host = create_element(r, "div");
            layout_switch(
                r,
                &host,
                &layout,
                Box::new(move |r: &Shared<R>| {
                    b1.borrow_mut().push("compact");
                    create_text(r, "phone")
                }),
                Some(Box::new(move |r: &Shared<R>| {
                    b2.borrow_mut().push("medium");
                    create_text(r, "tablet")
                })),
                Some(Box::new(move |r: &Shared<R>| {
                    b3.borrow_mut().push("expanded");
                    create_text(r, "desktop")
                })),
            );
            host
        },
        RecordingRenderer::new(),
    );
    assert_eq!(text(&m), "phone");
    assert_eq!(
        *built.borrow(),
        ["compact"],
        "the other views are not built"
    );

    layout.set_width(700.0);
    assert_eq!(text(&m), "tablet");
    layout.set_width(1200.0);
    assert_eq!(text(&m), "desktop");
    layout.set_width(1300.0);
    assert_eq!(
        built.borrow().len(),
        3,
        "a width inside the same form factor builds nothing"
    );
}

#[test]
fn missing_views_fall_back_to_the_nearest_smaller_one() {
    let layout = LayoutProvider::new();
    layout.set_width(1200.0);
    let m = mount(
        move |r| {
            let host = create_element(r, "div");
            layout_switch(
                r,
                &host,
                &layout,
                branch("phone"),
                Some(branch("tablet")),
                None,
            );
            host
        },
        RecordingRenderer::new(),
    );
    assert_eq!(text(&m), "tablet", "no desktop view, so the tablet view");
    layout.set_width(300.0);
    assert_eq!(text(&m), "phone");

    let only = LayoutProvider::new();
    only.set_width(1200.0);
    let m = mount(
        move |r| {
            let host = create_element(r, "div");
            layout_switch(r, &host, &only, branch("phone"), None, None);
            host
        },
        RecordingRenderer::new(),
    );
    assert_eq!(text(&m), "phone");
}
