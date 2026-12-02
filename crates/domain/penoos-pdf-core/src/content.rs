//! Content-stream tokenizer and operator parser (ISO 32000 §7.8.2, §8.1 and §8.2).
//!
//! A content stream is operands followed by an operator keyword. Malformed tokens never stop the
//! scan: the operand list being built is dropped and counted in [`ContentLexer::skipped`], and the
//! scan resumes at the next token. Inline images (`BI ... ID <data> EI`) come back as one item.

use crate::lexer::{Lexer, Token, is_delim, is_ws};
use crate::object::{Dict, Object};

/// Operands kept for one operator. Extra operands are dropped.
const MAX_OPERANDS: usize = 4096;
/// Nesting of arrays and dictionaries among operands.
const MAX_NESTING: usize = 32;
/// Entries read from an inline image dictionary.
const MAX_INLINE_KEYS: usize = 64;

/// One operator with its operands.
#[derive(Debug)]
pub(crate) struct Operation<'a> {
    pub(crate) name: &'a [u8],
    pub(crate) operands: Vec<Object>,
}

/// One item of a content stream.
#[derive(Debug)]
pub(crate) enum Item<'a> {
    Op(Operation<'a>),
    /// An inline image: its dictionary (keys as written, abbreviations included) and its data.
    InlineImage {
        dict: Dict,
        data: Vec<u8>,
    },
}

/// A cursor over a content stream that yields operators with their operands.
pub(crate) struct ContentLexer<'a> {
    data: &'a [u8],
    lex: Lexer<'a>,
    /// Malformed operand lists or tokens skipped so far.
    pub(crate) skipped: usize,
}

