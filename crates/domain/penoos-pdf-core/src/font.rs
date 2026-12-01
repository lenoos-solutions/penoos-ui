//! Font resources: glyph widths, encodings, Unicode mapping and glyph outlines for simple and
//! composite fonts.
//!
//! Supported: Type1, TrueType and Type3 simple fonts (one byte per code), and Type0 fonts with
//! CIDFont descendants (two bytes per code). Widths come from `/Widths` or `/W`. Without them,
//! the Standard 14 fonts use their AFM widths, and the Courier family is 600 units.
//!
//! Outlines come from the embedded program (`FontFile`, `FontFile2` or `FontFile3`) of the font
//! or of its CIDFont descendant, through [`Font::glyph_outline`]. A simple font maps a code to a
//! glyph by its encoding name (CFF and Type 1) or through a `cmap` table (TrueType). A composite
//! font maps a CID through `CIDToGIDMap` (TrueType) or the charset (CFF). Standard 14 fonts and
//! fonts without a program have no outlines. A composite font is always read with two-byte codes,
//! so a non-Identity CMap gives wrong codes and widths. A simple font without `/Encoding` uses
//! StandardEncoding (WinAnsi for TrueType), or the program's built-in encoding for Type 1.

pub(crate) mod names;
mod std14;

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use crate::display::resolve;
use crate::lexer::{Lexer, Token};
use crate::object::{Dict, Object};
use crate::outline::{Outline, Program};
use crate::Document;

/// Entries kept from one ToUnicode CMap, and the largest `bfrange` expanded.
const MAX_CMAP_ENTRIES: usize = 1 << 20;
const MAX_RANGE: u32 = 1 << 16;

/// A loaded font. Widths are in 1/1000 of a text-space unit.
#[derive(Debug)]
pub(crate) struct Font {
    composite: bool,
    /// Simple fonts: the width of each single-byte code.
    widths: Vec<f64>,
    /// Composite fonts: widths by CID, from `/W`.
    cid_widths: HashMap<u32, f64>,
    default_width: f64,
    /// Simple fonts: the Unicode of each code, derived from its glyph name.
    fallback: Vec<String>,
    /// Codes mapped by the ToUnicode CMap, which takes precedence.
    to_unicode: HashMap<u32, String>,
    /// The embedded font program, when the descriptor has one that parses.
    program: Option<Program>,
    /// Simple fonts: the glyph name of each code.
    glyph_names: Vec<String>,
    /// Composite fonts: how a CID becomes a glyph index.
    cid_map: CidMap,
    /// Outlines by code, computed once per code.
    outlines: RefCell<HashMap<u32, Option<Arc<Outline>>>>,
}

/// How a CID of a composite font becomes a glyph index in a TrueType program.
#[derive(Debug)]
enum CidMap {
    Identity,
    /// Two big-endian bytes per CID.
    Table(Vec<u8>),
}

/// A Standard 14 font family: its AFM metrics, or a fixed width, and its built-in encoding.
struct Family {
    metrics: Option<&'static [(&'static str, u16)]>,
    fixed: bool,
    builtin: Option<&'static [&'static str; 256]>,
}

fn family(base: &str) -> Option<Family> {
    let (metrics, fixed, builtin) = match base {
        "Helvetica" | "Helvetica-Oblique" => (Some(std14::HELVETICA), false, None),
        "Helvetica-Bold" | "Helvetica-BoldOblique" => (Some(std14::HELVETICA_BOLD), false, None),
        "Times-Roman" => (Some(std14::TIMES_ROMAN), false, None),
        "Times-Bold" => (Some(std14::TIMES_BOLD), false, None),
        "Times-Italic" => (Some(std14::TIMES_ITALIC), false, None),
        "Times-BoldItalic" => (Some(std14::TIMES_BOLD_ITALIC), false, None),
        "Courier" | "Courier-Bold" | "Courier-Oblique" | "Courier-BoldOblique" => {
            (None, true, None)
        }
        "Symbol" => (Some(std14::SYMBOL), false, Some(&names::SYMBOL)),
        "ZapfDingbats" => (
            Some(std14::ZAPF_DINGBATS),
            false,
            Some(&names::ZAPF_DINGBATS),
        ),
        _ => return None,
    };
    Some(Family {
        metrics,
        fixed,
        builtin,
    })
}

