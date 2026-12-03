//! Object parser: `N G obj ... endobj` headers, values, dictionaries, arrays and references.
//!
//! Stream bodies are not read here. The parser reports where the body starts, and the document
//! decides the body length, because `/Length` may be an indirect reference.

use crate::PdfError;
use crate::lexer::{Lexer, Token};
use crate::object::{Dict, ObjRef, Object};
use crate::ranges::View;

/// An indirect object header and its value, before any stream body is read.
pub(crate) struct Indirect {
    pub(crate) id: ObjRef,
    pub(crate) value: Object,
    /// Offset of the first byte of a stream body, if the value is followed by `stream`.
    pub(crate) stream_start: Option<usize>,
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

fn too_deep() -> PdfError {
    PdfError::Limit("object nesting exceeds the depth limit".to_owned())
}

/// Parses `N G obj value`, noting a following `stream` keyword.
pub(crate) fn parse_indirect(
    data: View<'_>,
    offset: usize,
    max_depth: usize,
) -> Result<Indirect, PdfError> {
    let mut lex = Lexer::over(data, offset);
    let num = match lex.next_token()? {
        Some(Token::Int(n)) => {
            u32::try_from(n).map_err(|_| invalid("object number out of range"))?
        }
        _ => return Err(invalid("expected an object number")),
    };
    let r#gen = match lex.next_token()? {
        Some(Token::Int(g)) => u16::try_from(g).map_err(|_| invalid("generation out of range"))?,
        _ => return Err(invalid("expected a generation number")),
    };
    match lex.next_token()? {
        Some(Token::Keyword(k)) if k == b"obj" => {}
        _ => return Err(invalid("expected `obj`")),
    }
    let value = parse_value(&mut lex, 0, max_depth)?;
    let mut stream_start = None;
    let mut after = lex;
    if let Some(Token::Keyword(k)) = after.next_token()?
        && k == b"stream"
    {
        stream_start = Some(stream_body_start(data, after.pos()));
    }
    Ok(Indirect {
        id: ObjRef { num, r#gen },
        value,
        stream_start,
    })
}

/// Skips the end-of-line that follows the `stream` keyword. A bare CR is accepted too.
fn stream_body_start(data: View<'_>, mut pos: usize) -> usize {
    match data.get(pos) {
        Some(b'\r') => {
            pos += 1;
            if data.get(pos) == Some(&b'\n') {
                pos += 1;
            }
        }
        Some(b'\n') => pos += 1,
        _ => {}
    }
    pos
}

/// Parses one value starting at `offset`, such as an object inside an object stream.
pub(crate) fn parse_value_at(
    data: View<'_>,
    offset: usize,
    max_depth: usize,
) -> Result<Object, PdfError> {
    parse_value(&mut Lexer::over(data, offset), 0, max_depth)
}

fn parse_value(lex: &mut Lexer<'_>, depth: usize, max_depth: usize) -> Result<Object, PdfError> {
    let token = lex
        .next_token()?
        .ok_or_else(|| invalid("unexpected end of data"))?;
    let object = match token {
        Token::Int(n) => {
            if let Some(reference) = reference_ahead(lex, n)? {
                return Ok(Object::Ref(reference));
            }
            Object::Int(n)
        }
        Token::Real(r) => Object::Real(r),
        Token::Name(name) => Object::Name(name),
        Token::Str(s) => Object::Str(s),
        Token::ArrayStart => {
            if depth >= max_depth {
                return Err(too_deep());
            }
            let mut items = Vec::new();
            loop {
                let mut peek = *lex;
                match peek.next_token()? {
                    Some(Token::ArrayEnd) => {
                        *lex = peek;
                        break;
                    }
                    None => return Err(invalid("unterminated array")),
                    Some(_) => items.push(parse_value(lex, depth + 1, max_depth)?),
                }
            }
            Object::Array(items)
        }
        Token::DictStart => {
            if depth >= max_depth {
                return Err(too_deep());
            }
            Object::Dict(parse_dict(lex, depth, max_depth)?)
        }
        Token::Keyword(k) => match k {
            b"true" => Object::Bool(true),
            b"false" => Object::Bool(false),
            b"null" => Object::Null,
            _ => return Err(invalid("unexpected keyword in object")),
        },
        Token::ArrayEnd | Token::DictEnd => return Err(invalid("unbalanced delimiter")),
    };
    Ok(object)
}

/// Dictionary body after `<<`, up to and including `>>`.
fn parse_dict(lex: &mut Lexer<'_>, depth: usize, max_depth: usize) -> Result<Dict, PdfError> {
    let mut dict = Dict::new();
    loop {
        match lex.next_token()? {
            Some(Token::DictEnd) => return Ok(dict),
            Some(Token::Name(key)) => {
                let value = parse_value(lex, depth + 1, max_depth)?;
                dict.insert(key, value);
            }
            None => return Err(invalid("unterminated dictionary")),
            Some(_) => return Err(invalid("dictionary key is not a name")),
        }
    }
}

/// If `first` is followed by `gen R`, returns the reference and consumes those tokens.
fn reference_ahead(lex: &mut Lexer<'_>, first: i64) -> Result<Option<ObjRef>, PdfError> {
    let mut ahead = *lex;
    let r#gen = ahead.next_token().ok().flatten();
    let marker = ahead.next_token().ok().flatten();
    let (Some(Token::Int(r#gen)), Some(Token::Keyword(k))) = (r#gen, marker) else {
        return Ok(None);
    };
    if k != b"R" {
        return Ok(None);
    }
    let num = u32::try_from(first).map_err(|_| invalid("reference number out of range"))?;
    let r#gen = u16::try_from(r#gen).map_err(|_| invalid("reference generation out of range"))?;
    *lex = ahead;
    Ok(Some(ObjRef { num, r#gen }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_values_and_references() {
        let data = b"1 0 obj << /A [1 2 0 R .5 (x)] /B << /C true /D null >> /E 3 0 R >> endobj";
        let ind = parse_indirect(View::full(data), 0, 64).unwrap();
        assert_eq!(ind.id, ObjRef { num: 1, r#gen: 0 });
        assert_eq!(ind.stream_start, None);
        let a = ind.value.get("A").unwrap().as_array().unwrap();
        assert_eq!(a[0], Object::Int(1));
        assert_eq!(a[1], Object::Ref(ObjRef { num: 2, r#gen: 0 }));
        assert_eq!(a[2], Object::Real(0.5));
        assert_eq!(
            ind.value.get("B").unwrap().get("C"),
            Some(&Object::Bool(true))
        );
        assert_eq!(
            ind.value.get("E"),
            Some(&Object::Ref(ObjRef { num: 3, r#gen: 0 }))
        );
    }

    #[test]
    fn reports_stream_body_start_after_eol() {
        let data = b"4 0 obj\n<< /Length 2 >>\nstream\r\nHI\nendstream\nendobj";
        let ind = parse_indirect(View::full(data), 0, 64).unwrap();
        let start = ind.stream_start.unwrap();
        assert_eq!(&data[start..start + 2], b"HI");
    }

    #[test]
    fn enforces_the_nesting_depth_limit() {
        let data = b"[[[[1]]]]";
        assert!(parse_value_at(View::full(data), 0, 3).is_err());
        assert!(parse_value_at(View::full(data), 0, 4).is_ok());
    }

    #[test]
    fn rejects_malformed_objects() {
        for bad in [
            &b"x 0 obj 1 endobj"[..],
            b"1 0 obj << /A >> endobj",
            b"1 0 obj << 2 3 >> endobj",
            b"1 0 obj [1 2 endobj",
            b"1 0 obj ]",
            b"99999999999 0 obj 1 endobj",
        ] {
            assert!(
                parse_indirect(View::full(bad), 0, 64).is_err(),
                "{:?}",
                String::from_utf8_lossy(bad)
            );
        }
    }
}
