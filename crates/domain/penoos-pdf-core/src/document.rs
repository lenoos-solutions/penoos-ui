//! `Document`: a bounded, lazily resolved view of a PDF file.
//!
//! [`Document::open`] reads the cross-reference chain from `startxref`. If that path fails, it
//! falls back to repair mode, which scans the whole file for `N G obj` headers. Objects are parsed
//! on first use and cached by object number. Reference cycles (for example a `/Length` that points
//! back at its own stream), runaway nesting, and too many objects, pages, or bytes all return a
//! `PdfError` instead of recursing or allocating without bound.
//!
//! Generation numbers are not checked: the newest definition of an object number wins.
//! Encrypted files are decrypted with the standard security handler (see [`crate::security`]).
//! [`Document::open`] tries the empty password. [`Document::open_with_password`] tries a given one.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::filter;
use crate::lexer::is_ws;
use crate::object::{Dict, ObjRef, Object, Stream};
use crate::parse;
use crate::security::{Method, SecurityHandler};
use crate::xref::Entry;
use crate::{Limits, PdfError};

const DEFAULT_MEDIA_BOX: [f64; 4] = [0.0, 0.0, 612.0, 792.0];
const MAX_FILTERS: usize = 8;

/// A page with its inherited attributes resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct PageInfo {
    /// Zero-based page index.
    pub index: usize,
    /// `[x0, y0, x1, y1]` in default user space, normalised so `x0 <= x1` and `y0 <= y1`.
    /// Defaults to US Letter when no `/MediaBox` is present.
    pub media_box: [f64; 4],
    /// `/Rotate` in degrees, inherited from the page tree; 0 when absent.
    pub rotate: i64,
    /// `/Resources`, inherited from the page tree. May be an unresolved reference.
    pub resources: Option<Object>,
    /// The page's own dictionary.
    pub dict: Dict,
}

impl PageInfo {
    /// Width in points, from the media box.
    pub fn width(&self) -> f64 {
        self.media_box[2] - self.media_box[0]
    }

    /// Height in points, from the media box.
    pub fn height(&self) -> f64 {
        self.media_box[3] - self.media_box[1]
    }
}

/// A parsed PDF file. Objects are resolved on demand and cached.
pub struct Document<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) limits: Limits,
    version: (u32, u32),
    pub(crate) xref: HashMap<u32, Entry>,
    pub(crate) trailer: Dict,
    cache: RefCell<HashMap<u32, Rc<Object>>>,
    loading: RefCell<Vec<u32>>,
    pub(crate) objstm_done: RefCell<HashSet<u32>>,
    loaded: Cell<usize>,
    stream_bytes: Cell<usize>,
    pub(crate) scan: OnceCell<HashMap<u32, usize>>,
    repaired: bool,
    /// The standard security handler, once a password has opened the file.
    security: Option<SecurityHandler>,
    /// Object number of the `/Encrypt` dictionary, which is never decrypted.
    encrypt_num: Option<u32>,
}

/// State for one walk of the page tree.
struct Walk {
    seen: HashSet<u32>,
    leaves: usize,
    target: Option<usize>,
    found: Option<PageInfo>,
}

/// Attributes inherited down the page tree.
#[derive(Clone, Default)]
struct Inherited {
    media_box: Option<[f64; 4]>,
    resources: Option<Object>,
    rotate: Option<i64>,
}

impl<'a> Document<'a> {
    /// Opens a PDF file with the empty password. Parsing is lazy, so this reads only the
    /// cross-reference data and the catalog, or scans the whole file in repair mode.
    ///
    /// An encrypted file that the empty password does not open fails with
    /// `PdfError::PasswordRequired`. Use [`Document::open_with_password`] for it.
    pub fn open(data: &'a [u8], limits: Limits) -> Result<Self, PdfError> {
        Self::open_with_password(data, limits, b"")
    }

    /// Opens a PDF file. `password` is tried as the user password and then as the owner password.
    /// It is ignored for a file that is not encrypted.
    ///
    /// Fails with `PdfError::PasswordRequired` when the file is encrypted and neither password
    /// opens it.
    pub fn open_with_password(
        data: &'a [u8],
        limits: Limits,
        password: &[u8],
    ) -> Result<Self, PdfError> {
        if data.len() > limits.max_bytes {
            return Err(PdfError::Limit(format!(
                "file is {} bytes, limit is {}",
                data.len(),
                limits.max_bytes
            )));
        }
        let version = header_version(data)?;
        let mut doc = Self::new(data, limits, version);
        if doc.load_normal().is_err() {
            doc = Self::new(data, limits, version);
            doc.repair()?;
            doc.repaired = true;
        }
        doc.unlock(password)?;
        Ok(doc)
    }

