//! The browser page: a search field, a category filter, a count, and the sorted list of
//! component cards. The list is rebuilt when the search or the category changes.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_backend_web::WebRenderer;
use penoos_ui_components::{
    BadgeVariant, InputKind, SelectOption, SelectProps, TextFieldProps, badge, select, text_field,
};
use penoos_ui_reactive::{Scope, Signal, effect, untrack};
use penoos_ui_view::{Model, Renderer, Shared, create_text};

use crate::catalog::{ENTRIES, Entry};
use crate::{demos, search};

/// The repository's `develop` branch, where the component pages and sources are linked.
const REPO: &str = "https://github.com/lenoos-solutions/penoos-ui/blob/develop";
const DOCS: &str = "crates/ui/penoos-ui-components/docs/components";
const SOURCES: &str = "crates/ui/penoos-ui-components/src";

/// Keeps the page alive. Dropping it disposes the search effect.
pub struct GalleryHandle {
    /// The search text. Writing it updates the list.
    pub query: Signal<String>,
    /// The category filter, or `search::ALL_CATEGORIES`.
    pub category: Signal<String>,
    _scope: Scope,
    _renderer: Shared<WebRenderer>,
}

/// Builds the gallery inside `host` and returns the handle that keeps it alive.
pub fn mount_gallery(host: &web_sys::Node) -> GalleryHandle {
    let r: Shared<WebRenderer> = Rc::new(RefCell::new(
        WebRenderer::new().expect("a browser document is available"),
    ));
    let query = Signal::new(String::new());
    let category = Signal::new(search::ALL_CATEGORIES.to_string());

    let mut options = vec![SelectOption::new(search::ALL_CATEGORIES, "All categories")];
    options.extend(
        search::categories()
            .into_iter()
            .map(|c| SelectOption::new(c, c)),
    );

    let search_field = text_field(
        &r,
        TextFieldProps::new("gallery-search", "Search components", Model::new(query))
            .kind(InputKind::Search)
            .placeholder("Try: date, dialog, loading"),
    );
    let category_field = select(
        &r,
        SelectProps::new("gallery-category", "Category", Model::new(category)).options(options),
    );
    let status = el(&r, "p", Some("gallery-status"), None);
    let status_text = r.borrow_mut().create_text("");
    r.borrow_mut().append_child(&status, &status_text);
    let list = el(&r, "div", Some("gallery-list"), None);

    let root = el(&r, "main", Some("gallery"), None);
    let heading = el(&r, "h1", None, Some("Penoos UI components"));
    let intro = el(
        &r,
        "p",
        None,
        Some(
            "Every component in the library, with live variants. Search by name, purpose, or source file.",
        ),
    );
    for child in [
        heading,
        intro,
        search_field,
        category_field,
        status,
        list.clone(),
    ] {
        r.borrow_mut().append_child(&root, &child);
    }
    r.borrow_mut().append_child(&host.clone().into(), &root);

    let rendered: Shared<Vec<<WebRenderer as Renderer>::Node>> = Rc::new(RefCell::new(Vec::new()));
    let scope = Scope::new();
    {
        let r = Rc::clone(&r);
        let rendered = Rc::clone(&rendered);
        scope.run(|| {
            effect(move || {
                let q = query.get();
                let c = category.get();
                untrack(|| {
                    rebuild(&r, &list, &rendered, &status_text, &q, &c);
                });
            });
        });
    }

    GalleryHandle {
        query,
        category,
        _scope: scope,
        _renderer: r,
    }
}

/// Replaces the cards in `list` with the entries that match `query` and `category`.
fn rebuild(
    r: &Shared<WebRenderer>,
    list: &<WebRenderer as Renderer>::Node,
    rendered: &Shared<Vec<<WebRenderer as Renderer>::Node>>,
    status_text: &<WebRenderer as Renderer>::Node,
    query: &str,
    category: &str,
) {
    for old in rendered.borrow_mut().drain(..) {
        r.borrow_mut().remove_child(list, &old);
    }
    let found = search::select(query, category);
    let message = if found.is_empty() {
        "No component matches. Try a shorter word or another category.".to_string()
    } else {
        format!(
            "Showing {} of {} components, sorted by name.",
            found.len(),
            ENTRIES.len()
        )
    };
    r.borrow_mut().set_text(status_text, &message);
    for entry in found {
        let card = card(r, entry);
        r.borrow_mut().append_child(list, &card);
        rendered.borrow_mut().push(card);
    }
}

/// One component: its name, category, summary, links, and live demo.
fn card(r: &Shared<WebRenderer>, entry: &Entry) -> <WebRenderer as Renderer>::Node {
    let section = el(r, "section", Some("gallery-card"), None);
    r.borrow_mut()
        .set_attribute(&section, "data-component", entry.id);
    let title_id = format!("gallery-{}-title", entry.id);
    r.borrow_mut()
        .set_attribute(&section, "aria-labelledby", &title_id);

    let header = el(r, "header", Some("gallery-card__header"), None);
    let title = el(r, "h2", None, Some(entry.title));
    r.borrow_mut().set_attribute(&title, "id", &title_id);
    let category = badge(r, entry.category, BadgeVariant::Default);
    r.borrow_mut().append_child(&header, &title);
    r.borrow_mut().append_child(&header, &category);

    let summary = el(r, "p", Some("gallery-card__summary"), Some(entry.summary));

    let links = el(r, "p", Some("gallery-card__links"), None);
    let page = link(
        r,
        &format!("{REPO}/{DOCS}/{}.md", entry.id),
        "Component page",
    );
    let source = link(
        r,
        &format!("{REPO}/{SOURCES}/{}", entry.source),
        &format!("Source: {}", entry.source),
    );
    r.borrow_mut().append_child(&links, &page);
    r.borrow_mut().append_child(&links, &source);

    let demo_box = el(r, "div", Some("gallery-card__demo"), None);
    let demo = demos::render(entry.id, r)
        .unwrap_or_else(|| create_text(r, "No live demo for this component yet."));
    r.borrow_mut().append_child(&demo_box, &demo);

    for child in [header, summary, links, demo_box] {
        r.borrow_mut().append_child(&section, &child);
    }
    section
}

fn el(
    r: &Shared<WebRenderer>,
    tag: &str,
    class: Option<&str>,
    text: Option<&str>,
) -> <WebRenderer as Renderer>::Node {
    let node = r.borrow_mut().create_element(tag);
    if let Some(class) = class {
        r.borrow_mut().set_class(&node, class, true);
    }
    if let Some(text) = text {
        let t = r.borrow_mut().create_text(text);
        r.borrow_mut().append_child(&node, &t);
    }
    node
}

fn link(r: &Shared<WebRenderer>, href: &str, text: &str) -> <WebRenderer as Renderer>::Node {
    let node = el(r, "a", None, Some(text));
    r.borrow_mut().set_attribute(&node, "href", href);
    r.borrow_mut().set_attribute(&node, "rel", "noopener");
    node
}
