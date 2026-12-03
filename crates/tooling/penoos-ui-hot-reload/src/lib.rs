//! Versioned view hot-patch protocol.

use std::fmt;

/// A stable template id derived from file path and block position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateId(pub String);

impl fmt::Display for TemplateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A static value in a view template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticValue {
    /// Path inside the template.
    pub path: String,
    /// The static value.
    pub value: String,
}

/// A protocol patch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Patch {
    /// A static value changed.
    Value {
        /// Template to patch.
        template: TemplateId,
        /// Path inside the template.
        path: String,
        /// New value.
        value: String,
    },
    /// A class changed.
    Class {
        /// Template to patch.
        template: TemplateId,
        /// Node path.
        path: String,
        /// Class name.
        class: String,
        /// Whether the class is enabled.
        enabled: bool,
    },
    /// Static structure changed and the nearest component must remount.
    Remount {
        /// Template to remount.
        template: TemplateId,
        /// Reason.
        reason: String,
    },
    /// A full reload is needed.
    Reload {
        /// Reason.
        reason: String,
    },
}

impl Patch {
    /// The template this patch targets, if it has one.
    pub fn template(&self) -> Option<&TemplateId> {
        match self {
            Self::Value { template, .. }
            | Self::Class { template, .. }
            | Self::Remount { template, .. } => Some(template),
            Self::Reload { .. } => None,
        }
    }
}

/// Snapshot of static values and structure by template.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// Static values for every template.
    pub values: Vec<(TemplateId, Vec<StaticValue>)>,
    /// Structure hashes for every template.
    pub hashes: Vec<(TemplateId, String)>,
}

impl Snapshot {
    /// Adds or replaces one template snapshot.
    pub fn add_template(&mut self, id: TemplateId, values: Vec<StaticValue>, structure_hash: &str) {
        if let Some((_, old)) = self.values.iter_mut().find(|(old_id, _)| *old_id == id) {
            *old = values;
        } else {
            self.values.push((id.clone(), values));
        }
        if let Some((_, old)) = self.hashes.iter_mut().find(|(old_id, _)| *old_id == id) {
            *old = structure_hash.to_owned();
        } else {
            self.hashes.push((id, structure_hash.to_owned()));
        }
    }
}

/// Diffs two snapshots.
pub fn diff(old: &Snapshot, new: &Snapshot) -> Vec<Patch> {
    let mut patches = Vec::new();
    for (id, values) in &new.values {
        if let Some((_, old_values)) = old.values.iter().find(|(old_id, _)| old_id == id) {
            for value in values {
                if let Some(old_value) = old_values.iter().find(|v| v.path == value.path) {
                    if old_value.value != value.value {
                        patches.push(Patch::Value {
                            template: id.clone(),
                            path: value.path.clone(),
                            value: value.value.clone(),
                        });
                    }
                } else {
                    patches.push(Patch::Value {
                        template: id.clone(),
                        path: value.path.clone(),
                        value: value.value.clone(),
                    });
                }
            }
        }
    }
    for (id, hash) in &new.hashes {
        if let Some((_, old_hash)) = old.hashes.iter().find(|(old_id, _)| old_id == id) {
            if old_hash != hash {
                patches.push(Patch::Remount {
                    template: id.clone(),
                    reason: "static structure changed".into(),
                });
            }
        } else {
            patches.push(Patch::Remount {
                template: id.clone(),
                reason: "new template".into(),
            });
        }
    }
    patches
}

/// A file change classified by the dev server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// Only static view values changed.
    ViewPatch,
    /// Styles or tokens changed.
    StyleSwap,
    /// Component structure changed.
    ComponentRemount,
    /// Rust logic changed and needs a rebuild/module swap.
    LogicReload,
    /// Server function code changed and the server restarts.
    ServerRestart,
    /// Project configuration changed and the dev server restarts.
    ConfigRestart,
}

/// Coalesces rapid file changes.
#[derive(Clone, Debug, Default)]
pub struct Debouncer {
    /// Generation of the newest change.
    pub generation: u64,
}

impl Debouncer {
    /// Empty debouncer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a change.
    pub fn change(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }

    /// Consumes the newest generation.
    pub fn consume(&mut self) -> u64 {
        let generation = self.generation;
        self.generation = 0;
        generation
    }
}