    fn new(data: &'a [u8], limits: Limits, version: (u32, u32)) -> Self {
        Self {
            data,
            limits,
            version,
            xref: HashMap::new(),
            trailer: Dict::new(),
            cache: RefCell::new(HashMap::new()),
            loading: RefCell::new(Vec::new()),
            objstm_done: RefCell::new(HashSet::new()),
            loaded: Cell::new(0),
            stream_bytes: Cell::new(0),
            scan: OnceCell::new(),
            repaired: false,
            security: None,
            encrypt_num: None,
        }
    }

    /// Derives the file key from `password` when the trailer has `/Encrypt`. Objects read before
    /// this point were read without decryption, so the caches are cleared.
    fn unlock(&mut self, password: &[u8]) -> Result<(), PdfError> {
        let Some(encrypt) = self.trailer.get("Encrypt").cloned() else {
            return Ok(());
        };
        let (dict, num) = match encrypt {
            Object::Ref(r) => {
                let object = self.object(r)?;
                let dict = object
                    .as_dict()
                    .cloned()
                    .ok_or_else(|| invalid("/Encrypt is not a dictionary"))?;
                (dict, Some(r.num))
            }
            Object::Dict(dict) => (dict, None),
            _ => return Err(invalid("/Encrypt is not a dictionary")),
        };
        let id0 = self.first_id()?;
        let handler = SecurityHandler::open(&dict, &id0, password)?;
        self.cache.borrow_mut().clear();
        self.loading.borrow_mut().clear();
        self.objstm_done.borrow_mut().clear();
        self.loaded.set(0);
        self.stream_bytes.set(0);
        self.security = Some(handler);
        self.encrypt_num = num;
        Ok(())
    }

    /// The first string of the trailer's `/ID` array, or empty when there is none.
    fn first_id(&self) -> Result<Vec<u8>, PdfError> {
        let Some(id) = self.trailer.get("ID") else {
            return Ok(Vec::new());
        };
        let Object::Array(items) = self.resolve_value(id)? else {
            return Ok(Vec::new());
        };
        match items.first() {
            Some(first) => match self.resolve_value(first)? {
                Object::Str(s) => Ok(s),
                _ => Ok(Vec::new()),
            },
            None => Ok(Vec::new()),
        }
    }

    /// The `%PDF-major.minor` version from the header.
    pub fn version(&self) -> (u32, u32) {
        self.version
    }

    /// Whether the file was read by scanning it, because its cross-reference data was unusable.
    pub fn was_repaired(&self) -> bool {
        self.repaired
    }

    /// Whether the trailer has an `/Encrypt` entry. An encrypted file opened with the right
    /// password is decrypted.
    pub fn is_encrypted(&self) -> bool {
        self.trailer.get("Encrypt").is_some()
    }

    /// The trailer dictionary of the newest cross-reference section.
    pub fn trailer(&self) -> &Dict {
        &self.trailer
    }

    /// Resolves an indirect object. A reference to a missing or free object yields `Null`.
    ///
    /// Fails with `Invalid` on a reference cycle and with `Limit` past the depth or object limit.
    pub fn object(&self, r: ObjRef) -> Result<Rc<Object>, PdfError> {
        self.object_num(r.num)
    }

    /// The document catalog (the object named by the trailer's `/Root`).
    pub fn catalog(&self) -> Result<Rc<Object>, PdfError> {
        let root = match self.trailer.get("Root") {
            Some(Object::Ref(r)) => self.object(*r)?,
            Some(other) => Rc::new(other.clone()),
            None => return Err(PdfError::Invalid("trailer has no /Root".to_owned())),
        };
        if root.as_dict().is_none() {
            return Err(PdfError::Invalid("catalog is not a dictionary".to_owned()));
        }
        Ok(root)
    }

    /// Number of pages, from a full walk of the page tree.
    pub fn page_count(&self) -> Result<usize, PdfError> {
        let mut walk = Walk::new(None);
        self.walk_pages(&mut walk)?;
        Ok(walk.leaves)
    }

    /// The page at `index` (zero-based), with inherited attributes resolved.
    pub fn page(&self, index: usize) -> Result<PageInfo, PdfError> {
        let mut walk = Walk::new(Some(index));
        self.walk_pages(&mut walk)?;
        walk.found
            .ok_or_else(|| PdfError::Invalid(format!("page {index} does not exist")))
    }

