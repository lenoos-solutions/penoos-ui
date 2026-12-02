//! AcroForm fields, read from the catalog's `/AcroForm /Fields` tree.
//!
//! Field names are dotted from the root (`parent.child`). `/FT`, `/V` and `/Ff` are inherited from
//! ancestors. A field whose kids are widgets without a name is one field with those widgets.
//! Signature fields are reported with an empty value, and their signatures are not checked here.
//! The walk is bounded: depth 32 and 10000 fields.

use std::collections::HashMap;

use crate::doc_outline::text_string;
use crate::object::{Dict, ObjRef, Object};
use crate::Document;

/// Deepest nesting of the field tree that is walked.
const MAX_FIELD_DEPTH: usize = 32;
/// Most fields that are returned.
const MAX_FIELDS: usize = 10_000;

/// The kind of a form field, from `/FT` and `/Ff`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// A text field (`/Tx`).
    Text,
    /// A check box: a button that is neither a radio button nor a push button.
    Checkbox,
    /// A radio button group.
    Radio,
    /// A list or combo box (`/Ch`).
    Choice,
    /// A signature field (`/Sig`). Reported only.
    Signature,
    /// A push button.
    Button,
    /// No `/FT` on the field or its ancestors.
    Unknown,
}

/// A form field of the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormField {
    /// Full dotted name, from the root of the field tree.
    pub name: String,
    /// The kind of field.
    pub kind: FieldKind,
    /// The `/V` value: a string or name, with the values of a multi-select joined by `, `.
    /// Empty for signature fields and when there is no value.
    pub value: String,
    /// Whether bit 1 of `/Ff` (read only) is set.
    pub read_only: bool,
    /// Zero-based page of the field's first widget, from `/P`, when it names a page of this file.
    pub page: Option<usize>,
}

/// A terminal node of the field tree (a field, or a field with its widgets), with the attributes
/// it inherits from its ancestors.
pub(crate) struct TerminalField {
    /// Full dotted name.
    pub(crate) name: String,
    /// The node's own object reference, when it is indirect.
    pub(crate) reference: Option<ObjRef>,
    /// The node's dictionary.
    pub(crate) dict: Dict,
    /// The node's kids, which are its widgets.
    widgets: Vec<Object>,
    /// `/FT`, from the node or an ancestor.
    pub(crate) ft: Option<Vec<u8>>,
    /// `/Ff`, from the node or an ancestor; 0 when absent.
    pub(crate) ff: i64,
    /// `/V`, from the node or an ancestor.
    pub(crate) value: Option<Object>,
}

/// Field attributes that a child inherits from its ancestors.
#[derive(Clone, Default)]
struct Inherited {
    ft: Option<Vec<u8>>,
    ff: Option<i64>,
    value: Option<Object>,
}

impl<'a> Document<'a> {
    /// The fields of the AcroForm, in tree order. Empty when the file has no form or the tree
    /// cannot be read.
    pub fn form_fields(&self) -> Vec<FormField> {
        let fields = self.terminal_fields();
        if fields.is_empty() {
            return Vec::new();
        }
        let pages = self.page_index_map();
        fields
            .into_iter()
            .map(|field| self.form_field(field, &pages))
            .collect()
    }

    /// The terminal nodes of the AcroForm field tree, in tree order, bounded by depth and count.
    pub(crate) fn terminal_fields(&self) -> Vec<TerminalField> {
        let mut out = Vec::new();
        let Ok(catalog) = self.catalog() else {
            return out;
        };
        let Some(form) = self.dict_of(catalog.get("AcroForm")) else {
            return out;
        };
        for field in self.array_of(form.get("Fields")) {
            self.field_node(&field, "", &Inherited::default(), 0, &mut out);
        }
        out
    }