impl<'a> ContentLexer<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            lex: Lexer::new(data, 0),
            skipped: 0,
        }
    }

    /// The next operator or inline image, or `None` at the end of the stream.
    pub(crate) fn next_item(&mut self) -> Option<Item<'a>> {
        let mut operands: Vec<Object> = Vec::new();
        loop {
            let before = self.lex.pos();
            let token = match self.lex.next_token() {
                Ok(Some(token)) => token,
                Ok(None) => return None,
                Err(_) => {
                    self.skipped += 1;
                    operands.clear();
                    if self.lex.pos() <= before {
                        self.lex = Lexer::new(self.data, before + 1);
                    }
                    continue;
                }
            };
            match token {
                Token::Keyword(b"true") => push(&mut operands, Object::Bool(true)),
                Token::Keyword(b"false") => push(&mut operands, Object::Bool(false)),
                Token::Keyword(b"null") => push(&mut operands, Object::Null),
                Token::Keyword(b"BI") => match self.inline_image() {
                    Ok(item) => return Some(item),
                    Err(()) => self.drop_operands(&mut operands),
                },
                Token::Keyword(name) => {
                    return Some(Item::Op(Operation { name, operands }));
                }
                Token::ArrayEnd | Token::DictEnd => self.drop_operands(&mut operands),
                other => match self.value_from(other, 0) {
                    Ok(object) => push(&mut operands, object),
                    Err(()) => self.drop_operands(&mut operands),
                },
            }
        }
    }

    fn drop_operands(&mut self, operands: &mut Vec<Object>) {
        self.skipped += 1;
        operands.clear();
    }

    fn next(&mut self) -> Result<Token<'a>, ()> {
        match self.lex.next_token() {
            Ok(Some(token)) => Ok(token),
            _ => Err(()),
        }
    }

    /// Builds an operand from a token already read. A keyword other than `true`, `false` or
    /// `null` is an error; callers that can see one put the lexer back in front of it.
    fn value_from(&mut self, token: Token<'a>, depth: usize) -> Result<Object, ()> {
        Ok(match token {
            Token::Int(n) => Object::Int(n),
            Token::Real(r) => Object::Real(r),
            Token::Name(n) => Object::Name(n),
            Token::Str(s) => Object::Str(s),
            Token::Keyword(b"true") => Object::Bool(true),
            Token::Keyword(b"false") => Object::Bool(false),
            Token::Keyword(b"null") => Object::Null,
            Token::ArrayStart => {
                if depth >= MAX_NESTING {
                    return Err(());
                }
                let mut items = Vec::new();
                loop {
                    let save = self.lex;
                    let token = self.next()?;
                    if matches!(token, Token::ArrayEnd) {
                        break;
                    }
                    if !is_value_start(&token) {
                        self.lex = save;
                        return Err(());
                    }
                    let object = self.value_from(token, depth + 1)?;
                    if items.len() < MAX_OPERANDS {
                        items.push(object);
                    }
                }
                Object::Array(items)
            }
            Token::DictStart => {
                if depth >= MAX_NESTING {
                    return Err(());
                }
                let mut dict = Dict::new();
                loop {
                    let save = self.lex;
                    match self.next()? {
                        Token::DictEnd => break,
                        Token::Name(key) => {
                            let save_value = self.lex;
                            let token = self.next()?;
                            if !is_value_start(&token) {
                                self.lex = save_value;
                                return Err(());
                            }
                            let value = self.value_from(token, depth + 1)?;
                            dict.insert(key, value);
                        }
                        _ => {
                            self.lex = save;
                            return Err(());
                        }
                    }
                }
                Object::Dict(dict)
            }
            _ => return Err(()),
        })
    }

    /// Reads an inline image after `BI`: the dictionary up to `ID`, then the data up to `EI`.
    fn inline_image(&mut self) -> Result<Item<'a>, ()> {
        let mut dict = Dict::new();
        loop {
            let save = self.lex;
            match self.next()? {
                Token::Keyword(b"ID") => break,
                Token::Name(key) => {
                    if dict.len() >= MAX_INLINE_KEYS {
                        return Err(());
                    }
                    let save_value = self.lex;
                    let token = self.next()?;
                    if !is_value_start(&token) {
                        self.lex = save_value;
                        return Err(());
                    }
                    let value = self.value_from(token, 1)?;
                    dict.insert(key, value);
                }
                _ => {
                    self.lex = save;
                    return Err(());
                }
            }
        }
        let data = self.data;
        let after_id = self.lex.pos();
        let start = if data.get(after_id).is_some_and(|&b| is_ws(b)) {
            after_id + 1
        } else {
            after_id
        };
        let (end, resume) =
            match fixed_length(&dict).and_then(|len| check_ei(data, start.checked_add(len)?)) {
                Some(found) => found,
                None => scan_for_ei(data, start).ok_or(())?,
            };
        self.lex = Lexer::new(data, resume);
        Ok(Item::InlineImage {
            dict,
            data: data[start..end].to_vec(),
        })
    }
}

fn push(operands: &mut Vec<Object>, object: Object) {
    if operands.len() < MAX_OPERANDS {
        operands.push(object);
    }
}

fn is_value_start(token: &Token<'_>) -> bool {
    matches!(
        token,
        Token::Int(_)
            | Token::Real(_)
            | Token::Name(_)
            | Token::Str(_)
            | Token::ArrayStart
            | Token::DictStart
            | Token::Keyword(b"true" | b"false" | b"null")
    )
}

/// The byte length of an unfiltered inline image, from its width, height, bits and components.
fn fixed_length(dict: &Dict) -> Option<usize> {
    if dict.get("F").or_else(|| dict.get("Filter")).is_some() {
        return None;
    }
    let width = int_key(dict, "W", "Width")?;
    let height = int_key(dict, "H", "Height")?;
    let is_mask = dict
        .get("IM")
        .or_else(|| dict.get("ImageMask"))
        .and_then(Object::as_bool)
        .unwrap_or(false);
    let (bits, comps) = if is_mask {
        (1, 1)
    } else {
        let bits = int_key(dict, "BPC", "BitsPerComponent")?;
        let comps = match dict
            .get("CS")
            .or_else(|| dict.get("ColorSpace"))?
            .as_name()?
        {
            b"G" | b"DeviceGray" | b"I" | b"Indexed" => 1,
            b"RGB" | b"DeviceRGB" => 3,
            b"CMYK" | b"DeviceCMYK" => 4,
            _ => return None,
        };
        (bits, comps)
    };
    let row = width
        .checked_mul(comps)?
        .checked_mul(bits)?
        .checked_add(7)?
        / 8;
    usize::try_from(row.checked_mul(height)?).ok()
}