    /// Decodes a stream by applying its `/Filter` chain with `/DecodeParms`. Encrypted streams are
    /// decrypted when they are read, so this sees plain bytes. A `/Crypt` filter is a no-op here.
    ///
    /// Supports FlateDecode (with PNG predictors 10 to 15), ASCIIHexDecode, ASCII85Decode and
    /// RunLengthDecode. Any other filter, such as LZW or DCT, is an error. Output is limited to
    /// `Limits::max_stream_bytes`.
    pub fn stream_data(&self, stream: &Stream) -> Result<Vec<u8>, PdfError> {
        self.decode_stream(stream, self.limits.max_stream_bytes)
    }

    /// Decodes `stream` as [`Document::stream_data`] does, with the output limited to `max_out`.
    pub(crate) fn decode_stream(
        &self,
        stream: &Stream,
        max_out: usize,
    ) -> Result<Vec<u8>, PdfError> {
        let names = self.filter_names(stream.dict.get("Filter"))?;
        if names.len() > MAX_FILTERS {
            return Err(PdfError::Limit("too many stream filters".to_owned()));
        }
        let parms = self.decode_parms(stream.dict.get("DecodeParms"))?;
        let mut current: Option<Vec<u8>> = None;
        for (i, name) in names.iter().enumerate() {
            if name.as_slice() == b"Crypt" {
                continue;
            }
            let next = {
                let input: &[u8] = current.as_deref().unwrap_or(stream.data.as_slice());
                let p = parms.get(i).and_then(Option::as_ref);
                filter::apply(name, p, input, max_out)?
            };
            current = Some(next);
        }
        match current {
            Some(out) => Ok(out),
            None if stream.data.len() > max_out => {
                Err(PdfError::Limit("stream exceeds the size limit".to_owned()))
            }
            None => Ok(stream.data.clone()),
        }
    }

    fn object_num(&self, num: u32) -> Result<Rc<Object>, PdfError> {
        let cached = self.cache.borrow().get(&num).cloned();
        if let Some(hit) = cached {
            return Ok(hit);
        }
        let entry = match self.xref.get(&num) {
            Some(entry) => *entry,
            None => return Ok(Rc::new(Object::Null)),
        };
        match entry {
            Entry::Free => Ok(Rc::new(Object::Null)),
            Entry::Offset(offset) => {
                self.enter(num)?;
                let loaded = self.load_offset(num, offset);
                self.loading.borrow_mut().pop();
                Ok(self.store(num, loaded?))
            }
            Entry::Compressed(stm) => {
                self.enter(num)?;
                let loaded = self.load_objstm(stm);
                self.loading.borrow_mut().pop();
                loaded?;
                let found = self.cache.borrow().get(&num).cloned();
                Ok(found.unwrap_or_else(|| Rc::new(Object::Null)))
            }
        }
    }

    /// Pushes `num` on the loading stack, refusing cycles and runaway nesting.
    fn enter(&self, num: u32) -> Result<(), PdfError> {
        self.count_object()?;
        let mut loading = self.loading.borrow_mut();
        if loading.contains(&num) {
            return Err(PdfError::Invalid(format!(
                "reference cycle through object {num}"
            )));
        }
        if loading.len() >= self.limits.max_depth {
            return Err(PdfError::Limit(
                "reference nesting exceeds the depth limit".to_owned(),
            ));
        }
        loading.push(num);
        Ok(())
    }

    /// Counts one parsed object against `Limits::max_objects`.
    pub(crate) fn count_object(&self) -> Result<(), PdfError> {
        let loaded = self.loaded.get() + 1;
        self.loaded.set(loaded);
        if loaded > self.limits.max_objects {
            return Err(PdfError::Limit(format!(
                "more than {} objects parsed",
                self.limits.max_objects
            )));
        }
        Ok(())
    }

    fn store(&self, num: u32, object: Object) -> Rc<Object> {
        let rc = Rc::new(object);
        self.cache.borrow_mut().insert(num, Rc::clone(&rc));
        rc
    }

    /// Caches an object from an object stream unless a value is already cached for `num`.
    pub(crate) fn cache_if_absent(&self, num: u32, object: Object) {
        self.cache
            .borrow_mut()
            .entry(num)
            .or_insert_with(|| Rc::new(object));
    }