    /// Visits one node of the field tree. A node with named kids is a group; any other node is a
    /// field, reported once.
    fn field_node(
        &self,
        item: &Object,
        parent: &str,
        inherited: &Inherited,
        depth: usize,
        out: &mut Vec<TerminalField>,
    ) {
        if depth > MAX_FIELD_DEPTH || out.len() >= MAX_FIELDS {
            return;
        }
        let Some(dict) = self.dict_of(Some(item)) else {
            return;
        };
        let name = match self.text_value(dict.get("T")) {
            Some(part) if parent.is_empty() => part,
            Some(part) => format!("{parent}.{part}"),
            None => parent.to_owned(),
        };
        let own = Inherited {
            ft: dict
                .get("FT")
                .and_then(|f| self.resolve_value(f).ok())
                .and_then(|f| f.as_name().map(<[u8]>::to_vec))
                .or_else(|| inherited.ft.clone()),
            ff: dict
                .get("Ff")
                .and_then(|f| self.resolve_value(f).ok())
                .and_then(|f| f.as_int())
                .or(inherited.ff),
            value: dict.get("V").cloned().or_else(|| inherited.value.clone()),
        };

        let raw_kids = self.array_of(dict.get("Kids"));
        let kids: Vec<(Object, Object)> = raw_kids
            .into_iter()
            .filter_map(|raw| {
                let resolved = self.resolve_value(&raw).ok()?;
                Some((raw, resolved))
            })
            .collect();
        let named_kids: Vec<Object> = kids
            .iter()
            .filter(|(_, resolved)| resolved.as_dict().is_some_and(|d| d.get("T").is_some()))
            .map(|(raw, _)| raw.clone())
            .collect();
        if !named_kids.is_empty() {
            for kid in &named_kids {
                self.field_node(kid, &name, &own, depth + 1, out);
            }
            return;
        }
        if out.len() < MAX_FIELDS {
            out.push(TerminalField {
                name,
                reference: item.as_ref(),
                dict,
                widgets: kids.into_iter().map(|(_, resolved)| resolved).collect(),
                ft: own.ft,
                ff: own.ff.unwrap_or(0),
                value: own.value,
            });
        }
    }

    fn form_field(&self, field: TerminalField, pages: &HashMap<u32, usize>) -> FormField {
        let page_ref = field
            .dict
            .get("P")
            .or_else(|| field.widgets.iter().find_map(|w| w.as_dict()?.get("P")));
        let page = match page_ref {
            Some(Object::Ref(r)) => pages.get(&r.num).copied(),
            _ => None,
        };
        let kind = field_kind(field.ft.as_deref(), field.ff);
        let value = match (&field.value, kind) {
            (_, FieldKind::Signature) | (None, _) => String::new(),
            (Some(value), _) => self.value_text(value),
        };
        FormField {
            name: field.name,
            kind,
            value,
            read_only: field.ff & 1 != 0,
            page,
        }
    }

    /// The text of an optional string-valued entry, resolving a reference first.
    pub(crate) fn text_value(&self, value: Option<&Object>) -> Option<String> {
        match self.resolve_value(value?).ok()? {
            Object::Str(raw) => Some(text_string(&raw)),
            _ => None,
        }
    }

    /// The text of a field value: a string, a name, or an array of those joined by `, `.
    fn value_text(&self, value: &Object) -> String {
        let Ok(value) = self.resolve_value(value) else {
            return String::new();
        };
        match &value {
            Object::Str(raw) => text_string(raw),
            Object::Name(raw) => String::from_utf8_lossy(raw).into_owned(),
            Object::Array(items) => items
                .iter()
                .filter_map(|item| match self.resolve_value(item).ok()? {
                    Object::Str(raw) => Some(text_string(&raw)),
                    Object::Name(raw) => Some(String::from_utf8_lossy(&raw).into_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(", "),
            _ => String::new(),
        }
    }
}

/// The kind of a field from its `/FT` name and its `/Ff` flags. Bit 16 marks a radio button and
/// bit 17 a push button.
pub(crate) fn field_kind(ft: Option<&[u8]>, flags: i64) -> FieldKind {
    match ft {
        Some(b"Tx") => FieldKind::Text,
        Some(b"Ch") => FieldKind::Choice,
        Some(b"Sig") => FieldKind::Signature,
        Some(b"Btn") if flags & (1 << 16) != 0 => FieldKind::Button,
        Some(b"Btn") if flags & (1 << 15) != 0 => FieldKind::Radio,
        Some(b"Btn") => FieldKind::Checkbox,
        _ => FieldKind::Unknown,
    }
}
