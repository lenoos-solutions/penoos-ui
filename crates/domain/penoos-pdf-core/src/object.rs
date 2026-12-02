//! The PDF object model: the values a parsed file is made of.
//!
//! Names and strings keep their raw bytes, because PDF does not promise UTF-8. Dictionaries keep
//! their key order. A stream keeps its dictionary and its raw, still-encoded bytes; use
//! [`crate::Document::stream_data`] to decode them.

/// An indirect object reference, `N G R`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObjRef {
    /// Object number.
    pub num: u32,
    /// Generation number.
    pub r#gen: u16,
}

/// A dictionary: name keys in file order. Duplicate keys keep the last value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dict {
    entries: Vec<(Vec<u8>, Object)>,
}

impl Dict {
    /// An empty dictionary.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the dictionary has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The value for `key`, if present.
    pub fn get(&self, key: &str) -> Option<&Object> {
        self.entries
            .iter()
            .find(|(k, _)| k == key.as_bytes())
            .map(|(_, v)| v)
    }

    /// Whether `key` is present, given as raw bytes.
    pub(crate) fn has_key(&self, key: &[u8]) -> bool {
        self.entries.iter().any(|(k, _)| k == key)
    }

    /// Inserts or replaces the value for `key`.
    pub fn insert(&mut self, key: Vec<u8>, value: Object) {
        match self.entries.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value,
            None => self.entries.push((key, value)),
        }
    }

    /// Entries in file order.
    pub fn iter(&self) -> impl Iterator<Item = (&[u8], &Object)> {
        self.entries.iter().map(|(k, v)| (k.as_slice(), v))
    }

    /// Values in file order, for rewriting in place.
    pub(crate) fn values_mut(&mut self) -> impl Iterator<Item = &mut Object> {
        self.entries.iter_mut().map(|(_, v)| v)
    }

    /// Whether `key` is a name equal to `value`, such as `/Type /Page`.
    pub fn name_is(&self, key: &str, value: &str) -> bool {
        self.get(key).and_then(Object::as_name) == Some(value.as_bytes())
    }
}

/// A stream: its dictionary and its raw bytes, before filters are applied.
#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    /// The stream dictionary.
    pub dict: Dict,
    /// Raw encoded data, exactly the bytes between `stream` and `endstream` (per `/Length`).
    pub data: Vec<u8>,
}

/// A PDF object value.
#[derive(Clone, Debug, PartialEq)]
pub enum Object {
    /// `null`, or a reference to an object that does not exist.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// An integer.
    Int(i64),
    /// A real number.
    Real(f64),
    /// A name, without the leading slash and with `#xx` escapes decoded.
    Name(Vec<u8>),
    /// A string, with escapes decoded.
    Str(Vec<u8>),
    /// An array.
    Array(Vec<Object>),
    /// A dictionary.
    Dict(Dict),
    /// A stream object.
    Stream(Stream),
    /// An indirect reference. Use [`crate::Document::object`] to follow it.
    Ref(ObjRef),
}

impl Object {
    /// A short name for the variant, for error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "boolean",
            Self::Int(_) => "integer",
            Self::Real(_) => "real",
            Self::Name(_) => "name",
            Self::Str(_) => "string",
            Self::Array(_) => "array",
            Self::Dict(_) => "dictionary",
            Self::Stream(_) => "stream",
            Self::Ref(_) => "reference",
        }
    }

    /// The boolean value, if this is a boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The integer value, if this is an integer.
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// The value as a float, for integers and reals.
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Int(n) => Some(*n as f64),
            Self::Real(r) => Some(*r),
            _ => None,
        }
    }

    /// The raw bytes of a name.
    pub fn as_name(&self) -> Option<&[u8]> {
        match self {
            Self::Name(n) => Some(n),
            _ => None,
        }
    }

    /// The raw bytes of a string.
    pub fn as_str(&self) -> Option<&[u8]> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }

    /// The items of an array.
    pub fn as_array(&self) -> Option<&[Object]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The dictionary of a dictionary object. A stream's dictionary is returned by
    /// [`Object::as_stream`] instead.
    pub fn as_dict(&self) -> Option<&Dict> {
        match self {
            Self::Dict(d) => Some(d),
            _ => None,
        }
    }

    /// The stream, if this is a stream.
    pub fn as_stream(&self) -> Option<&Stream> {
        match self {
            Self::Stream(s) => Some(s),
            _ => None,
        }
    }

    /// The reference, if this is an indirect reference.
    pub fn as_ref(&self) -> Option<ObjRef> {
        match self {
            Self::Ref(r) => Some(*r),
            _ => None,
        }
    }

    /// Looks up `key` in a dictionary or in a stream's dictionary.
    pub fn get(&self, key: &str) -> Option<&Object> {
        match self {
            Self::Dict(d) => d.get(key),
            Self::Stream(s) => s.dict.get(key),
            _ => None,
        }
    }
}
