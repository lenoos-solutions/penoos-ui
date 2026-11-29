//! The component registry (doc 07 §2 and §3).
//!
//! A component is a folder `registry/components/<name>/` with a `component.toml` manifest. The
//! manifest lists the component's version, description, dependencies, the design tokens it uses,
//! the source files that `penoos add` copies, and its accessibility notes.
//!
//! [`build_index`] reads every manifest, validates it, and records a SHA-256 checksum per file.
//! The result is a static `index.json` that can be hosted anywhere, so a team can publish a
//! private registry. The checksums let `penoos add` and `penoos update` tell a pristine copy
//! from one the user edited, and refuse to overwrite an edit without showing a diff.
//!
//! Validation covers: names and versions, relative file paths that stay inside the repository,
//! dependencies that exist and do not form a cycle, and tokens that exist in the built-in theme.

mod sha256;

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Component as PathPart, Path};

use penoos_json::{parse, to_json_string, Value};
use penoos_ui_tokens::toml::{parse as parse_toml, Value as Toml};
use penoos_ui_tokens::{Mode, Theme};

pub use sha256::sha256_hex;

/// The registry format version written to the index.
pub const FORMAT_VERSION: u32 = 1;

/// One file of a component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    /// The path relative to the repository root, with `/` separators.
    pub path: String,
    /// The SHA-256 of the file, in lower-case hex.
    pub sha256: String,
}

/// A registry entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    /// The name, in kebab-case. It equals the folder name.
    pub name: String,
    /// The version, as `major.minor.patch`.
    pub version: String,
    /// One line describing the component.
    pub description: String,
    /// Components this one needs.
    pub deps: Vec<String>,
    /// Design tokens the component uses, such as `color.accent`.
    pub tokens: Vec<String>,
    /// The files to copy.
    pub files: Vec<FileEntry>,
    /// A sentence on how the component stays accessible.
    pub a11y: String,
}

/// The static index of a registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Index {
    /// Components, sorted by name.
    pub components: Vec<Component>,
}

/// What can go wrong when reading or using a registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// A file or folder could not be read.
    Io {
        /// The path.
        path: String,
        /// The reason.
        reason: String,
    },
    /// A manifest is not valid.
    Manifest {
        /// The component folder.
        component: String,
        /// What is wrong.
        message: String,
    },
    /// A dependency names a component that is not in the registry.
    UnknownDependency {
        /// The component with the dependency.
        component: String,
        /// The missing name.
        dependency: String,
    },
    /// A name was asked for that is not in the registry.
    UnknownComponent(String),
    /// Components depend on each other in a loop.
    Cycle(Vec<String>),
    /// The index text is not a valid index.
    BadIndex(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, reason } => write!(f, "cannot read `{path}`: {reason}"),
            Self::Manifest { component, message } => {
                write!(f, "component `{component}`: {message}")
            }
            Self::UnknownDependency {
                component,
                dependency,
            } => {
                write!(
                    f,
                    "component `{component}` depends on unknown `{dependency}`"
                )
            }
            Self::UnknownComponent(name) => write!(f, "no component named `{name}`"),
            Self::Cycle(path) => write!(f, "dependency cycle: {}", path.join(" -> ")),
            Self::BadIndex(why) => write!(f, "invalid index: {why}"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// How a copied file differs from the index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DriftKind {
    /// The file is missing.
    Missing,
    /// The file exists with a different checksum.
    Modified,
}

/// A file that does not match the index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drift {
    /// The component the file belongs to.
    pub component: String,
    /// The file path.
    pub path: String,
    /// How it differs.
    pub kind: DriftKind,
}

fn manifest_error(component: &str, message: impl Into<String>) -> RegistryError {
    RegistryError::Manifest {
        component: component.to_owned(),
        message: message.into(),
    }
}

fn is_kebab(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.ends_with('-')
        && !name.contains("--")
}

fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.chars().all(|c| c.is_ascii_digit())
                && (p.len() == 1 || !p.starts_with('0'))
        })
}

/// A path that stays inside the repository: relative, `/`-separated, no `..`, no root.
fn is_safe_relative(path: &str) -> bool {
    !path.is_empty()
        && !path.contains('\\')
        && Path::new(path)
            .components()
            .all(|part| matches!(part, PathPart::Normal(_)))
}

fn read(path: &Path) -> Result<Vec<u8>, RegistryError> {
    std::fs::read(path).map_err(|e| RegistryError::Io {
        path: path.display().to_string(),
        reason: e.to_string(),
    })
}

fn string_list(
    component: &str,
    key: &str,
    value: Option<&Toml>,
) -> Result<Vec<String>, RegistryError> {
    match value {
        None => Ok(Vec::new()),
        Some(Toml::Array(items)) => items
            .iter()
            .map(|item| match item {
                Toml::String(s) => Ok(s.clone()),
                _ => Err(manifest_error(
                    component,
                    format!("`{key}` must be a list of strings"),
                )),
            })
            .collect(),
        Some(_) => Err(manifest_error(
            component,
            format!("`{key}` must be a list of strings"),
        )),
    }
}

