//! Development server for `penoos dev`: a static file server with reload events, a file watcher,
//! and the change classifier for hot reload.

pub mod hub;
pub mod server;
pub mod watch;

use penoos_ui_hot_reload::{ChangeKind, Debouncer, Patch, TemplateId};

/// A file changed in the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChange {
    /// Changed file path.
    pub path: String,
    /// Classified reload strategy.
    pub kind: ChangeKind,
}

/// Classifies a file path and change into a reload strategy.
pub fn classify(path: &str) -> ChangeKind {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".css")
        || lower.ends_with(".scss")
        || lower.ends_with(".less")
        || lower.ends_with(".toml") && lower.ends_with("theme.toml")
    {
        ChangeKind::StyleSwap
    } else if lower.ends_with(".rs") && lower.contains("view!") {
        ChangeKind::ViewPatch
    } else if lower.ends_with(".rs") && lower.contains("component") {
        ChangeKind::ComponentRemount
    } else if lower.ends_with(".rs") {
        ChangeKind::LogicReload
    } else if lower.ends_with("penoos.toml") || lower.ends_with("cargo.toml") {
        ChangeKind::ConfigRestart
    } else {
        ChangeKind::LogicReload
    }
}

/// Dev server state: a debouncer and a patch log.
#[derive(Clone, Debug, Default)]
pub struct DevServer {
    /// Debounce state.
    pub debouncer: Debouncer,
    /// Patches waiting for the client.
    pub patches: Vec<Patch>,
}
impl DevServer {
    /// Creates an empty dev server state.
    pub fn new() -> Self {
        Self::default()
    }
    /// Records a file change and returns its reload strategy.
    pub fn change(&mut self, change: &FileChange) -> ChangeKind {
        self.debouncer.change();
        change.kind.clone()
    }
    /// Queues a hot-patch message.
    pub fn add_patch(&mut self, patch: Patch) {
        self.patches.push(patch)
    }
    /// Creates a remount instruction without a running server.
    pub fn remount(template: &str, reason: &str) {
        let _ = (TemplateId(template.into()), reason);
    }
}
