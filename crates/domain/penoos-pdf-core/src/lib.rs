//! Dependency-free PDF core subset.
//!
//! The first layer protects the process and finds the PDF structures the viewer uses. It parses
//! only bounded plain objects and text, never executing a PDF action. Embedded font programs are
//! parsed into glyph [`Outline`]s, and pixels are renderer work. This crate interprets page content into a
//! [`DisplayList`] (paths, clips, text glyphs and images in user space, built once per page), and
//! extracts positioned text with [`page_text`]. It also gives the renderer links, annotations,
//! attachments and signature ranges.
//!
//! Resource limits are always on. A file over the byte or object limit is an error, a stream is
//! never copied without an explicit size bound, and malformed input never panics.
//!
//! [`PdfDocument`] is the flat text-and-structure summary the viewer uses. [`Document`] is the
//! object-level parser: cross-reference tables and streams, object streams, repair mode, the
//! object model and the page tree. It decodes streams with [`Document::stream_data`].

use std::fmt;

mod annot_write;
mod content;
mod crypto;
mod display;
mod doc_annots;
mod doc_attachments;
mod doc_destination;
mod doc_form_write;
mod doc_forms;
mod doc_layers;
mod doc_links;
mod doc_outline;
mod doc_signatures;
mod document;
mod filter;
mod flate;
mod font;
mod gif;
mod gif_lzw;
mod graphics;
mod image;
mod incremental;
mod jpeg;
mod lexer;
mod object;
mod object_text;
mod outline;
mod parse;
mod saslprep;
mod security;
mod text;
mod xref;

#[cfg(test)]
mod test_support;

pub use annot_write::{create_annotation_dict, AnnotationSpec};
pub use display::{
    display_list, display_list_with_layers, DisplayItem, DisplayList, FillRule, Glyph, ImageSource,
    Paint, PathSegment, Point,
};
pub use doc_annots::{PageAnnotation, ShapeKind};
pub use doc_attachments::Attachment;
pub use doc_destination::Destination;
pub use doc_forms::{FieldKind, FormField};
pub use doc_layers::Layer;
pub use doc_links::{classify_uri, LinkDest, LinkTarget};
pub use doc_outline::OutlineItem;
pub use doc_signatures::{SignatureStatus, Unverified};
pub use document::{Document, PageInfo};
pub use flate::flate_decode;
pub use gif::{decode_gif, GifFrame, MAX_GIF_FRAMES};
pub use graphics::{LineStyle, Matrix, Rgb};
pub use image::{decode_image, decode_source, DecodedImage, ImageBytes, MAX_IMAGE_BYTES};
pub use incremental::{write_incremental_update, ObjectUpdate};
pub use object::{Dict, ObjRef, Object, Stream};
pub use outline::Outline;
pub use text::{page_text, Match, PageText, Rect, TextRun};

/// A PDF parser limit set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum input bytes. Also the total budget for raw stream bytes read by a [`Document`].
    pub max_bytes: usize,
    /// Maximum indirect objects parsed.
    pub max_objects: usize,
    /// Maximum stream bytes kept or examined, and the decoded output limit of a filter chain.
    pub max_stream_bytes: usize,
    /// Maximum size of one embedded file returned by [`Document::attachment_bytes`], raw and
    /// decoded.
    pub max_attachment_bytes: usize,
    /// Maximum page count.
    pub max_pages: usize,
    /// Maximum nesting of arrays, dictionaries, page-tree levels and reference chains. Also the
    /// marked-content nesting (`BMC` and `BDC`) of a content stream.
    pub max_depth: usize,
    /// Maximum content-stream operators per page, counting Form XObjects and inline images.
    pub max_ops_per_page: usize,
    /// Maximum items in a page's display list.
    pub max_display_items: usize,
    /// Maximum nesting of Form XObjects. Deeper nesting fails the page.
    pub max_form_depth: usize,
    /// Maximum depth of the graphics state stack (`q`).
    pub max_gstate_depth: usize,
    /// Maximum pixels of one image (width times height), checked before its samples are decoded.
    pub max_image_pixels: usize,
    /// Whether optional content (layers) hides content while a page is interpreted. When false,
    /// every layer is drawn.
    pub honor_optional_content: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_bytes: 64 * 1024 * 1024,
            max_objects: 100_000,
            max_stream_bytes: 16 * 1024 * 1024,
            max_attachment_bytes: 64 * 1024 * 1024,
            max_pages: 100_000,
            max_depth: 64,
            max_ops_per_page: 1_000_000,
            max_display_items: 1_000_000,
            max_form_depth: 16,
            max_gstate_depth: 256,
            max_image_pixels: 200_000_000,
            honor_optional_content: true,
        }
    }
}

