//! Writes objects as PDF text, for the replacement objects of an incremental update.
//!
//! Names are escaped and strings are written as hexadecimal, so the output is plain ASCII whatever
//! the value holds. Streams are refused: an update replaces dictionaries only.

use crate::PdfError;
use crate::object::{Dict, Object};

/// Appends the PDF text of `object` to `out`. Fails for a stream, a non-finite real, or a
/// reference or number that cannot be written.
pub(crate) fn write_object(out: &mut String, object: &Object) -> Result<(), PdfError> {
    match object {
        Object::Null => out.push_str("null"),
        Object::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Object::Int(value) => out.push_str(&value.to_string()),
        Object::Real(value) => {
            if !value.is_finite() {
                return Err(PdfError::Invalid(
                    "cannot write a non-finite number".to_owned(),
                ));
            }
            out.push_str(&value.to_string());
        }
        Object::Name(name) => write_name(out, name),
        Object::Str(raw) => write_hex(out, raw),
        Object::Array(items) => {
            out.push('[');
            for item in items {
                write_object(out, item)?;
                out.push(' ');
            }
            out.push(']');
        }
        Object::Dict(dict) => write_dict(out, dict)?,
        Object::Stream(_) => {
            return Err(PdfError::Invalid(
                "streams cannot be written in an object update".to_owned(),
            ));
        }
        Object::Ref(r) => out.push_str(&format!("{} {} R", r.num, r.r#gen)),
    }
    Ok(())
}

/// Appends the PDF text of `dict` to `out`, in its key order.
pub(crate) fn write_dict(out: &mut String, dict: &Dict) -> Result<(), PdfError> {
    out.push_str("<<");
    for (key, value) in dict.iter() {
        out.push(' ');
        write_name(out, key);
        out.push(' ');
        write_object(out, value)?;
    }
    out.push_str(" >>");
    Ok(())
}

/// The bytes of a PDF text string: PDFDocEncoding (ASCII here), or UTF-16BE with a byte order
/// mark when the text is not ASCII.
pub(crate) fn text_string_bytes(text: &str) -> Vec<u8> {
    if text.is_ascii() {
        return text.as_bytes().to_vec();
    }
    let mut out = vec![0xFE, 0xFF];
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_be_bytes());
    }
    out
}

fn write_name(out: &mut String, name: &[u8]) {
    out.push('/');
    for &byte in name {
        let regular = byte > b' '
            && byte < 127
            && !matches!(
                byte,
                b'#' | b'/' | b'%' | b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}'
            );
        if regular {
            out.push(byte as char);
        } else {
            out.push_str(&format!("#{byte:02X}"));
        }
    }
}

fn write_hex(out: &mut String, raw: &[u8]) {
    out.push('<');
    for byte in raw {
        out.push_str(&format!("{byte:02X}"));
    }
    out.push('>');
}
