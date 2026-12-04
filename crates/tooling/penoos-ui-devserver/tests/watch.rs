//! The file watcher: changes are reported, and build output and hidden folders are not.

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use penoos_ui_devserver::watch::{Snapshot, changed};

fn tree(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("penoos-dev-watch-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("src")).unwrap();
    fs::create_dir_all(base.join("dist")).unwrap();
    fs::create_dir_all(base.join(".git")).unwrap();
    fs::write(base.join("src/app.rs"), "fn main() {}").unwrap();
    fs::write(base.join("dist/app.wasm"), "old").unwrap();
    fs::write(base.join(".git/HEAD"), "ref").unwrap();
    base
}

#[test]
fn reports_a_changed_source_file() {
    let base = tree("changed");
    let roots = [base.clone()];
    let before = Snapshot::scan(&roots);
    thread::sleep(Duration::from_millis(20));
    fs::write(base.join("src/app.rs"), "fn main() { println!(\"hi\"); }").unwrap();
    let after = Snapshot::scan(&roots);
    assert_eq!(changed(&before, &after), vec![base.join("src/app.rs")]);
}

#[test]
fn reports_a_new_and_a_removed_file() {
    let base = tree("added-removed");
    let roots = [base.clone()];
    let before = Snapshot::scan(&roots);
    fs::write(base.join("src/new.rs"), "").unwrap();
    fs::remove_file(base.join("src/app.rs")).unwrap();
    let after = Snapshot::scan(&roots);
    assert_eq!(
        changed(&before, &after),
        vec![base.join("src/app.rs"), base.join("src/new.rs")]
    );
}

#[test]
fn ignores_build_output_and_hidden_folders() {
    let base = tree("ignored");
    let roots = [base.clone()];
    let before = Snapshot::scan(&roots);
    thread::sleep(Duration::from_millis(20));
    fs::write(base.join("dist/app.wasm"), "new").unwrap();
    fs::write(base.join(".git/HEAD"), "other").unwrap();
    let after = Snapshot::scan(&roots);
    assert!(changed(&before, &after).is_empty());
}