fn afm_width(metrics: &[(&str, u16)], name: &str) -> Option<f64> {
    metrics
        .binary_search_by(|entry| entry.0.cmp(name))
        .ok()
        .map(|i| f64::from(metrics[i].1))
}

/// Widths of every single-byte code of a Standard 14 font, from its glyph names.
fn standard_widths(family: &Family, names: &[String], missing: f64) -> Vec<f64> {
    names
        .iter()
        .map(|name| match (family.fixed, family.metrics) {
            (true, _) => 600.0,
            (false, Some(metrics)) => afm_width(metrics, name).unwrap_or(missing),
            (false, None) => missing,
        })
        .collect()
}

impl Font {
    /// Loads a font dictionary. Missing or malformed entries fall back to defaults, so a font
    /// never fails a page.
    pub(crate) fn load(doc: &Document<'_>, dict: &Dict) -> Font {
        if dict.get("Subtype").and_then(Object::as_name) == Some(b"Type0") {
            return load_composite(doc, dict);
        }
        let subtype = dict.get("Subtype").and_then(Object::as_name);
        let family = family(&base_font(dict));
        let builtin = family.as_ref().and_then(|f| f.builtin);
        let default = match (builtin, subtype) {
            (Some(table), _) => table,
            (None, Some(b"TrueType")) => &names::WIN_ANSI,
            (None, _) => &names::STANDARD,
        };
        let program = font_program(doc, dict);
        let mut names = encoding_names(doc, dict, default);
        if dict.get("Encoding").is_none() {
            if let Some(table) = program.as_ref().and_then(|p| p.builtin_encoding()) {
                for (name, builtin) in names.iter_mut().zip(table) {
                    if let Some(builtin) = builtin {
                        *name = builtin.clone();
                    }
                }
            }
        }
        let missing = missing_width(doc, dict);
        let widths = match dict.get("Widths").and_then(|o| resolve(doc, o)) {
            Some(array) if array.as_array().is_some() => {
                let scale = if subtype == Some(b"Type3") {
                    font_matrix_scale(doc, dict)
                } else {
                    1.0
                };
                let first = number(doc, dict, "FirstChar").unwrap_or(0.0) as i64;
                let mut widths = vec![missing; 256];
                for (i, item) in array.as_array().unwrap_or(&[]).iter().enumerate() {
                    let code = first.saturating_add(i as i64);
                    if let (Ok(code), Some(w)) = (usize::try_from(code), item.as_number()) {
                        if let Some(slot) = widths.get_mut(code) {
                            *slot = w * scale;
                        }
                    }
                }
                widths
            }
            _ => match &family {
                Some(f) => standard_widths(f, &names, missing),
                None => vec![missing; 256],
            },
        };
        let mut font = Font::simple(names_to_unicode(&names), widths, to_unicode(doc, dict));
        font.program = program;
        font.glyph_names = names;
        font
    }

    /// The Standard 14 font `base` with its AFM widths and no ToUnicode map.
    pub(crate) fn standard(base: &str) -> Font {
        let family = family(base);
        let table = family
            .as_ref()
            .and_then(|f| f.builtin)
            .unwrap_or(&names::STANDARD);
        let names: Vec<String> = table.iter().map(|n| (*n).to_owned()).collect();
        let widths = match &family {
            Some(f) => standard_widths(f, &names, 0.0),
            None => vec![0.0; 256],
        };
        Font::simple(names_to_unicode(&names), widths, HashMap::new())
    }

    fn simple(fallback: Vec<String>, widths: Vec<f64>, to_unicode: HashMap<u32, String>) -> Font {
        Font {
            composite: false,
            widths,
            cid_widths: HashMap::new(),
            default_width: 0.0,
            fallback,
            to_unicode,
            program: None,
            glyph_names: Vec::new(),
            cid_map: CidMap::Identity,
            outlines: RefCell::new(HashMap::new()),
        }
    }

    /// The outline of the glyph for `code`, in font units, or `None` when the font has no
    /// program or the code maps to no glyph. Results are cached per code.
    pub(crate) fn glyph_outline(&self, code: u32) -> Option<Arc<Outline>> {
        if let Some(hit) = self.outlines.borrow().get(&code) {
            return hit.clone();
        }
        let program = self.program.as_ref()?;
        let gid = if self.composite {
            self.composite_gid(program, code)
        } else {
            self.simple_gid(program, code)
        };
        let outline = gid
            .and_then(|gid| program.outline(gid).ok().flatten())
            .map(Arc::new);
        self.outlines.borrow_mut().insert(code, outline.clone());
        outline
    }

