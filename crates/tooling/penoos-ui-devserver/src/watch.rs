//! Change detection for the watched folders. It compares modification times and sizes between
//! two scans.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Folder names that are never scanned: build output and dependencies.
const IGNORED_DIRS: &[&str] = &["target", "dist", "node_modules"];

/// The modification time and size of every watched file at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    files: BTreeMap<PathBuf, (SystemTime, u64)>,
}

impl Snapshot {
    /// Scans every root folder. Hidden folders and `IGNORED_DIRS` are skipped, and symbolic
    /// links are not followed, so a link cannot make the scan loop.
    pub fn scan(roots: &[PathBuf]) -> Self {
        let mut files = BTreeMap::new();
        for root in roots {
            visit(root, &mut files);
        }
        Self { files }
    }
}

fn visit(dir: &Path, files: &mut BTreeMap<PathBuf, (SystemTime, u64)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || IGNORED_DIRS.contains(&name.as_ref()) {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let path = entry.path();
        if meta.is_dir() {
            visit(&path, files);
        } else if let (true, Ok(modified)) = (meta.is_file(), meta.modified()) {
            files.insert(path, (modified, meta.len()));
        }
    }
}

/// The files added, removed, or changed between `old` and `new`, sorted.
pub fn changed(old: &Snapshot, new: &Snapshot) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = new
        .files
        .iter()
        .filter(|(path, stamp)| old.files.get(*path) != Some(stamp))
        .map(|(path, _)| path.clone())
        .collect();
    out.extend(
        old.files
            .keys()
            .filter(|path| !new.files.contains_key(*path))
            .cloned(),
    );
    out.sort();
    out
}
