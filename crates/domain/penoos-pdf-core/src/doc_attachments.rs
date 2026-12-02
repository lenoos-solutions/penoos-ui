//! Embedded files: the `/Names /EmbeddedFiles` name tree and `FileAttachment` annotations.
//!
//! [`Document::attachments`] lists each embedded file once. The name tree comes first, then the
//! annotations of each page in page order, and a file specification named by both is listed once.
//! [`Document::attachment_bytes`] decodes the `/EF /F` stream with the filters of the stream and
//! refuses a file over [`crate::Limits::max_attachment_bytes`]. Nothing is executed or written.

use std::collections::HashSet;

use crate::object::{ObjRef, Object};
use crate::{Document, PdfError};

/// Most embedded files listed.
const MAX_ATTACHMENTS: usize = 10_000;
/// Deepest nesting of the name tree that is walked.
const MAX_TREE_DEPTH: usize = 32;
/// Most annotations read from one page.
const MAX_ANNOTATIONS: usize = 10_000;

/// An embedded file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    /// The file name: `/UF`, then `/F`, then the name tree key.
    pub name: String,
    /// The `/Desc` of the file specification, or the `/Contents` of its annotation.
    pub description: Option<String>,
    /// The `/Size` in the `/Params` of the embedded stream, when present.
    pub size: Option<u64>,
    /// The MIME type from the stream's `/Subtype`, when present.
    pub mime: Option<String>,
}

/// An attachment with the stream it is read from.
struct Entry {
    info: Attachment,
    stream: ObjRef,
}

impl<'a> Document<'a> {
    /// The embedded files of the document. Empty when there are none, or when the structures
    /// cannot be read.
    pub fn attachments(&self) -> Vec<Attachment> {
        self.attachment_entries()
            .into_iter()
            .map(|entry| entry.info)
            .collect()
    }

    /// The decoded bytes of attachment `index`, in the order of [`Document::attachments`].
    ///
    /// Fails with `PdfError::Invalid` for an index that does not exist, and with `PdfError::Limit`
    /// when the stream or its decoded data is over `Limits::max_attachment_bytes`. A `/Size` in the
    /// stream's `/Params` is checked before the stream is read.
    pub fn attachment_bytes(&self, index: usize) -> Result<Vec<u8>, PdfError> {
        let entries = self.attachment_entries();
        let entry = entries
            .get(index)
            .ok_or_else(|| PdfError::Invalid(format!("attachment {index} does not exist")))?;
        let max = self.limits.max_attachment_bytes;
        if entry.info.size.is_some_and(|size| size > max as u64) {
            return Err(PdfError::Limit(format!(
                "attachment is larger than {max} bytes"
            )));
        }
        let stream = self.stream_at(entry.stream, max)?;
        self.decode_stream(&stream, max)
    }

    fn attachment_entries(&self) -> Vec<Entry> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for (key, value) in self.name_tree_files() {
            self.push_filespec(&value, Some(&key), None, &mut seen, &mut out);
        }
        for num in self.page_object_numbers() {
            let Some(page) = self
                .object(ObjRef { num, gen: 0 })
                .ok()
                .and_then(|p| p.as_dict().cloned())
            else {
                continue;
            };
            for annot in self
                .array_of(page.get("Annots"))
                .iter()
                .take(MAX_ANNOTATIONS)
            {
                let Some(dict) = self.dict_of(Some(annot)) else {
                    continue;
                };
                if !dict.name_is("Subtype", "FileAttachment") {
                    continue;
                }
                if let Some(spec) = dict.get("FS") {
                    let contents = self.text_value(dict.get("Contents"));
                    self.push_filespec(spec, None, contents, &mut seen, &mut out);
                }
            }
        }
        out
    }

    /// Adds the file specification `value` unless it was seen, or the list is full.
    fn push_filespec(
        &self,
        value: &Object,
        key: Option<&[u8]>,
        contents: Option<String>,
        seen: &mut HashSet<u32>,
        out: &mut Vec<Entry>,
    ) {
        if out.len() >= MAX_ATTACHMENTS {
            return;
        }
        if let Some(r) = value.as_ref() {
            if !seen.insert(r.num) {
                return;
            }
        }
        if let Some(entry) = self.filespec(value, key, contents) {
            out.push(entry);
        }
    }

    /// The file name, description and stream of a file specification that has an embedded file.
    fn filespec(
        &self,
        value: &Object,
        key: Option<&[u8]>,
        contents: Option<String>,
    ) -> Option<Entry> {
        let spec = self.dict_of(Some(value))?;
        let ef = self.dict_of(spec.get("EF"))?;
        let stream = ef.get("F").or_else(|| ef.get("UF"))?.as_ref()?;
        let name = self
            .text_value(spec.get("UF"))
            .or_else(|| self.text_value(spec.get("F")))
            .or_else(|| key.map(|k| String::from_utf8_lossy(k).into_owned()))
            .unwrap_or_else(|| "attachment".to_owned());
        let description = self.text_value(spec.get("Desc")).or(contents);
        let (size, mime) = self.stream_info(stream);
        Some(Entry {
            info: Attachment {
                name,
                description,
                size,
                mime,
            },
            stream,
        })
    }

    /// The `/Size` of the stream's `/Params`, and its `/Subtype` as a MIME type. A stream that
    /// cannot be read (for example, because it is over the object limit) has neither.
    fn stream_info(&self, r: ObjRef) -> (Option<u64>, Option<String>) {
        let Ok(object) = self.object(r) else {
            return (None, None);
        };
        let Some(stream) = object.as_stream() else {
            return (None, None);
        };
        let size = self
            .dict_of(stream.dict.get("Params"))
            .and_then(|params| params.get("Size").and_then(Object::as_int))
            .and_then(|n| u64::try_from(n).ok());
        let mime = stream
            .dict
            .get("Subtype")
            .and_then(Object::as_name)
            .map(|n| String::from_utf8_lossy(n).into_owned());
        (size, mime)
    }

    /// The `(name, file specification)` pairs of `/Names /EmbeddedFiles`, in tree order.
    fn name_tree_files(&self) -> Vec<(Vec<u8>, Object)> {
        let mut out = Vec::new();
        let Ok(catalog) = self.catalog() else {
            return out;
        };
        let Some(names) = self.dict_of(catalog.get("Names")) else {
            return out;
        };
        if let Some(tree) = names.get("EmbeddedFiles") {
            self.collect_tree(tree, 0, &mut out);
        }
        out
    }

    fn collect_tree(&self, node: &Object, depth: usize, out: &mut Vec<(Vec<u8>, Object)>) {
        if depth > MAX_TREE_DEPTH || out.len() >= MAX_ATTACHMENTS {
            return;
        }
        let Some(dict) = self.dict_of(Some(node)) else {
            return;
        };
        for pair in self.array_of(dict.get("Names")).as_chunks::<2>().0 {
            if out.len() >= MAX_ATTACHMENTS {
                return;
            }
            if let Ok(Object::Str(key)) = self.resolve_value(&pair[0]) {
                out.push((key, pair[1].clone()));
            }
        }
        for kid in self.array_of(dict.get("Kids")) {
            self.collect_tree(&kid, depth + 1, out);
        }
    }

    /// Object numbers of the pages, in page order.
    fn page_object_numbers(&self) -> Vec<u32> {
        let mut pages: Vec<(usize, u32)> = self
            .page_index_map()
            .into_iter()
            .map(|(num, index)| (index, num))
            .collect();
        pages.sort_unstable();
        pages.into_iter().map(|(_, num)| num).collect()
    }
}