    /// The glyph of a simple font's `code`: the glyph named by the encoding for CFF and Type 1,
    /// or for TrueType a Unicode `cmap` lookup, then the symbol subtable, then Mac Roman.
    fn simple_gid(&self, program: &Program, code: u32) -> Option<u32> {
        let name = self.glyph_names.get(code as usize)?;
        if !matches!(program, Program::TrueType(_)) {
            return program.gid_for_name(name);
        }
        let mut chars = self.fallback.get(code as usize)?.chars();
        if let (Some(c), None) = (chars.next(), chars.next()) {
            if let Some(gid) = program.cmap(3, 1, u32::from(c)) {
                return Some(gid);
            }
        }
        if program.has_cmap(3, 0) {
            for candidate in [code, 0xF000 | code, 0xF100 | code, 0xF200 | code] {
                if let Some(gid) = program.cmap(3, 0, candidate) {
                    return Some(gid);
                }
            }
        }
        program.cmap(1, 0, code)
    }

    /// The glyph of a composite font's CID `code`: `CIDToGIDMap` for TrueType, the charset for
    /// CFF. Glyph 0 (`.notdef`) counts as missing.
    fn composite_gid(&self, program: &Program, code: u32) -> Option<u32> {
        match program {
            Program::TrueType(_) => {
                let gid = match &self.cid_map {
                    CidMap::Identity => code,
                    CidMap::Table(table) => {
                        let at = code as usize * 2;
                        let bytes = table.get(at..at + 2)?;
                        u32::from(u16::from_be_bytes([bytes[0], bytes[1]]))
                    }
                };
                (gid != 0).then_some(gid)
            }
            _ => program.gid_for_cid(code),
        }
    }

    /// Splits a string operand into `(code, byte length)` pairs.
    pub(crate) fn codes(&self, bytes: &[u8]) -> Vec<(u32, usize)> {
        if self.composite {
            bytes
                .chunks(2)
                .map(|c| match c {
                    [hi, lo] => (u32::from(u16::from_be_bytes([*hi, *lo])), 2),
                    [only] => (u32::from(*only), 1),
                    _ => (0, 1),
                })
                .collect()
        } else {
            bytes.iter().map(|&b| (u32::from(b), 1)).collect()
        }
    }

    /// The width of `code` in 1/1000 text-space units.
    pub(crate) fn width(&self, code: u32) -> f64 {
        if self.composite {
            self.cid_widths
                .get(&code)
                .copied()
                .unwrap_or(self.default_width)
        } else {
            self.widths.get(code as usize).copied().unwrap_or(0.0)
        }
    }

    /// The Unicode text of `code`: the ToUnicode mapping, else the glyph name's Unicode.
    pub(crate) fn unicode(&self, code: u32) -> String {
        if let Some(text) = self.to_unicode.get(&code) {
            return text.clone();
        }
        if self.composite {
            String::new()
        } else {
            self.fallback
                .get(code as usize)
                .cloned()
                .unwrap_or_default()
        }
    }
}

/// The embedded font program of a font dictionary: `FontFile`, `FontFile2` or `FontFile3` of its
/// descriptor. `None` when there is none or it does not parse.
fn font_program(doc: &Document<'_>, dict: &Dict) -> Option<Program> {
    let descriptor = dict.get("FontDescriptor").and_then(|o| resolve(doc, o))?;
    let descriptor = descriptor.as_dict()?;
    ["FontFile", "FontFile2", "FontFile3"]
        .iter()
        .find_map(|key| {
            let object = descriptor.get(key).and_then(|o| resolve(doc, o))?;
            let stream = object.as_stream()?;
            let data = doc.stream_data(stream).ok()?;
            Program::load(&data).ok()
        })
}

/// The CIDToGIDMap of a CIDFont: `Identity` by default, or a stream of two-byte entries.
fn cid_map(doc: &Document<'_>, cid: Option<&Dict>) -> CidMap {
    let Some(object) = cid
        .and_then(|d| d.get("CIDToGIDMap"))
        .and_then(|o| resolve(doc, o))
    else {
        return CidMap::Identity;
    };
    match object.as_stream() {
        Some(stream) => doc
            .stream_data(stream)
            .map(CidMap::Table)
            .unwrap_or(CidMap::Identity),
        None => CidMap::Identity,
    }
}

