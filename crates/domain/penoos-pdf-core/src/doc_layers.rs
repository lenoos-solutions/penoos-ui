//! Optional content (layers): the `/OCProperties` of the catalog, the default state from `/D`,
//! and the visibility rules for `/OC` entries.
//!
//! [`Document::layers`] lists the groups of `/OCGs` with their default state. A display list takes
//! per-layer overrides and hides the content of a group that is off. A membership dictionary
//! (`/OCMD`) is visible or hidden by its `/P` policy over its `/OCGs`. Visibility expressions
//! (`/VE`) are not evaluated, so an `/OCMD` that has only a `/VE` is always visible.

use std::collections::{HashMap, HashSet};

use crate::object::{Dict, Object};
use crate::{Document, Limits};

/// Most groups read from `/OCGs`.
const MAX_GROUPS: usize = 10_000;

/// A layer: an optional content group of the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    /// The group's `/Name`, empty when it has none.
    pub name: String,
    /// The default visibility, from `/BaseState`, `/ON` and `/OFF` in `/D`.
    pub visible: bool,
}

/// The groups of `/OCGs` and the default states of `/D`.
pub(crate) struct Config {
    groups: Vec<Group>,
    base_on: bool,
    on: HashSet<u32>,
    off: HashSet<u32>,
}

struct Group {
    num: u32,
    name: String,
}

impl Config {
    /// Reads the configuration. A file without `/OCProperties` has no groups and everything is
    /// visible.
    fn read(doc: &Document<'_>) -> Self {
        let mut config = Self {
            groups: Vec::new(),
            base_on: true,
            on: HashSet::new(),
            off: HashSet::new(),
        };
        let Ok(catalog) = doc.catalog() else {
            return config;
        };
        let Some(props) = doc.dict_of(catalog.get("OCProperties")) else {
            return config;
        };
        for item in doc.array_of(props.get("OCGs")).iter().take(MAX_GROUPS) {
            let Some(r) = item.as_ref() else {
                continue;
            };
            let name = doc
                .object(r)
                .ok()
                .and_then(|group| group.as_dict().and_then(|d| doc.text_value(d.get("Name"))))
                .unwrap_or_default();
            config.groups.push(Group { num: r.num, name });
        }
        if let Some(default) = doc.dict_of(props.get("D")) {
            config.base_on = !default.name_is("BaseState", "OFF");
            config.on = refs(doc, default.get("ON"));
            config.off = refs(doc, default.get("OFF"));
        }
        config
    }

    /// The default visibility of the group with object number `num`. `/BaseState` gives the state
    /// of a group that `/ON` and `/OFF` do not name, and `/OFF` wins over `/ON`.
    pub(crate) fn default_visible(&self, num: u32) -> bool {
        let mut visible = self.base_on;
        if self.on.contains(&num) {
            visible = true;
        }
        if self.off.contains(&num) {
            visible = false;
        }
        visible
    }
}

/// The object numbers of the references in an array, at most `MAX_GROUPS` of them.
fn refs(doc: &Document<'_>, value: Option<&Object>) -> HashSet<u32> {
    doc.array_of(value)
        .iter()
        .filter_map(Object::as_ref)
        .take(MAX_GROUPS)
        .map(|r| r.num)
        .collect()
}

/// The visibility of groups for one page's display list.
pub(crate) struct OptionalContent {
    /// `None` when `Limits::honor_optional_content` is false, so nothing is hidden.
    config: Option<Config>,
    /// Visibility set by the caller, keyed by group object number.
    explicit: HashMap<u32, bool>,
}

impl OptionalContent {
    /// The state for one display list. `layer_visible[i]` overrides the default of layer `i`.
    pub(crate) fn new(doc: &Document<'_>, limits: &Limits, layer_visible: &[bool]) -> Self {
        if !limits.honor_optional_content {
            return Self {
                config: None,
                explicit: HashMap::new(),
            };
        }
        let config = Config::read(doc);
        let explicit = config
            .groups
            .iter()
            .zip(layer_visible)
            .map(|(group, &visible)| (group.num, visible))
            .collect();
        Self {
            config: Some(config),
            explicit,
        }
    }

    /// Whether the group with object number `num` is visible.
    fn visible(&self, num: u32) -> bool {
        let Some(config) = &self.config else {
            return true;
        };
        self.explicit
            .get(&num)
            .copied()
            .unwrap_or_else(|| config.default_visible(num))
    }

    /// Whether an `/OC` entry hides its content: a reference or dictionary of a group, or of a
    /// membership dictionary.
    pub(crate) fn hides(&self, doc: &Document<'_>, target: &Object) -> bool {
        if self.config.is_none() {
            return false;
        }
        let (num, dict) = match target {
            Object::Ref(r) => (
                Some(r.num),
                doc.object(*r).ok().and_then(|o| o.as_dict().cloned()),
            ),
            other => (None, other.as_dict().cloned()),
        };
        let Some(dict) = dict else {
            return false;
        };
        if dict.name_is("Type", "OCMD") {
            return !self.membership_visible(&dict);
        }
        num.is_some_and(|num| !self.visible(num))
    }

    /// Whether a membership dictionary is visible: its `/P` policy over the visibility of its
    /// `/OCGs`. The policy defaults to `AnyOn`. A dictionary without groups is visible.
    fn membership_visible(&self, dict: &Dict) -> bool {
        let members: Vec<bool> = match dict.get("OCGs") {
            Some(Object::Array(items)) => items.clone(),
            Some(single @ Object::Ref(_)) => vec![single.clone()],
            _ => Vec::new(),
        }
        .iter()
        .filter_map(Object::as_ref)
        .map(|r| self.visible(r.num))
        .collect();
        if members.is_empty() {
            return true;
        }
        match dict.get("P").and_then(Object::as_name) {
            Some(b"AllOn") => members.iter().all(|&v| v),
            Some(b"AnyOff") => members.iter().any(|&v| !v),
            Some(b"AllOff") => members.iter().all(|&v| !v),
            _ => members.iter().any(|&v| v),
        }
    }
}

impl<'a> Document<'a> {
    /// The layers of the document, in the order of `/OCGs`, with their default visibility from
    /// `/D`. Empty when the catalog has no optional content.
    pub fn layers(&self) -> Vec<Layer> {
        let config = Config::read(self);
        config
            .groups
            .iter()
            .map(|group| Layer {
                name: group.name.clone(),
                visible: config.default_visible(group.num),
            })
            .collect()
    }
}
