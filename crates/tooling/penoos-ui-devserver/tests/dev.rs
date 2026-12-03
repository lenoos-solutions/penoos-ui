//! Dev server change classifier tests.

use penoos_ui_devserver::{DevServer, FileChange, classify};
use penoos_ui_hot_reload::ChangeKind;

#[test]
fn classifies_css_rust_config_and_view_changes() {
    assert_eq!(classify("src/app.css"), ChangeKind::StyleSwap);
    assert_eq!(classify("src/app.rs"), ChangeKind::LogicReload);
    assert_eq!(classify("penoos.toml"), ChangeKind::ConfigRestart)
}
#[test]
fn dev_server_debounces_and_records_patches() {
    let mut d = DevServer::new();
    assert_eq!(
        d.change(&FileChange {
            path: "src/app.css".into(),
            kind: ChangeKind::StyleSwap
        }),
        ChangeKind::StyleSwap
    );
    assert_eq!(d.debouncer.generation, 1);
    d.add_patch(penoos_ui_hot_reload::Patch::Reload {
        reason: "test".into(),
    });
    assert_eq!(d.patches.len(), 1)
}
