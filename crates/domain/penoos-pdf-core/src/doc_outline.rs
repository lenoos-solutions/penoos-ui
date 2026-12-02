//! The document outline (table of contents), from the catalog's `/Outlines` tree.
//!
//! The tree is walked depth first through `/First` and `/Next`. The walk is bounded: items deeper
//! than 32 levels and everything after the first 10000 items are dropped, and an item object seen
//! twice ends its sibling chain, so a cyclic outline cannot loop.

use std::collections::{HashMap, HashSet};

use crate::doc_destination::Destination;
use crate::object::{Dict, Object};
use crate::Document;

/// Deepest nesting of outline items that is returned.
const MAX_OUTLINE_DEPTH: usize = 32;
/// Most outline items that are returned.
const MAX_OUTLINE_ITEMS: usize = 10_000;

/// One outline item, in depth-first order. Its children, if any, follow it with a greater `depth`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineItem {
    /// The `/Title`, decoded from UTF-16BE (with its byte order mark) or UTF-8, else Latin-1.
    pub title: String,
    /// Zero-based page the item opens, or `None` when it has no destination that names a page.
    pub page: Option<usize>,
    /// Nesting level, 0 for top-level items.
    pub depth: usize,
    /// Whether the item has children and is shown expanded (a positive `/Count`).
    pub children_open: bool,
}

/// Decodes a PDF text string. UTF-16BE is read when it starts with the byte order mark FE FF, and
/// UTF-8 when it starts with EF BB BF. Anything else is read as Latin-1, which approximates
/// PDFDocEncoding.
pub(crate) fn text_string(bytes: &[u8]) -> String {
    if let [0xFE, 0xFF, rest @ ..] = bytes {
        let units = rest.chunks(2).filter_map(|pair| match *pair {
            [high, low] => Some(u16::from_be_bytes([high, low])),
            _ => None,
        });
        return char::decode_utf16(units)
            .map(|unit| unit.unwrap_or('\u{fffd}'))
            .collect();
    }
    if let [0xEF, 0xBB, 0xBF, rest @ ..] = bytes {
        return String::from_utf8_lossy(rest).into_owned();
    }
    bytes.iter().map(|&b| char::from(b)).collect()
}

impl<'a> Document<'a> {
    /// The outline in depth-first order, with each item's page. Empty when the file has no
    /// `/Outlines` or the tree cannot be read. Unreadable items end their sibling chain and the
    /// items read before them are kept.
    pub fn outline(&self) -> Vec<OutlineItem> {
        let mut out = Vec::new();
        let Ok(catalog) = self.catalog() else {
            return out;
        };
        let Some(root) = catalog
            .get("Outlines")
            .and_then(|o| self.resolve_value(o).ok())
        else {
            return out;
        };
        let Some(first) = root.as_dict().and_then(|d| d.get("First")).cloned() else {
            return out;
        };
        let pages = self.page_index_map();
        let mut seen = HashSet::new();
        self.outline_siblings(&first, 0, &pages, &mut seen, &mut out);
        out
    }

    /// Appends the chain of siblings that starts at `first`, and each one's children.
    fn outline_siblings(
        &self,
        first: &Object,
        depth: usize,
        pages: &HashMap<u32, usize>,
        seen: &mut HashSet<u32>,
        out: &mut Vec<OutlineItem>,
    ) {
        let mut next = Some(first.clone());
        while let Some(Object::Ref(item)) = next.take() {
            if depth >= MAX_OUTLINE_DEPTH || out.len() >= MAX_OUTLINE_ITEMS {
                return;
            }
            if !seen.insert(item.num) {
                return;
            }
            let Ok(object) = self.object(item) else {
                return;
            };
            let Some(dict) = object.as_dict() else {
                return;
            };
            out.push(self.outline_item(dict, depth, pages));
            if let Some(child) = dict.get("First") {
                self.outline_siblings(child, depth + 1, pages, seen, out);
            }
            next = dict.get("Next").cloned();
        }
    }

    fn outline_item(&self, dict: &Dict, depth: usize, pages: &HashMap<u32, usize>) -> OutlineItem {
        let title = dict
            .get("Title")
            .and_then(|t| self.resolve_value(t).ok())
            .and_then(|t| t.as_str().map(text_string))
            .unwrap_or_default();
        let page = self
            .dict_destination(dict, pages)
            .map(|Destination { page, .. }| page);
        let count = dict
            .get("Count")
            .and_then(|c| self.resolve_value(c).ok())
            .and_then(|c| c.as_int())
            .unwrap_or(0);
        OutlineItem {
            title,
            page,
            depth,
            children_open: count > 0,
        }
    }
}
