//! Byte-slice tokenizer for PDF syntax (ISO 32000 §7.2).
//!
//! Every read is bounds-checked. Malformed tokens are a `PdfError`, never a panic. Keywords are
//! returned as raw bytes so the parser decides which ones it accepts.

use crate::ranges::View;
use crate::PdfError;

/// A PDF lexical token.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Token<'a> {
    Int(i64),
    Real(f64),
    /// A name with `#xx` escapes already decoded, without the leading `/`.
    Name(Vec<u8>),
    /// A literal or hexadecimal string with escapes decoded.
    Str(Vec<u8>),
    ArrayStart,
    ArrayEnd,
    DictStart,
    DictEnd,
    /// Any other regular word, such as `obj`, `R`, `true` or `stream`.
    Keyword(&'a [u8]),
}

/// A cursor over PDF bytes. Copying a lexer is a cheap way to look ahead.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lexer<'a> {
    data: View<'a>,
    pos: usize,
}

pub(crate) fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | 0)
}

pub(crate) fn is_delim(b: u8) -> bool {
    matches!(
        b,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

pub(crate) fn is_regular(b: u8) -> bool {
    !is_ws(b) && !is_delim(b)
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

impl<'a> Lexer<'a> {
    /// A lexer that starts reading at `pos`. A position past the end yields no tokens.
    pub(crate) fn new(data: &'a [u8], pos: usize) -> Self {
        Self::over(View::full(data), pos)
    }

    /// A lexer over `data`, which may be sparse. A byte that is not loaded ends the token stream
    /// as if the data ended, and the read is recorded as refused (see [`View`]).
    pub(crate) fn over(data: View<'a>, pos: usize) -> Self {
        Self { data, pos }
    }

    /// The byte offset of the next unread byte.
    pub(crate) fn pos(&self) -> usize {
        self.pos
    }

    /// Returns the next token, or `None` at the end of the data.
    pub(crate) fn next_token(&mut self) -> Result<Option<Token<'a>>, PdfError> {
        self.skip_space();
        let data = self.data;
        let Some(&c) = data.get(self.pos) else {
            return Ok(None);
        };
        let start = self.pos;
        let token = match c {
            b'[' => {
                self.pos += 1;
                Token::ArrayStart
            }
            b']' => {
                self.pos += 1;
                Token::ArrayEnd
            }
            b'{' | b'}' => {
                self.pos += 1;
                Token::Keyword(data.slice(start, self.pos).unwrap_or_default())
            }
            b'<' if data.get(start + 1) == Some(&b'<') => {
                self.pos += 2;
                Token::DictStart
            }
            b'<' => self.hex_string()?,
            b'>' if data.get(start + 1) == Some(&b'>') => {
                self.pos += 2;
                Token::DictEnd
            }
            b'>' => return Err(invalid("stray `>` outside a dictionary")),
            b'(' => self.literal_string()?,
            b'/' => self.name(),
            b')' => return Err(invalid("stray `)`")),
            _ => {
                while data.get(self.pos).is_some_and(|&b| is_regular(b)) {
                    self.pos += 1;
                }
                let run = data.slice(start, self.pos).unwrap_or_default();
                parse_number(run).unwrap_or(Token::Keyword(run))
            }
        };
        Ok(Some(token))
    }

    fn skip_space(&mut self) {
        let data = self.data;
        loop {
            while data.get(self.pos).is_some_and(|&b| is_ws(b)) {
                self.pos += 1;
            }
            if data.get(self.pos) == Some(&b'%') {
                while data
                    .get(self.pos)
                    .is_some_and(|&b| b != b'\r' && b != b'\n')
                {
                    self.pos += 1;
                }
            } else {
                return;
            }
        }
    }

    fn name(&mut self) -> Token<'a> {
        let data = self.data;
        self.pos += 1;
        let mut out = Vec::new();
        while let Some(&b) = data.get(self.pos) {
            if !is_regular(b) {
                break;
            }
            if b == b'#' {
                let hi = data.get(self.pos + 1).and_then(|&h| hex_val(h));
                let lo = data.get(self.pos + 2).and_then(|&l| hex_val(l));
                if let (Some(hi), Some(lo)) = (hi, lo) {
                    out.push(hi << 4 | lo);
                    self.pos += 3;
                    continue;
                }
            }
            out.push(b);
            self.pos += 1;
        }
        Token::Name(out)
    }

    fn literal_string(&mut self) -> Result<Token<'a>, PdfError> {
        let data = self.data;
        self.pos += 1;
        let mut depth = 1usize;
        let mut out = Vec::new();
        loop {
            let Some(&c) = data.get(self.pos) else {
                return Err(invalid("unterminated literal string"));
            };
            self.pos += 1;
            match c {
                b'(' => {
                    depth += 1;
                    out.push(c);
                }
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(Token::Str(out));
                    }
                    out.push(c);
                }
                b'\r' => {
                    // An end-of-line inside a string reads as a single newline.
                    if data.get(self.pos) == Some(&b'\n') {
                        self.pos += 1;
                    }
                    out.push(b'\n');
                }
                b'\\' => self.escape(&mut out)?,
                _ => out.push(c),
            }
        }
    }

    /// Decodes one escape sequence; the backslash has already been consumed.
    fn escape(&mut self, out: &mut Vec<u8>) -> Result<(), PdfError> {
        let data = self.data;
        let Some(&e) = data.get(self.pos) else {
            return Err(invalid("unterminated literal string"));
        };
        self.pos += 1;
        let byte = match e {
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'b' => 0x08,
            b'f' => 0x0c,
            b'\r' => {
                if data.get(self.pos) == Some(&b'\n') {
                    self.pos += 1;
                }
                return Ok(());
            }
            b'\n' => return Ok(()),
            b'0'..=b'7' => {
                let mut value = u32::from(e - b'0');
                for _ in 0..2 {
                    match data.get(self.pos) {
                        Some(&d @ b'0'..=b'7') => {
                            value = value * 8 + u32::from(d - b'0');
                            self.pos += 1;
                        }
                        _ => break,
                    }
                }
                // High-order overflow is ignored, as the specification requires.
                value as u8
            }
            other => other,
        };
        out.push(byte);
        Ok(())
    }

    fn hex_string(&mut self) -> Result<Token<'a>, PdfError> {
        let data = self.data;
        self.pos += 1;
        let mut out = Vec::new();
        let mut high: Option<u8> = None;
        loop {
            let Some(&c) = data.get(self.pos) else {
                return Err(invalid("unterminated hexadecimal string"));
            };
            self.pos += 1;
            if c == b'>' {
                break;
            }
            if is_ws(c) {
                continue;
            }
            let v = hex_val(c).ok_or_else(|| invalid("bad digit in hexadecimal string"))?;
            match high.take() {
                Some(h) => out.push(h << 4 | v),
                None => high = Some(v),
            }
        }
        if let Some(h) = high {
            out.push(h << 4);
        }
        Ok(Token::Str(out))
    }
}