fn load_composite(doc: &Document<'_>, dict: &Dict) -> Font {
    let descendant = dict
        .get("DescendantFonts")
        .and_then(|o| resolve(doc, o))
        .and_then(|array| array.as_array().and_then(|items| items.first().cloned()))
        .and_then(|o| resolve(doc, &o));
    let cid = descendant.as_ref().and_then(|d| d.as_dict());
    let default_width = cid.and_then(|d| number(doc, d, "DW")).unwrap_or(1000.0);
    let mut cid_widths = HashMap::new();
    if let Some(list) = cid
        .and_then(|d| d.get("W"))
        .and_then(|o| resolve(doc, o))
        .and_then(|w| w.as_array().map(<[Object]>::to_vec))
    {
        parse_cid_widths(&list, &mut cid_widths);
    }
    Font {
        composite: true,
        widths: Vec::new(),
        cid_widths,
        default_width,
        fallback: Vec::new(),
        to_unicode: to_unicode(doc, dict),
        program: cid.and_then(|d| font_program(doc, d)),
        glyph_names: Vec::new(),
        cid_map: cid_map(doc, cid),
        outlines: RefCell::new(HashMap::new()),
    }
}

/// Reads the `/W` array: `c [w1 w2 ...]` and `cfirst clast w` entries.
fn parse_cid_widths(items: &[Object], out: &mut HashMap<u32, f64>) {
    let mut i = 0;
    while i < items.len() && out.len() < MAX_CMAP_ENTRIES {
        let Some(first) = items[i].as_int() else {
            i += 1;
            continue;
        };
        match items.get(i + 1) {
            Some(Object::Array(list)) => {
                for (k, w) in list.iter().enumerate() {
                    if let (Some(w), Some(cid)) = (w.as_number(), code_at(first, k as i64)) {
                        out.insert(cid, w);
                    }
                }
                i += 2;
            }
            Some(last) => {
                let (Some(last), Some(w)) =
                    (last.as_int(), items.get(i + 2).and_then(Object::as_number))
                else {
                    i += 1;
                    continue;
                };
                if last >= first && last - first <= i64::from(MAX_RANGE) {
                    for cid in first..=last {
                        if let Some(cid) = code_at(cid, 0) {
                            out.insert(cid, w);
                        }
                    }
                }
                i += 3;
            }
            None => break,
        }
    }
}

fn code_at(base: i64, offset: i64) -> Option<u32> {
    u32::try_from(base.checked_add(offset)?).ok()
}

fn base_font(dict: &Dict) -> String {
    let raw = dict
        .get("BaseFont")
        .and_then(Object::as_name)
        .unwrap_or(b"");
    let name = String::from_utf8_lossy(raw).into_owned();
    // A subset tag is six capital letters and a plus sign, as in `ABCDEF+Arial`.
    match name.split_once('+') {
        Some((tag, rest)) if tag.len() == 6 && tag.bytes().all(|b| b.is_ascii_uppercase()) => {
            rest.to_owned()
        }
        _ => name,
    }
}

fn number(doc: &Document<'_>, dict: &Dict, key: &str) -> Option<f64> {
    dict.get(key)
        .and_then(|o| resolve(doc, o))
        .and_then(|o| o.as_number())
}

fn missing_width(doc: &Document<'_>, dict: &Dict) -> f64 {
    dict.get("FontDescriptor")
        .and_then(|o| resolve(doc, o))
        .and_then(|d| d.as_dict().and_then(|d| number(doc, d, "MissingWidth")))
        .unwrap_or(0.0)
}

/// Scale from glyph space to text space for Type3 widths: `FontMatrix[0] × 1000`.
fn font_matrix_scale(doc: &Document<'_>, dict: &Dict) -> f64 {
    let a = dict
        .get("FontMatrix")
        .and_then(|o| resolve(doc, o))
        .and_then(|m| {
            m.as_array()
                .and_then(|items| items.first().and_then(Object::as_number))
        });
    match a {
        Some(a) if a != 0.0 => a * 1000.0,
        _ => 1.0,
    }
}

