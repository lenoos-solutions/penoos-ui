//! Links on a page: `/Link` annotations with a destination or an action.
//!
//! Nothing is followed here. A URI is returned as text for the caller to confirm, and only
//! `http`, `https` and `mailto` URIs are allowed. Any other action (`javascript:`, `launch`,
//! remote `GoToR`, named actions) and any relative or malformed URI is returned as
//! [`LinkDest::Rejected`].

use std::collections::HashMap;

use crate::Document;
use crate::doc_destination::Destination;
use crate::object::{Dict, Object};

/// Most annotations read from one page.
const MAX_PAGE_ANNOTATIONS: usize = 10_000;
/// Longest URI that is accepted.
const MAX_URI_BYTES: usize = 2048;
/// URI schemes that may be returned as [`LinkDest::Uri`].
const ALLOWED_SCHEMES: [&str; 3] = ["http", "https", "mailto"];

/// Where a link leads.
#[derive(Clone, Debug, PartialEq)]
pub enum LinkDest {
    /// A place in this document: zero-based page and optional top coordinate.
    Page(usize, Option<f64>),
    /// An allowed external URI. The caller must confirm with the user before opening it.
    Uri(String),
    /// A target that is not followed, with the raw text or action name.
    Rejected(String),
}

/// A link annotation on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkTarget {
    /// The `/Rect` in default user space, normalised so the lower-left corner comes first.
    pub rect: [f64; 4],
    /// Where the link leads.
    pub target: LinkDest,
}

/// Classifies a URI. It is allowed only when it has a scheme of `http`, `https` or `mailto`.
/// Whitespace around it is ignored, and a control character inside it is rejected.
pub fn classify_uri(raw: &str) -> LinkDest {
    let trimmed = raw.trim_matches(|c: char| c.is_ascii_whitespace() || c.is_control());
    if trimmed.len() > MAX_URI_BYTES || trimmed.chars().any(char::is_control) {
        return LinkDest::Rejected(raw.to_owned());
    }
    let allowed = trimmed.split_once(':').is_some_and(|(scheme, _)| {
        is_scheme(scheme)
            && ALLOWED_SCHEMES
                .iter()
                .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
    });
    if allowed {
        LinkDest::Uri(trimmed.to_owned())
    } else {
        LinkDest::Rejected(raw.to_owned())
    }
}

/// A URI scheme: an ASCII letter, then letters, digits, `+`, `-` or `.`.
fn is_scheme(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

impl<'a> Document<'a> {
    /// The link annotations of `page` (zero-based). Annotations that are not links, or that have
    /// no destination or action, are skipped. Returns an empty list for a page that does not exist.
    pub fn page_links(&self, page: usize) -> Vec<LinkTarget> {
        let Ok(info) = self.page(page) else {
            return Vec::new();
        };
        let Some(annots) = info
            .dict
            .get("Annots")
            .and_then(|a| self.resolve_value(a).ok())
        else {
            return Vec::new();
        };
        let pages = self.page_index_map();
        annots
            .as_array()
            .unwrap_or(&[])
            .iter()
            .take(MAX_PAGE_ANNOTATIONS)
            .filter_map(|annot| self.link_at(annot, &pages))
            .collect()
    }

    fn link_at(&self, annot: &Object, pages: &HashMap<u32, usize>) -> Option<LinkTarget> {
        let annot = self.resolve_value(annot).ok()?;
        let dict = annot.as_dict()?;
        if !dict.name_is("Subtype", "Link") {
            return None;
        }
        let rect = dict.get("Rect").and_then(|r| self.rect(r).ok().flatten())?;
        let target = self.link_target(dict, pages)?;
        Some(LinkTarget { rect, target })
    }

    /// The target of a link dictionary: its `/Dest`, or the action in `/A`.
    fn link_target(&self, dict: &Dict, pages: &HashMap<u32, usize>) -> Option<LinkDest> {
        if dict.get("Dest").is_some() {
            return Some(page_or_rejected(
                self.dict_destination(dict, pages),
                "unresolved destination",
            ));
        }
        let action = self.resolve_value(dict.get("A")?).ok()?;
        let action = action.as_dict()?;
        let kind = action.get("S").and_then(Object::as_name).unwrap_or(b"");
        Some(match kind {
            b"GoTo" => page_or_rejected(
                self.goto_destination(action, pages),
                "unresolved destination",
            ),
            b"URI" => match self.resolve_value(action.get("URI")?).ok()? {
                Object::Str(raw) => classify_uri(&String::from_utf8_lossy(&raw)),
                _ => LinkDest::Rejected("URI action without a string".to_owned()),
            },
            other => LinkDest::Rejected(format!("action {}", String::from_utf8_lossy(other))),
        })
    }
}

fn page_or_rejected(dest: Option<Destination>, reason: &str) -> LinkDest {
    match dest {
        Some(Destination { page, top }) => LinkDest::Page(page, top),
        None => LinkDest::Rejected(reason.to_owned()),
    }
}
