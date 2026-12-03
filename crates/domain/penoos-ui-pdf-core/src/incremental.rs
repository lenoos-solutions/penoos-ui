//! Incremental updates: appends replacement objects and a new cross-reference section to a file.
//!
//! The original bytes are kept as the prefix of the result, so an earlier signature still covers
//! them. The new trailer carries `/Prev` with the offset of the old cross-reference section.

use std::collections::HashSet;

use crate::object::{Dict, Object};
use crate::object_text::write_dict;
use crate::{Document, Limits, PdfError};

/// A replacement for one indirect object. `body` is the object's text between `N G obj` and
/// `endobj`, for example a dictionary written by [`Document::set_field_value`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectUpdate {
    /// Object number.
    pub num: u32,
    /// Generation number.
    pub r#gen: u16,
    /// The object's PDF text.
    pub body: String,
}

/// Trailer keys that belong to the old cross-reference section and are not copied.
const SECTION_ONLY_KEYS: &[&[u8]] = &[
    b"Size",
    b"Prev",
    b"XRefStm",
    b"Encrypt",
    b"Type",
    b"Filter",
    b"DecodeParms",
    b"W",
    b"Index",
    b"Length",
];

/// Appends `changes` to `bytes` as an incremental update and returns the whole new file.
///
/// The new section has one subsection per run of consecutive object numbers, and a trailer with
/// `/Size` covering the new objects and `/Prev` at the old `startxref`. The trailer's `/Root`,
/// `/Info` and `/ID` are kept.
///
/// Refused with `PdfError::Invalid` when there are no changes, a number is zero or repeated, the
/// file is encrypted (an update would store plain text), or the file was repaired (its
/// `startxref` cannot be trusted). A password-protected file fails with
/// `PdfError::PasswordRequired`.
pub fn write_incremental_update(
    bytes: &[u8],
    changes: &[ObjectUpdate],
) -> Result<Vec<u8>, PdfError> {
    if changes.is_empty() {
        return Err(PdfError::Invalid("no object changes to write".to_owned()));
    }
    let doc = Document::open(bytes, Limits::default())?;
    if doc.is_encrypted() {
        return Err(PdfError::Invalid(
            "incremental updates of encrypted files are not supported".to_owned(),
        ));
    }
    if doc.was_repaired() {
        return Err(PdfError::Invalid(
            "file was repaired, so its cross-reference data cannot be extended".to_owned(),
        ));
    }
    let prev = last_startxref(bytes)
        .ok_or_else(|| PdfError::Invalid("file has no startxref".to_owned()))?;
    let mut seen = HashSet::new();
    for change in changes {
        if change.num == 0 || !seen.insert(change.num) {
            return Err(PdfError::Invalid(format!(
                "object {} is zero or listed twice",
                change.num
            )));
        }
    }

    let mut out = bytes.to_vec();
    if out.last() != Some(&b'\n') {
        out.push(b'\n');
    }
    let mut entries: Vec<(u32, u16, usize)> = Vec::with_capacity(changes.len());
    for change in changes {
        let offset = out.len();
        out.extend_from_slice(format!("{} {} obj\n", change.num, change.r#gen).as_bytes());
        out.extend_from_slice(change.body.as_bytes());
        out.extend_from_slice(b"\nendobj\n");
        entries.push((change.num, change.r#gen, offset));
    }
    entries.sort_unstable_by_key(|entry| entry.0);

    let xref_at = out.len();
    out.extend_from_slice(b"xref\n");
    for run in subsections(&entries) {
        out.extend_from_slice(format!("{} {}\n", run[0].0, run.len()).as_bytes());
        for &(_, r#gen, offset) in run {
            out.extend_from_slice(format!("{offset:010} {gen:05} n \n").as_bytes());
        }
    }

    let size = entries
        .iter()
        .map(|entry| u64::from(entry.0) + 1)
        .max()
        .unwrap_or(0)
        .max(trailer_size(doc.trailer()));
    let mut trailer = Dict::new();
    for (key, value) in doc.trailer().iter() {
        if !SECTION_ONLY_KEYS.contains(&key) {
            trailer.insert(key.to_vec(), value.clone());
        }
    }
    trailer.insert(b"Size".to_vec(), Object::Int(size as i64));
    trailer.insert(b"Prev".to_vec(), Object::Int(prev as i64));
    let mut text = String::new();
    write_dict(&mut text, &trailer)?;
    out.extend_from_slice(format!("trailer\n{text}\nstartxref\n{xref_at}\n%%EOF\n").as_bytes());
    Ok(out)
}

/// Splits sorted entries into runs of consecutive object numbers.
fn subsections(entries: &[(u32, u16, usize)]) -> Vec<&[(u32, u16, usize)]> {
    let mut runs = Vec::new();
    let mut start = 0;
    for i in 1..=entries.len() {
        let ends = i == entries.len() || entries[i].0 != entries[i - 1].0 + 1;
        if ends {
            runs.push(&entries[start..i]);
            start = i;
        }
    }
    runs
}

fn trailer_size(trailer: &Dict) -> u64 {
    match trailer.get("Size") {
        Some(Object::Int(n)) => u64::try_from(*n).unwrap_or(0),
        _ => 0,
    }
}

/// The offset named by the last `startxref` in the file.
fn last_startxref(bytes: &[u8]) -> Option<usize> {
    let at = bytes.windows(9).rposition(|w| w == b"startxref")?;
    let digits: String = bytes[at + 9..]
        .iter()
        .skip_while(|b| b.is_ascii_whitespace())
        .take_while(|b| b.is_ascii_digit())
        .map(|&b| b as char)
        .collect();
    digits.parse().ok()
}