/// Reads and validates one manifest. File checksums are filled in from `repo_root`.
fn read_component(
    repo_root: &Path,
    folder: &str,
    source: &str,
) -> Result<Component, RegistryError> {
    let entries = parse_toml(source).map_err(|e| manifest_error(folder, e.to_string()))?;
    let get = |key: &str| {
        entries
            .iter()
            .find(|(path, _)| path == &format!("component.{key}"))
            .map(|(_, value)| value)
    };
    let text = |key: &str| match get(key) {
        Some(Toml::String(s)) if !s.trim().is_empty() => Ok(s.clone()),
        Some(_) => Err(manifest_error(
            folder,
            format!("`{key}` must be a non-empty string"),
        )),
        None => Err(manifest_error(folder, format!("`{key}` is missing"))),
    };
    for (path, _) in &entries {
        let known = [
            "name",
            "version",
            "description",
            "deps",
            "tokens",
            "files",
            "a11y",
        ];
        let ok = path
            .strip_prefix("component.")
            .is_some_and(|key| known.contains(&key));
        if !ok {
            return Err(manifest_error(folder, format!("unknown key `{path}`")));
        }
    }

    let name = text("name")?;
    if !is_kebab(&name) {
        return Err(manifest_error(
            folder,
            format!("`{name}` is not a kebab-case name"),
        ));
    }
    if name != folder {
        return Err(manifest_error(
            folder,
            format!("the name `{name}` must match its folder"),
        ));
    }
    let version = text("version")?;
    if !is_version(&version) {
        return Err(manifest_error(
            folder,
            format!("`{version}` is not a major.minor.patch version"),
        ));
    }
    let deps = string_list(folder, "deps", get("deps"))?;
    let tokens = string_list(folder, "tokens", get("tokens"))?;
    let paths = string_list(folder, "files", get("files"))?;
    if paths.is_empty() {
        return Err(manifest_error(
            folder,
            "`files` must list at least one file",
        ));
    }

    let known_tokens: BTreeSet<String> = {
        let theme = Theme::builtin();
        theme
            .resolve(Mode::Light)
            .into_keys()
            .chain(theme.resolve(Mode::Dark).into_keys())
            .collect()
    };
    for token in &tokens {
        if !known_tokens.contains(token) {
            return Err(manifest_error(folder, format!("unknown token `{token}`")));
        }
    }

    let mut files = Vec::new();
    for path in paths {
        if !is_safe_relative(&path) {
            return Err(manifest_error(
                folder,
                format!("`{path}` is not a safe relative path"),
            ));
        }
        if files.iter().any(|f: &FileEntry| f.path == path) {
            return Err(manifest_error(folder, format!("`{path}` is listed twice")));
        }
        let bytes = read(&repo_root.join(&path))?;
        files.push(FileEntry {
            sha256: sha256_hex(&bytes),
            path,
        });
    }
    Ok(Component {
        name,
        version,
        description: text("description")?,
        deps,
        tokens,
        files,
        a11y: text("a11y")?,
    })
}

/// Builds the index from `registry/components/*/component.toml` under `repo_root`.
///
/// # Errors
///
/// Returns a [`RegistryError`] for an unreadable file, an invalid manifest, a missing
/// dependency, or a dependency cycle.
pub fn build_index(repo_root: &Path) -> Result<Index, RegistryError> {
    let dir = repo_root.join("registry/components");
    let mut folders: Vec<String> = std::fs::read_dir(&dir)
        .map_err(|e| RegistryError::Io {
            path: dir.display().to_string(),
            reason: e.to_string(),
        })?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    folders.sort();

    let mut components = Vec::new();
    for folder in folders {
        let manifest = dir.join(&folder).join("component.toml");
        let source = String::from_utf8(read(&manifest)?)
            .map_err(|_| manifest_error(&folder, "component.toml is not valid UTF-8"))?;
        components.push(read_component(repo_root, &folder, &source)?);
    }
    let index = Index { components };
    index.validate_dependencies()?;
    Ok(index)
}

