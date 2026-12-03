//! Host tests for the catalog and every live demo. They run without a browser.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use penoos_ui_component_gallery::catalog::ENTRIES;
use penoos_ui_component_gallery::demos;
use penoos_ui_reactive::Scope;
use penoos_ui_view::Shared;
use penoos_ui_view::testing::RecordingRenderer;

fn components_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/ui/penoos-ui-components")
}

#[test]
fn every_catalog_entry_has_a_page_and_a_source_file() {
    for entry in ENTRIES {
        let page = components_dir()
            .join("docs/components")
            .join(format!("{}.md", entry.id));
        assert!(
            page.is_file(),
            "{}: missing page {}",
            entry.id,
            page.display()
        );
        let source = components_dir().join("src").join(entry.source);
        assert!(
            source.is_file(),
            "{}: missing source {}",
            entry.id,
            source.display()
        );
    }
}

#[test]
fn every_component_page_is_in_the_catalog() {
    let mut pages: Vec<String> = std::fs::read_dir(components_dir().join("docs/components"))
        .expect("the components docs folder exists")
        .map(|entry| {
            entry
                .expect("a readable entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".md") && name != "README.md")
        .map(|name| name.trim_end_matches(".md").to_owned())
        .collect();
    pages.sort();
    let mut ids: Vec<String> = ENTRIES.iter().map(|e| e.id.to_owned()).collect();
    ids.sort();
    assert_eq!(
        ids, pages,
        "catalog and component pages must list the same components"
    );
}

#[test]
fn ids_and_titles_are_unique() {
    let mut ids: Vec<&str> = ENTRIES.iter().map(|e| e.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), ENTRIES.len(), "duplicate catalog id");
    let mut titles: Vec<&str> = ENTRIES.iter().map(|e| e.title).collect();
    titles.sort_unstable();
    titles.dedup();
    assert_eq!(titles.len(), ENTRIES.len(), "duplicate catalog title");
}

#[test]
fn every_entry_renders_a_demo_with_content() {
    for entry in ENTRIES {
        let r: Shared<RecordingRenderer> = Rc::new(RefCell::new(RecordingRenderer::new()));
        let scope = Scope::new();
        let node = scope.run(|| demos::render(entry.id, &r));
        let node = node.unwrap_or_else(|| panic!("{}: no demo", entry.id));
        let children = r.borrow().children(node).len();
        assert!(children >= 1, "{}: the demo rendered no variant", entry.id);
    }
}

#[test]
fn an_unknown_id_has_no_demo() {
    let r: Shared<RecordingRenderer> = Rc::new(RefCell::new(RecordingRenderer::new()));
    assert!(demos::render("no-such-component", &r).is_none());
}