    /// Reads an object at `offset`. If that offset is wrong, retries at the offset a repair scan
    /// found for the same number.
    fn load_offset(&self, num: u32, offset: usize) -> Result<Object, PdfError> {
        self.load_offset_with(num, offset, self.limits.max_stream_bytes)
    }

    /// [`Document::load_offset`] with a stream size limit of `max_stream` bytes.
    fn load_offset_with(
        &self,
        num: u32,
        offset: usize,
        max_stream: usize,
    ) -> Result<Object, PdfError> {
        match self.read_at_with(offset, Some(num), max_stream) {
            Ok(object) => Ok(object),
            Err(e @ PdfError::Limit(_)) => Err(e),
            Err(e) => match self.scan_map().get(&num) {
                Some(&alt) if alt != offset => self.read_at_with(alt, Some(num), max_stream),
                _ => Err(e),
            },
        }
    }

    /// Reads the stream object `r` with a size limit of `max` bytes. The body is read from the
    /// file and not cached, so a stream may be larger than `Limits::max_stream_bytes` when `max`
    /// allows it.
    pub(crate) fn stream_at(&self, r: ObjRef, max: usize) -> Result<Stream, PdfError> {
        let Some(Entry::Offset(offset)) = self.xref.get(&r.num).copied() else {
            return Err(invalid("stream object is not a plain object in the file"));
        };
        match self.load_offset_with(r.num, offset, max)? {
            Object::Stream(stream) => Ok(stream),
            _ => Err(invalid("object is not a stream")),
        }
    }

    /// The dictionary that `value` holds or refers to, or `None` when it is not one.
    pub(crate) fn dict_of(&self, value: Option<&Object>) -> Option<Dict> {
        match self.resolve_value(value?).ok()? {
            Object::Dict(dict) => Some(dict),
            _ => None,
        }
    }

    /// The items of the array that `value` holds or refers to. Empty when it is not an array.
    pub(crate) fn array_of(&self, value: Option<&Object>) -> Vec<Object> {
        match value.map(|v| self.resolve_value(v)) {
            Some(Ok(Object::Array(items))) => items,
            _ => Vec::new(),
        }
    }

    /// Reads the indirect object at `offset`, including its stream body when it has one. With a
    /// security handler, strings and stream data are decrypted with this object's number and
    /// generation. The `/Encrypt` dictionary is left as it is.
    pub(crate) fn read_at(&self, offset: usize, expected: Option<u32>) -> Result<Object, PdfError> {
        self.read_at_with(offset, expected, self.limits.max_stream_bytes)
    }

    /// [`Document::read_at`] with a stream size limit of `max_stream` bytes.
    pub(crate) fn read_at_with(
        &self,
        offset: usize,
        expected: Option<u32>,
        max_stream: usize,
    ) -> Result<Object, PdfError> {
        let ind = parse::parse_indirect(self.data, offset, self.limits.max_depth)?;
        if expected.is_some_and(|n| n != ind.id.num) {
            return Err(PdfError::Invalid(
                "object header does not match its cross-reference entry".to_owned(),
            ));
        }
        let (num, gen) = (ind.id.num, ind.id.gen);
        let security = self
            .security
            .as_ref()
            .filter(|_| self.encrypt_num != Some(num));
        let Some(start) = ind.stream_start else {
            let mut value = ind.value;
            if let Some(sec) = security {
                sec.decrypt_strings(&mut value, num, gen);
            }
            return Ok(value);
        };
        let Object::Dict(mut dict) = ind.value else {
            return Err(PdfError::Invalid("stream has no dictionary".to_owned()));
        };
        let length = self.stream_length(&dict)?;
        let mut data = stream_body(self.data, start, length, max_stream)?;
        let total = self.stream_bytes.get() + data.len();
        if total > self.limits.max_bytes {
            return Err(PdfError::Limit(format!(
                "stream bytes exceed the limit of {}",
                self.limits.max_bytes
            )));
        }
        self.stream_bytes.set(total);
        if let Some(sec) = security {
            sec.decrypt_dict(&mut dict, num, gen);
            let method = sec.stream_method(&dict)?;
            if method != Method::Identity {
                data = sec.decrypt_stream(method, &data, num, gen)?;
            }
        }
        Ok(Object::Stream(Stream { dict, data }))
    }