/// A PDF parse error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PdfError {
    /// The file is not a bounded PDF document.
    Invalid(String),
    /// One of `Limits` was exceeded.
    Limit(String),
    /// The file is encrypted, and neither the empty password nor the supplied one opens it. Ask the
    /// user for a password and call [`Document::open_with_password`].
    PasswordRequired,
}

impl fmt::Display for PdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid PDF: {m}"),
            Self::Limit(m) => write!(f, "PDF resource limit: {m}"),
            Self::PasswordRequired => write!(f, "PDF is encrypted and needs a password"),
        }
    }
}

impl std::error::Error for PdfError {}

/// A page in the document.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// Zero-based page number.
    pub index: usize,
    /// Width in PDF points.
    pub width: f64,
    /// Height in PDF points.
    pub height: f64,
    /// Text in reading order.
    pub text: String,
}

/// A text search hit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHit {
    /// Zero-based page.
    pub page: usize,
    /// Byte start in the page text.
    pub start: usize,
    /// Byte end in the page text.
    pub end: usize,
}

/// A link inside or outside the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// Text target, such as an internal page number or a URL.
    pub target: String,
    /// Whether the target is `#<page>` inside the document.
    pub internal: bool,
    /// Label text if the page text was extracted.
    pub label: String,
}

/// An annotation that can be read or signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Annotation {
    /// PDF subtype, such:: `Text`, `Link`, `Widget`, or `Stamp`.
    pub subtype: String,
    /// Text of the annotation, if extractable.
    pub text: String,
}

/// A digital signature field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    /// Field name.
    pub name: String,
    /// Whether `/ByteRange` is present.
    pub has_byte_range: bool,
}

/// A bounded parsed PDF document.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfDocument {
    /// PDF major/minor version.
    pub version: (u32, u32),
    /// Pages.
    pub pages: Vec<Page>,
    /// Internal or external links.
    pub links: Vec<Link>,
    /// Readable annotations.
    pub annotations: Vec<Annotation>,
    /// Embedded files.
    pub attachments: Vec<Attachment>,
    /// Signature fields.
    pub signatures: Vec<Signature>,
    /// The table-of-contents title chain; titles are extracted from `/Title` strings.
    pub outline: Vec<String>,
    /// Number of indirect objects parsed.
    pub object_count: usize,
}

impl PdfDocument {
    /// Parses a bounded PDF file.
    pub fn parse(bytes: &[u8], limits: Limits) -> Result<Self, PdfError> {
        if bytes.len() > limits.max_bytes {
            return Err(PdfError::Limit(format!(
                "file is {} bytes, limit is {}",
                bytes.len(),
                limits.max_bytes
            )));
        }
        if bytes.len() < 8 {
            return Err(PdfError::Invalid(
                "file is shorter than a PDF header".to_owned(),
            ));
        }
        // This path reads raw bytes and cannot decrypt, so an encrypted file must fail here rather
        // than yield an empty or wrong text layer.
        if matches!(
            Document::open(bytes, limits),
            Err(PdfError::PasswordRequired)
        ) {
            return Err(PdfError::PasswordRequired);
        }
        let prefix = &bytes[..bytes.len().min(1024)];
        let text = std::str::from_utf8(prefix).unwrap_or("");
        let version = parse_header(text)
            .ok_or_else(|| PdfError::Invalid("missing `%PDF-x.y` header".to_owned()))?;

        let ascii = unsafe_ascii(bytes);
        let objects = indirect_objects(&ascii, limits)?;
        if objects.len() > limits.max_objects {
            return Err(PdfError::Limit(format!(
                "{} objects, limit is {}",
                objects.len(),
                limits.max_objects
            )));
        }

        let mut pages = Vec::new();
        let page_blocks = find_blocks(&ascii, "/Type", "/Page");
        let page_count = page_blocks.len().min(limits.max_pages);
        if page_blocks.len() > limits.max_pages {
            return Err(PdfError::Limit(format!(
                "{} pages, limit is {}",
                page_blocks.len(),
                limits.max_pages
            )));
        }
        for (index, block) in page_blocks.iter().take(page_count).enumerate() {
            let (width, height) = media_box(block).unwrap_or((612.0, 792.0));
            let text = extract_text(block).unwrap_or_else(|| {
                let title = extracted_name(block, "/Title");
                title.unwrap_or_default()
            });
            pages.push(Page {
                index,
                width,
                height,
                text,
            });
        }

        // Some PDFs describe no `/Type /Page` blocks but still have `/Pages`. Keep at least one
        // page for a streamed, malformed or encrypted file with a bounded text layer.
        if pages.is_empty() && (ascii.contains("/Pages") || ascii.contains("/Catalog")) {
            pages.push(Page {
                index: 0,
                width: 612.0,
                height: 792.0,
                text: extract_text(&ascii).unwrap_or_default(),
            });
        }

        let links = links(&ascii);
        let annotations = annotations(&ascii);
        let attachments = attachments(&ascii);
        let signatures = signatures(&ascii);
        let outline = outline(&ascii);

        Ok(Self {
            version,
            pages,
            links,
            annotations,
            attachments,
            signatures,
            outline,
            object_count: objects.len(),
        })
    }