/// Reads a run of regular bytes as a number, or returns `None` when it is not one.
///
/// Accepts `+`/`-` signs, `.5`, `-3.` and `+2`. Integers beyond `i64` become reals.
fn parse_number(run: &[u8]) -> Option<Token<'_>> {
    let (neg, body) = match run.first()? {
        b'+' => (false, &run[1..]),
        b'-' => (true, &run[1..]),
        _ => (false, run),
    };
    let digits = body.iter().filter(|b| b.is_ascii_digit()).count();
    let dots = body.iter().filter(|&&b| b == b'.').count();
    if digits == 0 || digits + dots != body.len() || dots > 1 {
        return None;
    }
    if dots == 0 {
        let text = std::str::from_utf8(body).ok()?;
        if let Ok(value) = text.parse::<i64>() {
            return Some(Token::Int(if neg { -value } else { value }));
        }
    }
    let dot = body.iter().position(|&b| b == b'.');
    let (int, frac) = match dot {
        Some(d) => (&body[..d], &body[d + 1..]),
        None => (body, &body[body.len()..]),
    };
    let mut text = String::new();
    if neg {
        text.push('-');
    }
    text.push_str(if int.is_empty() {
        "0"
    } else {
        std::str::from_utf8(int).ok()?
    });
    text.push('.');
    text.push_str(if frac.is_empty() {
        "0"
    } else {
        std::str::from_utf8(frac).ok()?
    });
    text.parse::<f64>().ok().map(Token::Real)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(data: &[u8]) -> Vec<Token<'_>> {
        let mut lex = Lexer::new(data, 0);
        let mut out = Vec::new();
        while let Some(t) = lex.next_token().unwrap() {
            out.push(t);
        }
        out
    }

    #[test]
    fn reads_integer_and_real_forms() {
        let tokens = all(b"12 -7 +2 .5 -3. 1.25 1.2.3 99999999999999999999");
        assert_eq!(tokens[0], Token::Int(12));
        assert_eq!(tokens[1], Token::Int(-7));
        assert_eq!(tokens[2], Token::Int(2));
        assert_eq!(tokens[3], Token::Real(0.5));
        assert_eq!(tokens[4], Token::Real(-3.0));
        assert_eq!(tokens[5], Token::Real(1.25));
        assert_eq!(tokens[6], Token::Keyword(b"1.2.3"));
        assert_eq!(tokens[7], Token::Real(1e20));
    }

    #[test]
    fn decodes_name_hex_escapes() {
        assert_eq!(all(b"/A#20B /x#zz /")[0], Token::Name(b"A B".to_vec()));
        assert_eq!(all(b"/A#20B /x#zz /")[1], Token::Name(b"x#zz".to_vec()));
        assert_eq!(all(b"/A#20B /x#zz /")[2], Token::Name(Vec::new()));
    }

    #[test]
    fn literal_strings_nest_parens_and_decode_escapes() {
        let tokens = all(b"(a(b)c) (\\n\\r\\t\\b\\f\\(\\)\\\\) (\\053\\7\\0019) (x\\\ny)");
        assert_eq!(tokens[0], Token::Str(b"a(b)c".to_vec()));
        assert_eq!(
            tokens[1],
            Token::Str(vec![b'\n', b'\r', b'\t', 8, 12, b'(', b')', b'\\'])
        );
        assert_eq!(tokens[2], Token::Str(vec![b'+', 7, 1, b'9']));
        assert_eq!(tokens[3], Token::Str(b"xy".to_vec()));
    }

    #[test]
    fn literal_string_normalises_end_of_line() {
        assert_eq!(all(b"(a\r\nb\rc)")[0], Token::Str(b"a\nb\nc".to_vec()));
    }

    #[test]
    fn hex_strings_skip_space_and_pad_odd_digits() {
        let tokens = all(b"<41 42\n4> <>");
        assert_eq!(tokens[0], Token::Str(vec![0x41, 0x42, 0x40]));
        assert_eq!(tokens[1], Token::Str(Vec::new()));
    }

    #[test]
    fn comments_delimiters_and_keywords() {
        let tokens = all(b"%note\n[ << /K true >> null ] R");
        assert_eq!(
            tokens,
            vec![
                Token::ArrayStart,
                Token::DictStart,
                Token::Name(b"K".to_vec()),
                Token::Keyword(b"true"),
                Token::DictEnd,
                Token::Keyword(b"null"),
                Token::ArrayEnd,
                Token::Keyword(b"R"),
            ]
        );
    }

    #[test]
    fn malformed_tokens_are_errors_not_panics() {
        for bad in [&b"(abc"[..], b"<4", b"<zz>", b">", b")", b"(\\"] {
            let mut lex = Lexer::new(bad, 0);
            let mut result = Ok(Some(Token::ArrayStart));
            while let Ok(Some(_)) = result {
                result = lex.next_token();
            }
            assert!(
                result.is_err(),
                "{:?} should fail",
                String::from_utf8_lossy(bad)
            );
        }
    }
}