impl Index {
    /// The component named `name`.
    pub fn get(&self, name: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.name == name)
    }

    fn validate_dependencies(&self) -> Result<(), RegistryError> {
        for component in &self.components {
            for dep in &component.deps {
                if self.get(dep).is_none() {
                    return Err(RegistryError::UnknownDependency {
                        component: component.name.clone(),
                        dependency: dep.clone(),
                    });
                }
            }
        }
        // Resolving every component finds cycles.
        for component in &self.components {
            self.resolve(&[component.name.as_str()])?;
        }
        Ok(())
    }

    /// The components to install for `names`, dependencies first, each once.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryError::UnknownComponent`] for a name that is not in the registry and
    /// [`RegistryError::Cycle`] when dependencies loop.
    pub fn resolve(&self, names: &[&str]) -> Result<Vec<&Component>, RegistryError> {
        fn visit<'a>(
            index: &'a Index,
            name: &str,
            stack: &mut Vec<String>,
            done: &mut Vec<&'a Component>,
        ) -> Result<(), RegistryError> {
            if done.iter().any(|c| c.name == name) {
                return Ok(());
            }
            if stack.iter().any(|s| s == name) {
                let mut cycle = stack.clone();
                cycle.push(name.to_owned());
                return Err(RegistryError::Cycle(cycle));
            }
            let component = index
                .get(name)
                .ok_or_else(|| RegistryError::UnknownComponent(name.to_owned()))?;
            stack.push(name.to_owned());
            for dep in &component.deps {
                visit(index, dep, stack, done)?;
            }
            stack.pop();
            done.push(component);
            Ok(())
        }
        let mut done = Vec::new();
        for name in names {
            visit(self, name, &mut Vec::new(), &mut done)?;
        }
        Ok(done)
    }

    /// The tokens the components in `plan` use, without repeats, so `penoos add` can make sure
    /// the project's theme defines them.
    pub fn tokens_for(plan: &[&Component]) -> Vec<String> {
        let all: BTreeSet<&String> = plan.iter().flat_map(|c| &c.tokens).collect();
        all.into_iter().cloned().collect()
    }

    /// Compares every file in the index with the file under `root`.
    pub fn verify(&self, root: &Path) -> Vec<Drift> {
        let mut drift = Vec::new();
        for component in &self.components {
            for file in &component.files {
                let kind = match std::fs::read(root.join(&file.path)) {
                    Err(_) => Some(DriftKind::Missing),
                    Ok(bytes) if sha256_hex(&bytes) != file.sha256 => Some(DriftKind::Modified),
                    Ok(_) => None,
                };
                if let Some(kind) = kind {
                    drift.push(Drift {
                        component: component.name.clone(),
                        path: file.path.clone(),
                        kind,
                    });
                }
            }
        }
        drift
    }

    /// The index as JSON, one component per line so a change shows up cleanly in a diff.
    pub fn to_json(&self) -> String {
        let components: Vec<String> = self
            .components
            .iter()
            .map(|c| to_json_string(&component_value(c)).expect("strings always encode"))
            .collect();
        format!(
            "{{\n  \"version\": {FORMAT_VERSION},\n  \"components\": [\n    {}\n  ]\n}}\n",
            components.join(",\n    ")
        )
    }

    /// Reads an index from its JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryError::BadIndex`] when the text is not a valid index of this format.
    pub fn from_json(text: &str) -> Result<Self, RegistryError> {
        let bad = |why: &str| RegistryError::BadIndex(why.to_owned());
        let root = parse(text).map_err(|e| RegistryError::BadIndex(e.to_string()))?;
        if root.get("version").and_then(Value::as_f64) != Some(f64::from(FORMAT_VERSION)) {
            return Err(bad("unsupported version"));
        }
        let items = root
            .get("components")
            .and_then(Value::as_array)
            .ok_or_else(|| bad("`components` must be an array"))?;
        let mut components = Vec::new();
        for item in items {
            let text = |key: &str| {
                item.get(key)
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| bad(&format!("a component needs a string `{key}`")))
            };
            let list = |key: &str| -> Result<Vec<String>, RegistryError> {
                item.get(key)
                    .and_then(Value::as_array)
                    .ok_or_else(|| bad(&format!("a component needs a list `{key}`")))?
                    .iter()
                    .map(|v| {
                        v.as_str()
                            .map(str::to_owned)
                            .ok_or_else(|| bad(&format!("`{key}` must hold strings")))
                    })
                    .collect()
            };
            let files = item
                .get("files")
                .and_then(Value::as_array)
                .ok_or_else(|| bad("a component needs a list `files`"))?
                .iter()
                .map(|f| {
                    let path = f.get("path").and_then(Value::as_str);
                    let sum = f.get("sha256").and_then(Value::as_str);
                    match (path, sum) {
                        (Some(path), Some(sum)) if is_safe_relative(path) && sum.len() == 64 => {
                            Ok(FileEntry {
                                path: path.to_owned(),
                                sha256: sum.to_owned(),
                            })
                        }
                        _ => Err(bad(
                            "a file needs a safe `path` and a 64-character `sha256`",
                        )),
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            components.push(Component {
                name: text("name")?,
                version: text("version")?,
                description: text("description")?,
                deps: list("deps")?,
                tokens: list("tokens")?,
                files,
                a11y: text("a11y")?,
            });
        }
        let index = Self { components };
        index.validate_dependencies()?;
        Ok(index)
    }
}

fn strings(items: &[String]) -> Value {
    Value::Array(items.iter().cloned().map(Value::String).collect())
}

fn component_value(c: &Component) -> Value {
    Value::object([
        ("name", Value::String(c.name.clone())),
        ("version", Value::String(c.version.clone())),
        ("description", Value::String(c.description.clone())),
        ("deps", strings(&c.deps)),
        ("tokens", strings(&c.tokens)),
        (
            "files",
            Value::Array(
                c.files
                    .iter()
                    .map(|f| {
                        Value::object([
                            ("path", Value::String(f.path.clone())),
                            ("sha256", Value::String(f.sha256.clone())),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("a11y", Value::String(c.a11y.clone())),
    ])
}