    /// Case-insensitive text search, byte offsets in each page text.
    pub fn search(&self, query: &str) -> Vec<SearchHit> {
        if query.is_empty() {
            return Vec::new();
        }
        let needle = query.to_ascii_lowercase();
        let mut hits = Vec::new();
        for page in &self.pages {
            let hay = page.text.to_ascii_lowercase();
            let mut start = 0;
            while let Some(rel) = hay[start..].find(&needle) {
                let at = start + rel;
                hits.push(SearchHit {
                    page: page.index,
                    start: at,
                    end: at + query.len(),
                });
                start = at + needle.len().max(1);
            }
        }
        hits
    }

    /// Total text length across pages.
    pub fn text_len(&self) -> usize {
        self.pages.iter().map(|p| p.text.len()).sum()
    }
}

fn unsafe_ascii(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| if b.is_ascii() { *b as char } else { '\u{fffd}' })
        .collect()
}

fn parse_header(text: &str) -> Option<(u32, u32)> {
    let start = text.find("%PDF-")?;
    let rest = &text[start + 5..];
    let mut parts = rest.split(|c: char| c == '.' || c.is_ascii_whitespace());
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

fn indirect_objects(text: &str, limits: Limits) -> Result<Vec<(usize, usize)>, PdfError> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < text.len() {
        let rest = &text[pos..];
        let found = rest.find(" obj");
        let Some(rel) = found else { break };
        let at = pos + rel;
        let line_start = text[..at].rfind('\n').map_or(0, |n| n + 1);
        let line = text[line_start..at].trim();
        let mut parts = line.split_whitespace();
        let obj = parts.next().and_then(|n| n.parse::<usize>().ok());
        let gen = parts.next().and_then(|n| n.parse::<usize>().ok());
        if let (Some(obj), Some(gen)) = (obj, gen) {
            let body = at + 4;
            let end = text[body..]
                .find("endobj")
                .map(|n| body + n + 6)
                .unwrap_or(text.len());
            if end.saturating_sub(body) > limits.max_stream_bytes {
                return Err(PdfError::Limit(format!(
                    "object stream exceeds {} bytes",
                    limits.max_stream_bytes
                )));
            }
            out.push((obj, gen));
            if out.len() > limits.max_objects {
                return Err(PdfError::Limit(format!(
                    "{} objects, limit is {}",
                    out.len(),
                    limits.max_objects
                )));
            }
            pos = end;
        } else {
            pos = at + 4;
        }
    }
    Ok(out)
}

fn find_blocks(text: &str, key: &str, value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(rel) = text[pos..].find(key) {
        let at = pos + rel;
        let tail = &text[at..];
        let exact = format!("{key} {value}");
        let is_pages = value == "/Page" && tail.starts_with("/Type /Pages");
        if (tail.starts_with(&exact) && !is_pages) || tail.contains(&format!("{key}\n{value}")) {
            let end = tail.find("endobj").unwrap_or(tail.len().min(4096));
            out.push(tail[..end].to_owned());
        }
        pos = at + key.len();
    }
    out
}

fn media_box(block: &str) -> Option<(f64, f64)> {
    let at = block.find("/MediaBox")?;
    let tail = &block[at..];
    let bracket = tail.find('[')?;
    let end = tail[bracket..].find(']')?;
    let numbers: Vec<&str> = tail[bracket + 1..bracket + end]
        .split_whitespace()
        .collect();
    if numbers.len() < 4 {
        return None;
    }
    let x0: f64 = numbers[0].parse().ok()?;
    let y0: f64 = numbers[1].parse().ok()?;
    let x1: f64 = numbers[2].parse().ok()?;
    let y1: f64 = numbers[3].parse().ok()?;
    Some((x1 - x0, y1 - y0))
}