    /// The `/Length` of a stream, following an indirect reference. A length that cannot be read
    /// (including a cycle) is `None`, so the body is found by scanning for `endstream`.
    fn stream_length(&self, dict: &Dict) -> Result<Option<usize>, PdfError> {
        let length = match dict.get("Length") {
            Some(Object::Int(n)) => Some(*n),
            Some(Object::Ref(r)) => match self.object(*r) {
                Ok(o) => o.as_int(),
                Err(e @ PdfError::Limit(_)) => return Err(e),
                Err(_) => None,
            },
            _ => None,
        };
        Ok(length.and_then(|n| usize::try_from(n).ok()))
    }

    /// Resolves a direct value, or the object a reference names.
    pub(crate) fn resolve_value(&self, value: &Object) -> Result<Object, PdfError> {
        match value {
            Object::Ref(r) => Ok((*self.object(*r)?).clone()),
            other => Ok(other.clone()),
        }
    }

    pub(crate) fn filter_names(&self, value: Option<&Object>) -> Result<Vec<Vec<u8>>, PdfError> {
        let Some(value) = value else {
            return Ok(Vec::new());
        };
        match self.resolve_value(value)? {
            Object::Name(n) => Ok(vec![n]),
            Object::Array(items) => items
                .iter()
                .map(|item| match self.resolve_value(item)? {
                    Object::Name(n) => Ok(n),
                    _ => Err(PdfError::Invalid("stream filter is not a name".to_owned())),
                })
                .collect(),
            Object::Null => Ok(Vec::new()),
            _ => Err(PdfError::Invalid("bad /Filter entry".to_owned())),
        }
    }

    pub(crate) fn decode_parms(
        &self,
        value: Option<&Object>,
    ) -> Result<Vec<Option<Dict>>, PdfError> {
        let Some(value) = value else {
            return Ok(Vec::new());
        };
        Ok(match self.resolve_value(value)? {
            Object::Dict(d) => vec![Some(d)],
            Object::Array(items) => items
                .iter()
                .map(|item| match self.resolve_value(item)? {
                    Object::Dict(d) => Ok(Some(d)),
                    _ => Ok(None),
                })
                .collect::<Result<_, PdfError>>()?,
            _ => Vec::new(),
        })
    }

    fn walk_pages(&self, walk: &mut Walk) -> Result<(), PdfError> {
        let catalog = self.catalog()?;
        let Some(pages) = catalog.get("Pages") else {
            return Err(PdfError::Invalid("catalog has no /Pages".to_owned()));
        };
        self.walk_node(pages, &Inherited::default(), 0, walk)?;
        Ok(())
    }

