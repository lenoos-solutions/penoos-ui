//! A dashboard that adapts to the form factor, the locale, and the theme.
//!
//! - Compact widths show one column with the sidebar as a drawer opened by a button.
//! - Medium and expanded widths show a persistent sidebar, and expanded adds a second column.
//! - Every text comes from a catalog (English and Persian), and Persian switches the page to
//!   right-to-left.
//! - Colors come from the theme through tokens, so dark mode needs no code here.
//!
//! The view is written once against `Renderer`, so it renders on the server and in the browser.

use penoos_ui_components::{
    AlertVariant, BadgeVariant, CardProps, Orientation, ToggleProps, alert, badge, card, progress,
    separator, switch,
};
use penoos_ui_i18n::{Catalog, LocaleProvider, t};
use penoos_ui_providers::{LayoutProvider, ThemeProvider, layout_switch};
use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    Branch, Model, Renderer, Shared, Slot, append_child, create_element, create_text, set_attribute,
};

/// English messages.
pub const EN: &str = r##"
"dash.title" = "Dashboard"
"dash.menu" = "Menu"
"dash.close" = "Close menu"
"dash.nav.overview" = "Overview"
"dash.nav.reports" = "Reports"
"dash.stats" = "Statistics"
"dash.users" = "{count, plural, one {# active user} other {# active users}}"
"dash.quota" = "Storage used"
"dash.alert.title" = "Heads up"
"dash.alert.body" = "Your plan renews on {date}."
"dash.dark" = "Dark mode"
"dash.new" = "New"
"##;

/// Persian messages.
pub const FA: &str = r##"
"dash.title" = "داشبورد"
"dash.menu" = "منو"
"dash.close" = "بستن منو"
"dash.nav.overview" = "نمای کلی"
"dash.nav.reports" = "گزارش‌ها"
"dash.stats" = "آمار"
"dash.users" = "{count, plural, one {# کاربر فعال} other {# کاربر فعال}}"
"dash.quota" = "فضای استفاده‌شده"
"dash.alert.title" = "توجه"
"dash.alert.body" = "اشتراک شما در {date} تمدید می‌شود."
"dash.dark" = "حالت تاریک"
"dash.new" = "جدید"
"##;

/// Everything the dashboard needs from the app: the providers and some data.
#[derive(Clone)]
pub struct Context {
    /// Localization.
    pub i18n: LocaleProvider,
    /// The layout: shell, form factor, and sidebar.
    pub layout: LayoutProvider,
    /// The theme.
    pub theme: ThemeProvider,
    /// Active users.
    pub users: Signal<u32>,
    /// Storage used, from 0 to 100.
    pub quota: Signal<f64>,
}

