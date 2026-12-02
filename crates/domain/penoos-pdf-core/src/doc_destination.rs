//! Destinations: where an explicit `/Dest` array or a named destination points.
//!
//! An explicit destination is `[page /XYZ left top zoom]` or one of the fit forms, where `page` is
//! a reference to a page object. A named destination is a name or string looked up in the
//! catalog's `/Names /Dests` name tree, or in the older `/Dests` dictionary. Name trees are
//! searched with a bounded depth and a bounded number of nodes, so a cyclic tree cannot loop.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::object::{Dict, Object};
use crate::Document;

/// Deepest page-tree or name-tree nesting that is searched.
const MAX_TREE_DEPTH: usize = 32;
/// Most name-tree nodes visited for one lookup.
const MAX_TREE_NODES: usize = 10_000;
/// Longest chain of references and named destinations that is followed.
const MAX_DEST_CHAIN: usize = 4;

/// A place in the document: a zero-based page and an optional top coordinate in default user space.
/// `top` is `None` for the fit forms and when the destination has no top coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Destination {
    /// Zero-based page index.
    pub page: usize,
    /// Top coordinate in points from the bottom of the page, when the destination gives one.
    pub top: Option<f64>,
}

/// State for one walk of the page tree that maps page objects to indices.
struct PageMapWalk {
    seen: HashSet<u32>,
    next: usize,
}

impl<'a> Document<'a> {
    /// Maps the object number of each page to its zero-based index, from the page tree. A page
    /// reached only through a direct object is not in the map. Returns an empty map when the
    /// catalog or page tree cannot be read.
    pub(crate) fn page_index_map(&self) -> HashMap<u32, usize> {
        let mut map = HashMap::new();
        let Ok(catalog) = self.catalog() else {
            return map;
        };
        let Some(pages) = catalog.get("Pages") else {
            return map;
        };
        let mut walk = PageMapWalk {
            seen: HashSet::new(),
            next: 0,
        };
        self.map_page_node(pages, 0, &mut walk, &mut map);
        map
    }

    /// Visits one node of the page tree the same way the page walk does, so indices agree.
    fn map_page_node(
        &self,
        node: &Object,
        depth: usize,
        walk: &mut PageMapWalk,
        map: &mut HashMap<u32, usize>,
    ) {
        if depth > self.limits.max_depth || walk.next > self.limits.max_pages {
            return;
        }
        let held: Rc<Object>;
        let (dict, num): (&Dict, Option<u32>) = match node {
            Object::Ref(r) => {
                if !walk.seen.insert(r.num) {
                    return;
                }
                let Ok(object) = self.object(*r) else {
                    return;
                };
                held = object;
                match held.as_dict() {
                    Some(dict) => (dict, Some(r.num)),
                    None => return,
                }
            }
            Object::Dict(dict) => (dict, None),
            _ => return,
        };
        if let Some(kids) = dict.get("Kids") {
            let Ok(kids) = self.resolve_value(kids) else {
                return;
            };
            for kid in kids.as_array().unwrap_or(&[]) {
                self.map_page_node(kid, depth + 1, walk, map);
            }
            return;
        }
        if dict.name_is("Type", "Pages") {
            return;
        }
        if let Some(num) = num {
            map.insert(num, walk.next);
        }
        walk.next += 1;
    }

    /// Resolves an explicit or named destination value, such as a `/Dest` entry.
    ///
    /// Accepts an array `[page /Fit...]`, a name or string naming a destination, or a dictionary
    /// with a `/D` entry. Returns `None` when the destination does not name a page of this file.
    pub fn resolve_destination(&self, dest: &Object) -> Option<Destination> {
        let pages = self.page_index_map();
        self.destination_with(dest, &pages, 0)
    }

    /// Resolves a named destination from the catalog's name tree or `/Dests` dictionary.
    pub fn named_destination(&self, name: &[u8]) -> Option<Destination> {
        let pages = self.page_index_map();
        self.named(name, &pages, 0)
    }

    /// The destination of an annotation or outline item dictionary: its `/Dest` entry, or the
    /// `/D` of a `/A` action whose `/S` is `/GoTo`.
    pub(crate) fn dict_destination(
        &self,
        dict: &Dict,
        pages: &HashMap<u32, usize>,
    ) -> Option<Destination> {
        if let Some(dest) = dict.get("Dest") {
            return self.destination_with(dest, pages, 0);
        }
        let action = self.resolve_value(dict.get("A")?).ok()?;
        let action = action.as_dict()?;
        if !action.name_is("S", "GoTo") {
            return None;
        }
        self.goto_destination(action, pages)
    }