fn pdf_literal(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some('(') => out.push('('),
                Some(')') => out.push(')'),
                Some(c) => out.push(c),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn extract_text(block: &str) -> Option<String> {
    let mut out = String::new();
    let mut pos = 0;
    while pos < block.len() {
        let Some(rel) = block[pos..].find('(') else {
            break;
        };
        let at = pos + rel;
        let rest = &block[at + 1..];
        let mut depth = 1;
        let mut escaped = false;
        let mut end = None;
        for (i, c) in rest.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' {
                escaped = true;
                continue;
            }
            if c == '(' {
                depth += 1;
            }
            if c == ')' {
                depth -= 1;
                if depth == 0 {
                    end = Some(i);
                    break;
                }
            }
        }
        let Some(i) = end else {
            break;
        };
        let piece = pdf_literal(&rest[..i]);
        if !piece.is_empty() {
            if !out.is_empty() && !out.chars().next_back().is_some_and(char::is_whitespace) {
                out.push(' ');
            }
            out.push_str(&piece);
        }
        pos = at + i + 2;
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn extracted_name(block: &str, key: &str) -> Option<String> {
    let at = block.find(key)?;
    let tail = &block[at + key.len()..];
    let tail = tail.trim_start();
    if let Some(rest) = tail.strip_prefix('(') {
        let end = rest.find(')')?;
        return Some(pdf_literal(&rest[..end]).trim().to_owned());
    }
    None
}

fn links(text: &str) -> Vec<Link> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(rel) = text[pos..].find("/Subtype /Link") {
        let at = pos + rel;
        let tail = &text[at..].chars().take(1024).collect::<String>();
        if let Some(url) = tail
            .find("URI (")
            .map(|i| &tail[i + 5..])
            .and_then(|rest| rest.find(')').map(|end| rest[..end].to_owned()))
        {
            out.push(Link {
                target: pdf_literal(&url),
                internal: false,
                label: String::new(),
            });
        }
        pos = at + 14;
    }
    out
}

fn annotations(text: &str) -> Vec<Annotation> {
    let mut out = Vec::new();
    for subtype in ["Text", "Link", "Widget", "Stamp", "Highlight"] {
        let needle = format!("/Subtype /{subtype}");
        let mut pos = 0;
        while let Some(rel) = text[pos..].find(&needle) {
            let at = pos + rel;
            let tail = &text[at..text.len().min(at + 1024)];
            let name = extracted_name(tail, "/Contents").unwrap_or_default();
            out.push(Annotation {
                subtype: subtype.to_owned(),
                text: name,
            });
            pos = at + needle.len();
        }
    }
    out
}

fn attachments(text: &str) -> Vec<Attachment> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(rel) = text[pos..].find("/EmbeddedFile") {
        let at = pos + rel;
        let tail = &text[at..text.len().min(at + 2048)];
        let name = extracted_name(tail, "/F").unwrap_or_else(|| "attachment".to_owned());
        out.push(Attachment {
            name,
            description: None,
            size: None,
            mime: extracted_name(tail, "/Subtype"),
        });
        pos = at + 13;
    }
    out
}

fn signatures(text: &str) -> Vec<Signature> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(rel) = text[pos..].find("/FT /Sig") {
        let at = pos + rel;
        let tail = &text[at..text.len().min(at + 2048)];
        let name = extracted_name(tail, "/T").unwrap_or_else(|| "Signature".to_owned());
        out.push(Signature {
            name,
            has_byte_range: tail.contains("/ByteRange"),
        });
        pos = at + 8;
    }
    out
}

fn outline(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(rel) = text[pos..].find("/Title (") {
        let at = pos + rel;
        let rest = &text[at + 8..];
        if let Some(end) = rest.find(')') {
            out.push(pdf_literal(&rest[..end]).trim().to_owned());
            pos = at + 8 + end;
        } else {
            break;
        }
    }
    out
}

/// A signing or encryption request. Cryptography is provided by an audited backend; this core
/// only validates the request and reserves the byte ranges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningRequest {
    /// Field name.
    pub field: String,
    /// Reason shown in the signature field.
    pub reason: String,
    /// Location name.
    pub location: String,
    /// A stable page index for the visible signature.
    pub page: usize,
}

impl SigningRequest {
    /// A signing request with a field name and reason.
    pub fn new(field: &str, reason: &str) -> Self {
        Self {
            field: field.to_owned(),
            reason: reason.to_owned(),
            location: String::new(),
            page: 0,
        }
    }
}

/// A backend that signs a byte range. The backend is responsible for certificate and PKCS#7
/// correctness; the PDF core never claims that an unverified backend created a valid signature.
pub trait SigningBackend {
    /// Signs `sha256` and returns DER or CMS bytes.
    fn sign(&mut self, sha256: &[u8; 32]) -> Result<Vec<u8>, String>;
}

/// A signing plan with reserved PDF byte ranges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningPlan {
    /// The request.
    pub request: SigningRequest,
    /// Byte range `[start,end]` pairs reserved for the signature.
    pub ranges: Vec<(usize, usize)>,
}

impl SigningPlan {
    /// Creates a plan with one document byte range and one signature-content range.
    pub fn reserve(bytes: usize, request: SigningRequest) -> Result<Self, PdfError> {
        if bytes == 0 {
            return Err(PdfError::Invalid(
                "cannot sign an empty document".to_owned(),
            ));
        }
        Ok(Self {
            request,
            ranges: vec![(0, bytes), (bytes, bytes)],
        })
    }
}