impl Context {
    /// A context with English and Persian catalogs loaded.
    ///
    /// # Panics
    ///
    /// Panics if the built-in catalogs are invalid, which a test would catch.
    pub fn new() -> Self {
        let i18n = LocaleProvider::new(&["en", "fa"], "en").expect("valid tags");
        i18n.add_catalog("en", Catalog::from_toml(EN).expect("valid catalog"))
            .expect("en is supported");
        i18n.add_catalog("fa", Catalog::from_toml(FA).expect("valid catalog"))
            .expect("fa is supported");
        Self {
            i18n,
            layout: LayoutProvider::new(),
            theme: ThemeProvider::fake(),
            users: Signal::new(1),
            quota: Signal::new(40.0),
        }
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

/// A text node that follows the locale.
fn text<R: Renderer>(r: &Shared<R>, i18n: &LocaleProvider, key: &'static str) -> R::Node {
    let node = create_text(r, "");
    let (r, i18n, target) = (Shared::clone(r), i18n.clone(), node.clone());
    penoos_ui_reactive::effect(move || penoos_ui_view::set_text(&r, &target, &t!(i18n, key)));
    node
}

fn heading<R: Renderer>(r: &Shared<R>, i18n: &LocaleProvider, key: &'static str) -> R::Node {
    let h = create_element(r, "h2");
    append_child(r, &h, &text(r, i18n, key));
    h
}

/// The navigation list. Items are ghost buttons, with labels that follow the locale.
fn nav<R: Renderer>(r: &Shared<R>, cx: &Context) -> R::Node {
    let nav = create_element(r, "nav");
    set_attribute(r, &nav, "aria-label", "Main");
    let list = create_element(r, "ul");
    for key in ["dash.nav.overview", "dash.nav.reports"] {
        let item = create_element(r, "li");
        let entry = create_element(r, "button");
        set_attribute(r, &entry, "type", "button");
        set_attribute(
            r,
            &entry,
            "class",
            "penoos-button penoos-button--ghost penoos-button--md",
        );
        append_child(r, &entry, &text(r, &cx.i18n, key));
        append_child(r, &item, &entry);
        append_child(r, &list, &item);
    }
    append_child(r, &nav, &list);
    nav
}

/// The statistics column.
fn stats<R: Renderer>(r: &Shared<R>, cx: &Context) -> R::Node {
    let section = create_element(r, "section");
    append_child(r, &section, &heading(r, &cx.i18n, "dash.stats"));

    let users = create_element(r, "p");
    let (r2, i18n, users_signal, target) = (
        Shared::clone(r),
        cx.i18n.clone(),
        cx.users,
        create_text(r, ""),
    );
    {
        let target = target.clone();
        penoos_ui_reactive::effect(move || {
            let text = t!(i18n, "dash.users", count = users_signal.get());
            penoos_ui_view::set_text(&r2, &target, &text);
        });
    }
    append_child(r, &users, &target);
    append_child(r, &section, &users);
    append_child(
        r,
        &section,
        &badge(r, &t!(cx.i18n, "dash.new"), BadgeVariant::Accent),
    );

    let quota = create_element(r, "div");
    append_child(r, &quota, &text(r, &cx.i18n, "dash.quota"));
    append_child(
        r,
        &quota,
        &progress(r, &t!(cx.i18n, "dash.quota"), Some(cx.quota), 100.0),
    );
    append_child(r, &section, &quota);
    section
}

/// The body: an alert, the statistics, and a theme switch, in a card.
fn body<R: Renderer>(r: &Shared<R>, cx: &Context, columns: u8) -> R::Node {
    let main = create_element(r, "main");
    set_attribute(r, &main, "data-columns", &columns.to_string());
    let i18n = &cx.i18n;
    append_child(
        r,
        &main,
        &alert(
            r,
            AlertVariant::Info,
            &t!(i18n, "dash.alert.title"),
            &t!(i18n, "dash.alert.body", date = "2026-12-01"),
        ),
    );
    let content = {
        let cx = cx.clone();
        Slot::<R>::new(move |r| stats(r, &cx))
    };
    append_child(
        r,
        &main,
        &card(
            r,
            CardProps::new("stats").title("Stats").heading_level(2),
            &content,
        ),
    );
    append_child(r, &main, &separator(r, Orientation::Horizontal, true));
    let dark = Signal::new(false);
    append_child(
        r,
        &main,
        &switch(
            r,
            ToggleProps::new("dark", &t!(i18n, "dash.dark"), Model::new(dark)),
        ),
    );
    main
}

/// The part of the page that depends on the form factor.
fn layout_body<R: Renderer>(r: &Shared<R>, cx: &Context) -> R::Node {
    let wrapper = create_element(r, "div");
    let (compact_cx, medium_cx, expanded_cx) = (cx.clone(), cx.clone(), cx.clone());
    let compact: Branch<R> = Box::new(move |r| {
        let shell = create_element(r, "div");
        set_attribute(r, &shell, "data-layout", "compact");
        let drawer = create_element(r, "div");
        set_attribute(r, &drawer, "role", "dialog");
        set_attribute(r, &drawer, "aria-label", &t!(compact_cx.i18n, "dash.menu"));
        append_child(r, &drawer, &nav(r, &compact_cx));
        append_child(r, &shell, &drawer);
        append_child(r, &shell, &body(r, &compact_cx, 1));
        shell
    });
    let medium: Branch<R> = Box::new(move |r| {
        let shell = create_element(r, "div");
        set_attribute(r, &shell, "data-layout", "medium");
        append_child(r, &shell, &nav(r, &medium_cx));
        append_child(r, &shell, &body(r, &medium_cx, 1));
        shell
    });
    let expanded: Branch<R> = Box::new(move |r| {
        let shell = create_element(r, "div");
        set_attribute(r, &shell, "data-layout", "expanded");
        append_child(r, &shell, &nav(r, &expanded_cx));
        append_child(r, &shell, &body(r, &expanded_cx, 2));
        shell
    });
    layout_switch(
        r,
        &wrapper,
        &cx.layout,
        compact,
        Some(medium),
        Some(expanded),
    );
    wrapper
}

/// Builds the dashboard for the current form factor.
pub fn dashboard<R: Renderer>(r: &Shared<R>, cx: &Context) -> R::Node {
    let root = create_element(r, "div");
    set_attribute(r, &root, "class", "dashboard");
    // Direction and language follow the locale.
    {
        let (r2, i18n, node) = (Shared::clone(r), cx.i18n.clone(), root.clone());
        penoos_ui_reactive::effect(move || {
            set_attribute(&r2, &node, "dir", i18n.direction().as_str());
            set_attribute(&r2, &node, "lang", &i18n.locale());
        });
    }
    cx.theme.bind(r, &root);

    let header = create_element(r, "header");
    let title = create_element(r, "h1");
    append_child(r, &title, &text(r, &cx.i18n, "dash.title"));
    append_child(r, &header, &title);
    append_child(r, &root, &header);

    // Component labels are strings fixed when a component is built, so a locale change rebuilds
    // the body. The header above keeps following the locale through `text`.
    let host = create_element(r, "div");
    let count = cx.i18n.supported().len();
    let branches: Vec<Branch<R>> = (0..count)
        .map(|_| {
            let cx = cx.clone();
            let branch: Branch<R> = Box::new(move |r| layout_body(r, &cx));
            branch
        })
        .collect();
    let i18n = cx.i18n.clone();
    penoos_ui_view::switch(
        r,
        &host,
        move || {
            let current = i18n.locale();
            i18n.supported().iter().position(|l| *l == current)
        },
        branches,
    );
    append_child(r, &root, &host);
    root
}