    /// The destination of a GoTo action dictionary, from its `/D` entry.
    pub(crate) fn goto_destination(
        &self,
        action: &Dict,
        pages: &HashMap<u32, usize>,
    ) -> Option<Destination> {
        self.destination_with(action.get("D")?, pages, 0)
    }

    fn destination_with(
        &self,
        value: &Object,
        pages: &HashMap<u32, usize>,
        depth: usize,
    ) -> Option<Destination> {
        if depth > MAX_DEST_CHAIN {
            return None;
        }
        match value {
            Object::Ref(r) => {
                let held = self.object(*r).ok()?;
                self.destination_with(&held, pages, depth + 1)
            }
            Object::Array(items) => explicit(items, pages),
            Object::Dict(dict) => self.destination_with(dict.get("D")?, pages, depth + 1),
            Object::Name(name) | Object::Str(name) => self.named(name, pages, depth + 1),
            _ => None,
        }
    }

    fn named(&self, name: &[u8], pages: &HashMap<u32, usize>, depth: usize) -> Option<Destination> {
        if depth > MAX_DEST_CHAIN {
            return None;
        }
        let value = self.lookup_named(name)?;
        self.destination_with(&value, pages, depth + 1)
    }

    /// The raw value of a named destination: the name tree first, then the `/Dests` dictionary.
    fn lookup_named(&self, name: &[u8]) -> Option<Object> {
        let catalog = self.catalog().ok()?;
        let catalog = catalog.as_dict()?;
        if let Some(names) = catalog.get("Names") {
            let names = self.resolve_value(names).ok()?;
            if let Some(tree) = names.as_dict().and_then(|d| d.get("Dests")) {
                let tree = self.resolve_value(tree).ok()?;
                let mut budget = MAX_TREE_NODES;
                if let Some(found) = self.name_tree_find(&tree, name, 0, &mut budget) {
                    return Some(found);
                }
            }
        }
        let dests = self.resolve_value(catalog.get("Dests")?).ok()?;
        dict_value(dests.as_dict()?, name)
    }

    /// Searches a name-tree node and its kids for `name`, returning the value that follows its key.
    fn name_tree_find(
        &self,
        node: &Object,
        name: &[u8],
        depth: usize,
        budget: &mut usize,
    ) -> Option<Object> {
        if depth > MAX_TREE_DEPTH || *budget == 0 {
            return None;
        }
        *budget -= 1;
        let dict = node.as_dict()?;
        if let Some(names) = dict.get("Names") {
            let names = self.resolve_value(names).ok()?;
            for pair in names.as_array().unwrap_or(&[]).chunks(2) {
                let [key, value] = pair else {
                    continue;
                };
                let Ok(key) = self.resolve_value(key) else {
                    continue;
                };
                if key.as_str() == Some(name) {
                    return self.resolve_value(value).ok();
                }
            }
        }
        if let Some(kids) = dict.get("Kids") {
            let kids = self.resolve_value(kids).ok()?;
            for kid in kids.as_array().unwrap_or(&[]) {
                let Ok(kid) = self.resolve_value(kid) else {
                    continue;
                };
                if let Some(found) = self.name_tree_find(&kid, name, depth + 1, budget) {
                    return Some(found);
                }
            }
        }
        None
    }
}

/// The value stored under the name key `name` in `dict`.
fn dict_value(dict: &Dict, name: &[u8]) -> Option<Object> {
    dict.iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.clone())
}

/// An explicit destination array: `[page /XYZ left top zoom]`, `[page /FitH top]`,
/// `[page /FitR left bottom right top]`, or a fit form with no top coordinate.
fn explicit(items: &[Object], pages: &HashMap<u32, usize>) -> Option<Destination> {
    let page = match items.first()? {
        Object::Ref(r) => *pages.get(&r.num)?,
        _ => return None,
    };
    let number = |at: usize| items.get(at).and_then(Object::as_number);
    let top = match items.get(1).and_then(Object::as_name) {
        Some(b"XYZ") => number(3),
        Some(b"FitH" | b"FitBH") => number(2),
        Some(b"FitR") => number(5),
        _ => None,
    };
    Some(Destination { page, top })
}