fn named_encoding(name: &[u8]) -> Option<&'static [&'static str; 256]> {
    match name {
        b"WinAnsiEncoding" => Some(&names::WIN_ANSI),
        b"MacRomanEncoding" => Some(&names::MAC_ROMAN),
        b"StandardEncoding" | b"MacExpertEncoding" => Some(&names::STANDARD),
        _ => None,
    }
}

/// The glyph name of each code: the base encoding, then `/Differences`.
fn encoding_names(
    doc: &Document<'_>,
    dict: &Dict,
    default: &'static [&'static str; 256],
) -> Vec<String> {
    let mut table = default;
    let mut differences = None;
    if let Some(encoding) = dict.get("Encoding").and_then(|o| resolve(doc, o)) {
        match &*encoding {
            Object::Name(name) => table = named_encoding(name).unwrap_or(default),
            Object::Dict(d) => {
                if let Some(name) = d.get("BaseEncoding").and_then(Object::as_name) {
                    table = named_encoding(name).unwrap_or(default);
                }
                differences = d.get("Differences").and_then(|o| resolve(doc, o));
            }
            _ => {}
        }
    }
    let mut names: Vec<String> = table.iter().map(|n| (*n).to_owned()).collect();
    if let Some(list) = differences.as_ref().and_then(|d| d.as_array()) {
        let mut code = 0usize;
        for item in list {
            match item {
                Object::Int(n) => code = usize::try_from(*n).unwrap_or(256),
                Object::Name(name) => {
                    if let Some(slot) = names.get_mut(code) {
                        *slot = String::from_utf8_lossy(name).into_owned();
                    }
                    code = code.saturating_add(1);
                }
                _ => {}
            }
        }
    }
    names
}

fn names_to_unicode(names: &[String]) -> Vec<String> {
    names.iter().map(|n| glyph_to_string(n)).collect()
}

/// The text of a glyph name: `uniXXXX`, `uXXXX`, an Adobe Glyph List name, or a name with a
/// suffix such as `a.sc`.
fn glyph_to_string(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }
    if let Some(hex) = name.strip_prefix("uni").filter(|h| h.len() == 4) {
        if let Some(c) = hex_char(hex) {
            return c.to_string();
        }
    }
    if let Some(hex) = name
        .strip_prefix('u')
        .filter(|h| (4..=6).contains(&h.len()))
    {
        if let Some(c) = hex_char(hex) {
            return c.to_string();
        }
    }
    if let Ok(i) = names::GLYPH_UNICODE.binary_search_by(|entry| entry.0.cmp(name)) {
        return char::from_u32(names::GLYPH_UNICODE[i].1)
            .map(String::from)
            .unwrap_or_default();
    }
    match name.split_once('.') {
        Some((base, _)) if !base.is_empty() => glyph_to_string(base),
        _ => String::new(),
    }
}

fn hex_char(hex: &str) -> Option<char> {
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
}

fn to_unicode(doc: &Document<'_>, dict: &Dict) -> HashMap<u32, String> {
    let Some(object) = dict.get("ToUnicode").and_then(|o| resolve(doc, o)) else {
        return HashMap::new();
    };
    let Some(stream) = object.as_stream() else {
        return HashMap::new();
    };
    match doc.stream_data(stream) {
        Ok(data) => parse_to_unicode(&data),
        Err(_) => HashMap::new(),
    }
}

/// Reads the `bfchar` and `bfrange` sections of a ToUnicode CMap. Other CMap parts are skipped.
fn parse_to_unicode(data: &[u8]) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    let mut lex = Lexer::new(data, 0);
    while let Ok(Some(token)) = lex.next_token() {
        match token {
            Token::Keyword(b"beginbfchar") => read_bfchar(&mut lex, &mut map),
            Token::Keyword(b"beginbfrange") => read_bfrange(&mut lex, &mut map),
            _ => {}
        }
        if map.len() >= MAX_CMAP_ENTRIES {
            break;
        }
    }
    map
}

fn next_token<'a>(lex: &mut Lexer<'a>) -> Option<Token<'a>> {
    lex.next_token().ok().flatten()
}

fn read_bfchar(lex: &mut Lexer<'_>, map: &mut HashMap<u32, String>) {
    loop {
        match next_token(lex) {
            Some(Token::Keyword(b"endbfchar")) | None => return,
            Some(Token::Str(src)) => match next_token(lex) {
                Some(Token::Str(dst)) => insert_code(map, &src, utf16_string(&dst)),
                Some(Token::Name(name)) => {
                    let text = glyph_to_string(&String::from_utf8_lossy(&name));
                    insert_code(map, &src, text);
                }
                Some(Token::Keyword(b"endbfchar")) | None => return,
                Some(_) => {}
            },
            Some(_) => {}
        }
        if map.len() >= MAX_CMAP_ENTRIES {
            return;
        }
    }
}