    /// Visits one page-tree node. Returns `true` when the walk has found its target page.
    fn walk_node(
        &self,
        node: &Object,
        inherited: &Inherited,
        depth: usize,
        walk: &mut Walk,
    ) -> Result<bool, PdfError> {
        if depth > self.limits.max_depth {
            return Err(PdfError::Invalid("page tree is too deep".to_owned()));
        }
        let held: Rc<Object>;
        let dict = match node {
            Object::Ref(r) => {
                if !walk.seen.insert(r.num) {
                    return Err(PdfError::Invalid("page tree contains a cycle".to_owned()));
                }
                held = self.object(*r)?;
                held.as_dict().ok_or_else(|| {
                    PdfError::Invalid("page tree node is not a dictionary".to_owned())
                })?
            }
            Object::Dict(d) => d,
            _ => {
                return Err(PdfError::Invalid(
                    "page tree node is not a dictionary".to_owned(),
                ))
            }
        };

        let mut inh = inherited.clone();
        if let Some(mb) = dict.get("MediaBox") {
            inh.media_box = self.rect(mb)?.or(inh.media_box);
        }
        if let Some(res) = dict.get("Resources") {
            inh.resources = Some(self.resolve_value(res)?);
        }
        if let Some(rot) = dict.get("Rotate") {
            inh.rotate = self.resolve_value(rot)?.as_int().or(inh.rotate);
        }

        match dict.get("Kids") {
            Some(kids) => {
                let kids = self.resolve_value(kids)?;
                for kid in kids.as_array().unwrap_or(&[]) {
                    if self.walk_node(kid, &inh, depth + 1, walk)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            None if dict.name_is("Type", "Pages") => Ok(false),
            None => {
                walk.leaves += 1;
                if walk.leaves > self.limits.max_pages {
                    return Err(PdfError::Limit(format!(
                        "more than {} pages",
                        self.limits.max_pages
                    )));
                }
                let index = walk.leaves - 1;
                if walk.target == Some(index) {
                    walk.found = Some(PageInfo {
                        index,
                        media_box: inh.media_box.unwrap_or(DEFAULT_MEDIA_BOX),
                        rotate: inh.rotate.unwrap_or(0),
                        resources: inh.resources,
                        dict: dict.clone(),
                    });
                    return Ok(true);
                }
                Ok(false)
            }
        }
    }

    /// Reads a four-number rectangle, normalised so the lower-left corner comes first.
    pub(crate) fn rect(&self, value: &Object) -> Result<Option<[f64; 4]>, PdfError> {
        let value = self.resolve_value(value)?;
        let Some(items) = value.as_array() else {
            return Ok(None);
        };
        if items.len() < 4 {
            return Ok(None);
        }
        let mut v = [0.0; 4];
        for (slot, item) in v.iter_mut().zip(items) {
            match item.as_number() {
                Some(n) => *slot = n,
                None => return Ok(None),
            }
        }
        Ok(Some([
            v[0].min(v[2]),
            v[1].min(v[3]),
            v[0].max(v[2]),
            v[1].max(v[3]),
        ]))
    }
}

impl Walk {
    fn new(target: Option<usize>) -> Self {
        Self {
            seen: HashSet::new(),
            leaves: 0,
            target,
            found: None,
        }
    }
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

/// Reads `%PDF-major.minor` from the first kilobyte.
fn header_version(data: &[u8]) -> Result<(u32, u32), PdfError> {
    let head = &data[..data.len().min(1024)];
    let at = head
        .windows(5)
        .position(|w| w == b"%PDF-")
        .ok_or_else(|| invalid("missing `%PDF-x.y` header"))?;
    let rest = &head[at + 5..];
    let major_len = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    let major: Option<u32> = std::str::from_utf8(&rest[..major_len])
        .ok()
        .and_then(|s| s.parse().ok());
    let minor: Option<u32> = match rest[major_len..].split_first() {
        Some((b'.', tail)) => {
            let minor_len = tail.iter().take_while(|b| b.is_ascii_digit()).count();
            std::str::from_utf8(&tail[..minor_len])
                .ok()
                .and_then(|s| s.parse().ok())
        }
        _ => None,
    };
    match (major, minor) {
        (Some(major), Some(minor)) => Ok((major, minor)),
        _ => Err(invalid("malformed `%PDF-x.y` header")),
    }
}

/// Returns the bytes of a stream body. Uses `/Length` when it is followed by `endstream`, and
/// otherwise scans for `endstream` and drops the end-of-line before it.
fn stream_body(
    data: &[u8],
    start: usize,
    length: Option<usize>,
    max: usize,
) -> Result<Vec<u8>, PdfError> {
    let body = data
        .get(start..)
        .ok_or_else(|| invalid("stream body starts past the end of the file"))?;
    let end = match length {
        Some(len) if len <= body.len() && endstream_follows(&body[len..]) => len,
        _ => match body.windows(9).position(|w| w == b"endstream") {
            Some(rel) => strip_eol(&body[..rel]).len(),
            None => match length {
                Some(len) if len <= body.len() => len,
                _ => return Err(invalid("stream has no endstream")),
            },
        },
    };
    if end > max {
        return Err(PdfError::Limit(format!(
            "stream is {end} bytes, limit is {max}"
        )));
    }
    Ok(body[..end].to_vec())
}

fn endstream_follows(rest: &[u8]) -> bool {
    let trimmed = match rest.iter().position(|&b| !is_ws(b)) {
        Some(i) => &rest[i..],
        None => &[][..],
    };
    trimmed.starts_with(b"endstream")
}

fn strip_eol(mut bytes: &[u8]) -> &[u8] {
    if let [rest @ .., b'\n'] = bytes {
        bytes = rest;
    }
    if let [rest @ .., b'\r'] = bytes {
        bytes = rest;
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_version_reads_major_and_minor() {
        assert_eq!(header_version(b"junk %PDF-1.7\n").unwrap(), (1, 7));
        assert_eq!(header_version(b"%PDF-2.0").unwrap(), (2, 0));
        assert!(header_version(b"%PDF-x.y").is_err());
    }

    #[test]
    fn stream_body_scans_when_length_is_wrong() {
        let data = b"HELLO WORLD\nendstream";
        assert_eq!(stream_body(data, 0, Some(3), 100).unwrap(), b"HELLO WORLD");
        assert_eq!(stream_body(data, 0, Some(11), 100).unwrap(), b"HELLO WORLD");
        assert!(matches!(
            stream_body(data, 0, Some(11), 5),
            Err(PdfError::Limit(_))
        ));
    }
}
