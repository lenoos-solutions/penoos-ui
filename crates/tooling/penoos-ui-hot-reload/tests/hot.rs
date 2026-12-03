//! Hot patch snapshot and diff tests.

use penoos_ui_hot_reload::{ChangeKind, Debouncer, Patch, Snapshot, StaticValue, TemplateId, diff};

#[test]
fn value_changes_become_patches() {
    let id = TemplateId("src/app.rs:10".into());
    let mut old = Snapshot::default();
    old.add_template(
        id.clone(),
        vec![StaticValue {
            path: "text.0".into(),
            value: "Hello".into(),
        }],
        "same",
    );
    let mut new = old.clone();
    new.add_template(
        id.clone(),
        vec![StaticValue {
            path: "text.0".into(),
            value: "Hi".into(),
        }],
        "same",
    );
    assert_eq!(
        diff(&old, &new),
        vec![Patch::Value {
            template: id,
            path: "text.0".into(),
            value: "Hi".into()
        }]
    )
}
#[test]
fn structure_changes_remount() {
    let id = TemplateId("src/app.rs:10".into());
    let mut old = Snapshot::default();
    old.add_template(id.clone(), vec![], "hash-a");
    let mut new = old.clone();
    new.add_template(id.clone(), vec![], "hash-b");
    assert_eq!(
        diff(&old, &new),
        vec![Patch::Remount {
            template: id,
            reason: "static structure changed".into()
        }]
    )
}
#[test]
fn debouncer_coalesces_changes() {
    let mut d = Debouncer::new();
    assert_eq!(d.change(), 1);
    assert_eq!(d.change(), 2);
    assert_eq!(d.consume(), 2)
}
#[test]
fn change_kinds_cover_the_main_reload_classes() {
    assert_ne!(ChangeKind::ViewPatch, ChangeKind::LogicReload);
    assert_ne!(ChangeKind::StyleSwap, ChangeKind::ServerRestart)
}