fn int_key(dict: &Dict, short: &str, long: &str) -> Option<i64> {
    dict.get(short)
        .or_else(|| dict.get(long))
        .and_then(Object::as_int)
        .filter(|&n| n > 0)
}

/// If `EI` follows `at` (after optional whitespace), returns the data end and the resume point.
fn check_ei(data: &[u8], at: usize) -> Option<(usize, usize)> {
    if at > data.len() {
        return None;
    }
    let mut pos = at;
    while data.get(pos).is_some_and(|&b| is_ws(b)) {
        pos += 1;
    }
    if data.get(pos..pos + 2) == Some(b"EI") && ei_ends_token(data, pos + 2) {
        Some((at, pos + 2))
    } else {
        None
    }
}

/// Finds the first whitespace-delimited `EI` after `start`, for filtered or inconsistent data.
fn scan_for_ei(data: &[u8], start: usize) -> Option<(usize, usize)> {
    let mut i = start + 1;
    while i + 1 < data.len() {
        if data[i] == b'E'
            && data[i + 1] == b'I'
            && is_ws(data[i - 1])
            && ei_ends_token(data, i + 2)
        {
            return Some((i - 1, i + 2));
        }
        i += 1;
    }
    None
}

fn ei_ends_token(data: &[u8], at: usize) -> bool {
    data.get(at).is_none_or(|&b| is_ws(b) || is_delim(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(data: &[u8]) -> (Vec<String>, usize) {
        let mut lex = ContentLexer::new(data);
        let mut out = Vec::new();
        while let Some(item) = lex.next_item() {
            out.push(match item {
                Item::Op(op) => format!("{}{:?}", String::from_utf8_lossy(op.name), op.operands),
                Item::InlineImage { data, .. } => format!("INLINE{}", data.len()),
            });
        }
        (out, lex.skipped)
    }

    #[test]
    fn splits_operands_from_operators() {
        let (ops, skipped) = items(b"1 0 0 1 10 20 cm /F1 12 Tf [(a) -20 (b)] TJ");
        assert_eq!(skipped, 0);
        assert_eq!(
            ops[0],
            "cm[Int(1), Int(0), Int(0), Int(1), Int(10), Int(20)]"
        );
        assert_eq!(ops[1], "Tf[Name([70, 49]), Int(12)]");
        assert!(ops[2].starts_with("TJ[Array([Str([97]), Int(-20), Str([98])])]"));
    }

    #[test]
    fn reads_an_unfiltered_inline_image_by_its_length() {
        let (ops, _) = items(b"BI /W 2 /H 1 /BPC 8 /CS /G ID \x01\x02 EI Q");
        assert_eq!(ops, vec!["INLINE2".to_owned(), "Q[]".to_owned()]);
    }

    #[test]
    fn scans_for_ei_in_filtered_inline_images() {
        let (ops, _) = items(b"BI /F /AHx ID 41 42> EI Q");
        assert_eq!(ops, vec!["INLINE6".to_owned(), "Q[]".to_owned()]);
    }

    #[test]
    fn drops_a_malformed_operand_list_and_resumes() {
        let (ops, skipped) = items(b"1 2 ) re 3 4 m");
        assert!(skipped >= 1);
        assert_eq!(ops, vec!["re[]".to_owned(), "m[Int(3), Int(4)]".to_owned()]);
    }

    #[test]
    fn stops_a_keyword_inside_an_array_from_swallowing_the_operator() {
        let (ops, skipped) = items(b"[1 2 Tj Q");
        assert_eq!(skipped, 1);
        assert_eq!(ops, vec!["Tj[]".to_owned(), "Q[]".to_owned()]);
    }

    #[test]
    fn bounds_operand_nesting_without_panicking() {
        let mut data = vec![b'['; 200];
        data.extend(b" Tj");
        let (ops, skipped) = items(&data);
        assert_eq!(ops, vec!["Tj[]".to_owned()]);
        assert!(skipped >= 1);
    }
}