fn read_bfrange(lex: &mut Lexer<'_>, map: &mut HashMap<u32, String>) {
    loop {
        let lo = match next_token(lex) {
            Some(Token::Keyword(b"endbfrange")) | None => return,
            Some(Token::Str(s)) => s,
            Some(_) => continue,
        };
        let hi = match next_token(lex) {
            Some(Token::Str(s)) => s,
            Some(Token::Keyword(b"endbfrange")) | None => return,
            Some(_) => continue,
        };
        match next_token(lex) {
            Some(Token::Str(dst)) => {
                if let (Some(lo), Some(hi)) = (be_code(&lo), be_code(&hi)) {
                    if hi >= lo && hi - lo <= MAX_RANGE {
                        for offset in 0..=(hi - lo) {
                            let text = utf16_string(&add_to_last(&dst, offset));
                            map.insert(lo + offset, text);
                        }
                    }
                }
            }
            Some(Token::ArrayStart) => {
                let Some(lo) = be_code(&lo) else { continue };
                let mut offset = 0u32;
                loop {
                    match next_token(lex) {
                        Some(Token::Str(s)) => {
                            map.insert(lo.saturating_add(offset), utf16_string(&s));
                            offset = offset.saturating_add(1);
                        }
                        Some(Token::ArrayEnd) | None => break,
                        Some(_) => {}
                    }
                }
            }
            Some(Token::Keyword(b"endbfrange")) | None => return,
            Some(_) => {}
        }
        if map.len() >= MAX_CMAP_ENTRIES {
            return;
        }
    }
}

/// A big-endian code of one to four bytes.
fn be_code(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() || bytes.len() > 4 {
        return None;
    }
    Some(bytes.iter().fold(0u32, |acc, &b| acc << 8 | u32::from(b)))
}

fn insert_code(map: &mut HashMap<u32, String>, src: &[u8], text: String) {
    if let Some(code) = be_code(src) {
        map.insert(code, text);
    }
}

/// The destination of a `bfrange` entry at `offset`: its last code unit is increased by `offset`.
fn add_to_last(dst: &[u8], offset: u32) -> Vec<u8> {
    match be_code(dst) {
        Some(value) if dst.len() <= 4 => {
            let bytes = value.wrapping_add(offset).to_be_bytes();
            bytes[4 - dst.len()..].to_vec()
        }
        _ => dst.to_vec(),
    }
}

/// Decodes UTF-16BE text. A single byte is read as a Latin-1 character.
fn utf16_string(bytes: &[u8]) -> String {
    if let [only] = bytes {
        return char::from(*only).to_string();
    }
    let units = bytes.chunks(2).filter_map(|c| match c {
        [hi, lo] => Some(u16::from_be_bytes([*hi, *lo])),
        _ => None,
    });
    char::decode_utf16(units)
        .map(|unit| unit.unwrap_or('\u{fffd}'))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::fixtures::{t1_num, t2_num, truetype, TtGlyph};
    use crate::test_support::{page_pdf, stream_body};
    use crate::{Limits, ObjRef};

    #[test]
    fn courier_is_600_units_and_standard_helvetica_uses_afm_widths() {
        let courier = Font::standard("Courier-Oblique");
        assert_eq!(courier.width(0x41), 600.0);
        assert_eq!(courier.width(0x7f), 600.0);
        let helvetica = Font::standard("Helvetica");
        assert_eq!(helvetica.width(u32::from(b'A')), 667.0);
        assert_eq!(helvetica.unicode(u32::from(b'A')), "A");
        let times = Font::standard("Times-Roman");
        assert_eq!(times.width(u32::from(b'A')), 722.0);
    }

    #[test]
    fn to_unicode_bfchar_and_bfrange_map_codes_to_text() {
        let cmap = b"/CIDInit /ProcSet findresource begin\n\
            2 beginbfchar <41> <0058> <42> <00e9> endbfchar\n\
            1 beginbfrange <61> <62> <0030> endbfrange\n\
            1 beginbfrange <63> <63> [<00610062> <0063>] endbfrange";
        let map = parse_to_unicode(cmap);
        assert_eq!(map.get(&0x41).map(String::as_str), Some("X"));
        assert_eq!(map.get(&0x42).map(String::as_str), Some("é"));
        assert_eq!(map.get(&0x61).map(String::as_str), Some("0"));
        assert_eq!(map.get(&0x62).map(String::as_str), Some("1"));
        assert_eq!(map.get(&0x63).map(String::as_str), Some("ab"));
    }

    #[test]
    fn differences_and_winansi_name_the_glyphs() {
        let pdf = page_pdf(
            b"",
            "<< >>",
            &[
                b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
                   /Encoding << /BaseEncoding /WinAnsiEncoding /Differences [65 /Euro /uni0042] >> >>"
                    .to_vec(),
            ],
        );
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let obj = doc.object(ObjRef { num: 5, gen: 0 }).unwrap();
        let font = Font::load(&doc, obj.as_dict().unwrap());
        assert_eq!(font.unicode(0x41), "€");
        assert_eq!(font.unicode(0x42), "B");
        assert_eq!(font.unicode(0x43), "C");
        assert_eq!(font.width(0x41), 556.0);
    }

    #[test]
    fn composite_fonts_read_two_byte_codes_with_w_widths() {
        let pdf = page_pdf(
            b"",
            "<< >>",
            &[
                b"<< /Type /Font /Subtype /Type0 /BaseFont /Mystery /Encoding /Identity-H \
                 /DescendantFonts [<< /Type /Font /Subtype /CIDFontType2 /DW 500 \
                 /W [1 [300 400] 9 10 700] >>] >>"
                    .to_vec(),
            ],
        );
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let obj = doc.object(ObjRef { num: 5, gen: 0 }).unwrap();
        let font = Font::load(&doc, obj.as_dict().unwrap());
        assert_eq!(font.codes(&[0x00, 0x02, 0x41]), vec![(2, 2), (0x41, 1)]);
        assert_eq!(font.width(1), 300.0);
        assert_eq!(font.width(2), 400.0);
        assert_eq!(font.width(9), 700.0);
        assert_eq!(font.width(77), 500.0);
    }

    /// A one-triangle TrueType font whose `A` is glyph 1.
    fn triangle_program() -> Vec<u8> {
        truetype(&[TtGlyph::triangle()], &[(0x41, 1)])
    }

    /// A glyph of a rising square: moveto (10, 20), then three lines.
    fn square_charstring() -> Vec<u8> {
        let mut code: Vec<u8> = [10, 20].iter().flat_map(|&v| t2_num(v)).collect();
        code.push(21);
        code.extend([t2_num(100), t2_num(0), vec![5]].concat());
        code.extend([t2_num(0), t2_num(100), vec![5]].concat());
        code.push(14);
        code
    }

    #[test]
    fn an_embedded_truetype_program_gives_outlines_by_code() {
        let pdf = page_pdf(
            b"",
            "<< >>",
            &[
                b"<< /Type /Font /Subtype /TrueType /BaseFont /Tri /FirstChar 65 /LastChar 66 \
                   /Widths [700 700] /Encoding /WinAnsiEncoding /FontDescriptor 6 0 R >>"
                    .to_vec(),
                b"<< /Type /FontDescriptor /FontName /Tri /FontFile2 7 0 R >>".to_vec(),
                stream_body("", &triangle_program()),
            ],
        );
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let obj = doc.object(ObjRef { num: 5, gen: 0 }).unwrap();
        let font = Font::load(&doc, obj.as_dict().unwrap());
        let outline = font.glyph_outline(0x41).expect("A has an outline");
        assert_eq!(outline.units_per_em, 1000.0);
        assert_eq!(outline.segments.len(), 5);
        assert!(font.glyph_outline(0x42).is_none(), "B is not in the cmap");
        assert!(Font::standard("Helvetica").glyph_outline(0x41).is_none());
    }

    #[test]
    fn an_embedded_cff_program_maps_the_encoding_name_to_its_glyph() {
        let program =
            crate::outline::fixtures::cff(&[vec![14], square_charstring()], &["A"], &[], &[]);
        let pdf = page_pdf(
            b"",
            "<< >>",
            &[
                b"<< /Type /Font /Subtype /Type1 /BaseFont /Sq /Encoding /WinAnsiEncoding \
                   /FontDescriptor 6 0 R >>"
                    .to_vec(),
                b"<< /Type /FontDescriptor /FontName /Sq /FontFile3 7 0 R >>".to_vec(),
                stream_body("/Subtype /Type1C", &program),
            ],
        );
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let obj = doc.object(ObjRef { num: 5, gen: 0 }).unwrap();
        let font = Font::load(&doc, obj.as_dict().unwrap());
        assert_eq!(font.glyph_outline(0x41).unwrap().segments.len(), 4);
        assert!(font.glyph_outline(0x42).is_none());
    }

    #[test]
    fn a_type1_program_without_an_encoding_uses_standard_names() {
        // hsbw 0 500, then the same square: its operators and small operands read the same in
        // both charstring formats.
        let glyph = [t1_num(0), t1_num(500), vec![13], square_charstring()].concat();
        let program = crate::outline::fixtures::type1(
            &[("A", glyph)],
            &[],
            true,
            false,
            "[0.001 0 0 0.001 0 0]",
        );
        let pdf = page_pdf(
            b"",
            "<< >>",
            &[
                b"<< /Type /Font /Subtype /Type1 /BaseFont /Sq /FontDescriptor 6 0 R >>".to_vec(),
                b"<< /Type /FontDescriptor /FontName /Sq /FontFile 7 0 R >>".to_vec(),
                stream_body("", &program),
            ],
        );
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let obj = doc.object(ObjRef { num: 5, gen: 0 }).unwrap();
        let font = Font::load(&doc, obj.as_dict().unwrap());
        assert!(
            font.glyph_outline(0x41).is_some(),
            "StandardEncoding 65 is A"
        );
        assert!(font.glyph_outline(0x42).is_none());
    }

    #[test]
    fn a_composite_truetype_font_maps_cids_through_cid_to_gid() {
        let pdf = page_pdf(
            b"",
            "<< >>",
            &[
                b"<< /Type /Font /Subtype /Type0 /BaseFont /Tri /Encoding /Identity-H \
                   /DescendantFonts [6 0 R] >>"
                    .to_vec(),
                b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /Tri /FontDescriptor 7 0 R \
                   /CIDToGIDMap 9 0 R >>"
                    .to_vec(),
                b"<< /Type /FontDescriptor /FontName /Tri /FontFile2 8 0 R >>".to_vec(),
                stream_body("", &truetype(&[TtGlyph::triangle()], &[])),
                stream_body("", &[0, 0, 0, 1, 0, 0, 0, 0]),
            ],
        );
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let obj = doc.object(ObjRef { num: 5, gen: 0 }).unwrap();
        let font = Font::load(&doc, obj.as_dict().unwrap());
        assert!(font.glyph_outline(1).is_some(), "CID 1 maps to glyph 1");
        assert!(font.glyph_outline(0).is_none(), "CID 0 maps to .notdef");
        assert!(font.glyph_outline(2).is_none(), "CID 2 maps to glyph 0");
        assert!(font.glyph_outline(9).is_none(), "past the end of the map");
    }

    #[test]
    fn a_symbol_cmap_serves_codes_when_there_is_no_unicode_subtable() {
        let mut program = triangle_program();
        // Turn the cmap's (3, 1) record into (3, 0): the table directory gives the cmap offset.
        let record = program
            .windows(4)
            .position(|w| w == b"cmap")
            .expect("a cmap table");
        let offset = u32::from_be_bytes([
            program[record + 8],
            program[record + 9],
            program[record + 10],
            program[record + 11],
        ]) as usize;
        program[offset + 4 + 3] = 0;
        let pdf = page_pdf(
            b"",
            "<< >>",
            &[
                b"<< /Type /Font /Subtype /TrueType /BaseFont /Tri /FontDescriptor 6 0 R >>"
                    .to_vec(),
                b"<< /Type /FontDescriptor /FontName /Tri /FontFile2 7 0 R >>".to_vec(),
                stream_body("", &program),
            ],
        );
        let doc = Document::open(&pdf, Limits::default()).unwrap();
        let obj = doc.object(ObjRef { num: 5, gen: 0 }).unwrap();
        let font = Font::load(&doc, obj.as_dict().unwrap());
        assert!(
            font.glyph_outline(0x41).is_some(),
            "code 0x41 through the (3, 0) subtable"
        );
    }
}
