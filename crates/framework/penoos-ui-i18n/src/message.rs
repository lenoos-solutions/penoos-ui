//! Messages: a subset of ICU MessageFormat.
//!
//! ```text
//! Hello {name}!
//! {count, plural, one {# post} other {# posts}}
//! {gender, select, female {She} male {He} other {They}} replied.
//! Read the <b>terms</b> first.
//! ```
//!
//! - `{name}` inserts an argument.
//! - `{n, plural, one {..} other {..}}` picks by the plural category of `n` in the locale, or by
//!   an exact `=0` case. `#` inside a case is the count. `offset:N` is supported. `other` is
//!   required.
//! - `{x, select, a {..} other {..}}` picks by the text of `x`. `other` is required.
//! - `<b>..</b>` and `<br/>` are typed tags. They are returned as structure by
//!   [`Message::format_rich`] so a component can map them. They are never HTML: nothing in a
//!   message is parsed as markup by the browser.
//! - `'{'`, `'}'`, `'<'`, `'>'`, and `'#'` quote a special character, and `''` is an apostrophe.
//!
//! Limits: 4096 bytes and 8 levels of nesting, so a hostile catalog cannot blow the stack.

use std::collections::BTreeSet;
use std::fmt;

use crate::plural::{Category, category};

const MAX_LEN: usize = 4096;
const MAX_DEPTH: usize = 8;

/// A parsed piece of a message.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// Literal text.
    Text(String),
    /// An argument placeholder.
    Arg(String),
    /// `#` inside a plural case: the count after the offset.
    Pound,
    /// A plural choice.
    Plural {
        /// The argument that holds the count.
        arg: String,
        /// The offset subtracted before choosing a category.
        offset: f64,
        /// Cases: `one`, `other`, or `=3`.
        cases: Vec<(String, Vec<Node>)>,
    },
    /// A choice by text.
    Select {
        /// The argument that holds the text.
        arg: String,
        /// Cases by value, with `other` last.
        cases: Vec<(String, Vec<Node>)>,
    },
    /// A typed tag with children.
    Tag {
        /// The tag name.
        name: String,
        /// What is inside it.
        children: Vec<Node>,
    },
}

/// A parsed message.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    nodes: Vec<Node>,
}

/// Where and why a message did not parse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageError {
    /// The byte offset.
    pub at: usize,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at byte {}: {}", self.at, self.message)
    }
}

impl std::error::Error for MessageError {}

/// An argument value.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// Text.
    Str(String),
    /// A number.
    Num(f64),
}

impl From<&str> for Arg {
    fn from(v: &str) -> Self {
        Self::Str(v.to_owned())
    }
}
impl From<String> for Arg {
    fn from(v: String) -> Self {
        Self::Str(v)
    }
}
impl From<&String> for Arg {
    fn from(v: &String) -> Self {
        Self::Str(v.clone())
    }
}
macro_rules! arg_from_number {
    ($($t:ty),*) => {$(
        impl From<$t> for Arg {
            fn from(v: $t) -> Self { Self::Num(f64::from(v)) }
        }
    )*};
}
arg_from_number!(i8, i16, i32, u8, u16, u32, f32, f64);
impl From<usize> for Arg {
    fn from(v: usize) -> Self {
        Self::Num(v as f64)
    }
}
impl From<i64> for Arg {
    fn from(v: i64) -> Self {
        Self::Num(v as f64)
    }
}
impl From<u64> for Arg {
    fn from(v: u64) -> Self {
        Self::Num(v as f64)
    }
}

/// Named arguments for a message.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Args(Vec<(String, Arg)>);

impl Args {
    /// No arguments.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an argument.
    #[must_use]
    pub fn with(mut self, name: &str, value: impl Into<Arg>) -> Self {
        self.0.push((name.to_owned(), value.into()));
        self
    }

    fn get(&self, name: &str) -> Option<&Arg> {
        self.0.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
}

/// Why a message could not be formatted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormatError {
    /// An argument the message uses was not given.
    MissingArg(String),
    /// A plural needs a number, and the argument is text.
    NotANumber(String),
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingArg(name) => write!(f, "missing argument `{name}`"),
            Self::NotANumber(name) => write!(f, "argument `{name}` must be a number"),
        }
    }
}

impl std::error::Error for FormatError {}

/// A piece of formatted rich text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chunk {
    /// Plain text.
    Text(String),
    /// A typed tag around more chunks.
    Tag {
        /// The tag name.
        name: String,
        /// What is inside it.
        children: Vec<Chunk>,
    },
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl Message {
    /// Parses `source`.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageError`] for unbalanced braces or tags, a plural or select without
    /// `other`, an unknown plural category, or a message over the limits.
    pub fn parse(source: &str) -> Result<Self, MessageError> {
        if source.len() > MAX_LEN {
            return Err(MessageError {
                at: MAX_LEN,
                message: "the message is too long".to_owned(),
            });
        }
        let mut parser = Parser {
            src: source,
            pos: 0,
        };
        let nodes = parser.nodes(0, false)?;
        if parser.pos < source.len() {
            return Err(parser.error("unexpected `}` or closing tag"));
        }
        Ok(Self { nodes })
    }

    /// The names of every argument the message reads, including those inside cases.
    pub fn arg_names(&self) -> BTreeSet<String> {
        fn walk(nodes: &[Node], out: &mut BTreeSet<String>) {
            for node in nodes {
                match node {
                    Node::Arg(name) => {
                        out.insert(name.clone());
                    }
                    Node::Plural { arg, cases, .. } | Node::Select { arg, cases } => {
                        out.insert(arg.clone());
                        cases.iter().for_each(|(_, body)| walk(body, out));
                    }
                    Node::Tag { children, .. } => walk(children, out),
                    Node::Text(_) | Node::Pound => {}
                }
            }
        }
        let mut names = BTreeSet::new();
        walk(&self.nodes, &mut names);
        names
    }

    /// The plural case selectors the message uses, such as `one`, `other`, and `=0`.
    pub fn plural_selectors(&self) -> Vec<String> {
        fn walk(nodes: &[Node], out: &mut Vec<String>) {
            for node in nodes {
                match node {
                    Node::Plural { cases, .. } => {
                        out.extend(cases.iter().map(|(sel, _)| sel.clone()));
                        cases.iter().for_each(|(_, body)| walk(body, out));
                    }
                    Node::Select { cases, .. } => {
                        cases.iter().for_each(|(_, body)| walk(body, out))
                    }
                    Node::Tag { children, .. } => walk(children, out),
                    _ => {}
                }
            }
        }
        let mut selectors = Vec::new();
        walk(&self.nodes, &mut selectors);
        selectors
    }

    /// Formats the message as plain text. Tags are dropped and their content is kept.
    ///
    /// # Errors
    ///
    /// Returns a [`FormatError`] for a missing argument or a non-number used as a count.
    pub fn format(&self, lang: &str, args: &Args) -> Result<String, FormatError> {
        let chunks = self.format_rich(lang, args)?;
        fn flatten(chunks: &[Chunk], out: &mut String) {
            for chunk in chunks {
                match chunk {
                    Chunk::Text(t) => out.push_str(t),
                    Chunk::Tag { children, .. } => flatten(children, out),
                }
            }
        }
        let mut out = String::new();
        flatten(&chunks, &mut out);
        Ok(out)
    }

    /// Formats the message and keeps tags as structure, so a component can map `b` to a bold
    /// element. Text is never interpreted as markup.
    ///
    /// # Errors
    ///
    /// As [`Message::format`].
    pub fn format_rich(&self, lang: &str, args: &Args) -> Result<Vec<Chunk>, FormatError> {
        render(&self.nodes, lang, args, None)
    }
}

fn number_text(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        n.to_string()
    }
}

fn push_text(out: &mut Vec<Chunk>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(Chunk::Text(last)) = out.last_mut() {
        last.push_str(text);
    } else {
        out.push(Chunk::Text(text.to_owned()));
    }
}

fn render(
    nodes: &[Node],
    lang: &str,
    args: &Args,
    count: Option<f64>,
) -> Result<Vec<Chunk>, FormatError> {
    let mut out: Vec<Chunk> = Vec::new();
    for node in nodes {
        match node {
            Node::Text(t) => push_text(&mut out, t),
            Node::Pound => push_text(&mut out, &number_text(count.unwrap_or(0.0))),
            Node::Arg(name) => match args.get(name) {
                Some(Arg::Str(s)) => push_text(&mut out, s),
                Some(Arg::Num(n)) => push_text(&mut out, &number_text(*n)),
                None => return Err(FormatError::MissingArg(name.clone())),
            },
            Node::Plural { arg, offset, cases } => {
                let n = match args.get(arg) {
                    Some(Arg::Num(n)) => *n,
                    Some(Arg::Str(_)) => return Err(FormatError::NotANumber(arg.clone())),
                    None => return Err(FormatError::MissingArg(arg.clone())),
                };
                let shown = n - offset;
                let exact = format!("={}", number_text(n));
                let chosen = cases
                    .iter()
                    .find(|(sel, _)| *sel == exact)
                    .or_else(|| {
                        let wanted = category(lang, shown).name();
                        cases.iter().find(|(sel, _)| sel == wanted)
                    })
                    .or_else(|| cases.iter().find(|(sel, _)| sel == "other"));
                if let Some((_, body)) = chosen {
                    for chunk in render(body, lang, args, Some(shown))? {
                        match chunk {
                            Chunk::Text(t) => push_text(&mut out, &t),
                            tag => out.push(tag),
                        }
                    }
                }
            }
            Node::Select { arg, cases } => {
                let value = match args.get(arg) {
                    Some(Arg::Str(s)) => s.clone(),
                    Some(Arg::Num(n)) => number_text(*n),
                    None => return Err(FormatError::MissingArg(arg.clone())),
                };
                let chosen = cases
                    .iter()
                    .find(|(sel, _)| *sel == value)
                    .or_else(|| cases.iter().find(|(sel, _)| sel == "other"));
                if let Some((_, body)) = chosen {
                    for chunk in render(body, lang, args, count)? {
                        match chunk {
                            Chunk::Text(t) => push_text(&mut out, &t),
                            tag => out.push(tag),
                        }
                    }
                }
            }
            Node::Tag { name, children } => out.push(Chunk::Tag {
                name: name.clone(),
                children: render(children, lang, args, count)?,
            }),
        }
    }
    Ok(out)
}

impl Parser<'_> {
    fn error(&self, message: &str) -> MessageError {
        MessageError {
            at: self.pos,
            message: message.to_owned(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn skip_space(&mut self) {
        while let Some(c) = self.peek().filter(|c| c.is_whitespace()) {
            self.pos += c.len_utf8();
        }
    }

    /// Parses nodes until a `}` that closes the caller (not consumed), or `</name>` for a tag, or
    /// the end of the text. `in_plural` turns `#` into [`Node::Pound`].
    fn nodes(&mut self, depth: usize, in_plural: bool) -> Result<Vec<Node>, MessageError> {
        if depth > MAX_DEPTH {
            return Err(self.error("the message is nested too deeply"));
        }
        let mut nodes = Vec::new();
        let mut text = String::new();
        let flush = |text: &mut String, nodes: &mut Vec<Node>| {
            if !text.is_empty() {
                nodes.push(Node::Text(std::mem::take(text)));
            }
        };
        while let Some(c) = self.peek() {
            match c {
                '}' => break,
                '{' => {
                    flush(&mut text, &mut nodes);
                    nodes.push(self.argument(depth)?);
                }
                '<' => {
                    if self.src[self.pos..].starts_with("</") {
                        break;
                    }
                    flush(&mut text, &mut nodes);
                    nodes.push(self.tag(depth, in_plural)?);
                }
                '#' if in_plural => {
                    flush(&mut text, &mut nodes);
                    self.pos += 1;
                    nodes.push(Node::Pound);
                }
                '\'' => {
                    self.pos += 1;
                    if self.eat('\'') {
                        text.push('\'');
                    } else if matches!(self.peek(), Some('{' | '}' | '<' | '>' | '#')) {
                        // Quoted text runs to the next single apostrophe.
                        loop {
                            match self.peek() {
                                None => return Err(self.error("a quote is not closed")),
                                Some('\'') => {
                                    self.pos += 1;
                                    if self.eat('\'') {
                                        text.push('\'');
                                    } else {
                                        break;
                                    }
                                }
                                Some(ch) => {
                                    text.push(ch);
                                    self.pos += ch.len_utf8();
                                }
                            }
                        }
                    } else {
                        text.push('\'');
                    }
                }
                _ => {
                    text.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
        flush(&mut text, &mut nodes);
        Ok(nodes)
    }

    fn name(&mut self) -> Result<String, MessageError> {
        self.skip_space();
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            self.pos += 1;
        }
        if start == self.pos {
            return Err(self.error("a name is expected"));
        }
        Ok(self.src[start..self.pos].to_owned())
    }

    fn argument(&mut self, depth: usize) -> Result<Node, MessageError> {
        self.pos += 1; // `{`
        let arg = self.name()?;
        self.skip_space();
        if self.eat('}') {
            return Ok(Node::Arg(arg));
        }
        if !self.eat(',') {
            return Err(self.error("expected `,` or `}` after the argument name"));
        }
        let kind = self.name()?;
        self.skip_space();
        if !self.eat(',') {
            return Err(self.error("expected `,` after the argument type"));
        }
        match kind.as_str() {
            "plural" => self.choices(depth, arg, true),
            "select" => self.choices(depth, arg, false),
            other => Err(self.error(&format!("unknown argument type `{other}`"))),
        }
    }

    fn choices(&mut self, depth: usize, arg: String, plural: bool) -> Result<Node, MessageError> {
        let mut offset = 0.0;
        let mut cases: Vec<(String, Vec<Node>)> = Vec::new();
        loop {
            self.skip_space();
            if self.eat('}') {
                break;
            }
            let selector = if self.eat('=') {
                let start = self.pos;
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.pos += 1;
                }
                if start == self.pos {
                    return Err(self.error("`=` needs a number"));
                }
                format!("={}", &self.src[start..self.pos])
            } else {
                let name = self.name()?;
                if plural && name == "offset" {
                    if !self.eat(':') {
                        return Err(self.error("`offset` needs `:N`"));
                    }
                    let start = self.pos;
                    while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                        self.pos += 1;
                    }
                    offset = self.src[start..self.pos]
                        .parse()
                        .map_err(|_| self.error("`offset` needs a number"))?;
                    continue;
                }
                if plural && Category::parse(&name).is_none() {
                    return Err(self.error(&format!("`{name}` is not a plural category")));
                }
                name
            };
            if cases.iter().any(|(s, _)| *s == selector) {
                return Err(self.error(&format!("case `{selector}` is repeated")));
            }
            self.skip_space();
            if !self.eat('{') {
                return Err(self.error("a case body starts with `{`"));
            }
            let body = self.nodes(depth + 1, plural)?;
            if !self.eat('}') {
                return Err(self.error("a case body is not closed"));
            }
            cases.push((selector, body));
        }
        if !cases.iter().any(|(s, _)| s == "other") {
            return Err(self.error("the `other` case is required"));
        }
        Ok(if plural {
            Node::Plural { arg, offset, cases }
        } else {
            Node::Select { arg, cases }
        })
    }

    fn tag(&mut self, depth: usize, in_plural: bool) -> Result<Node, MessageError> {
        self.pos += 1; // `<`
        let name = self.name()?;
        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return Err(self.error("tag names are lower-case letters and digits"));
        }
        if self.eat('/') {
            if !self.eat('>') {
                return Err(self.error("expected `>`"));
            }
            return Ok(Node::Tag {
                name,
                children: Vec::new(),
            });
        }
        if !self.eat('>') {
            return Err(self.error("tags take no attributes"));
        }
        let children = self.nodes(depth + 1, in_plural)?;
        let closing = format!("</{name}>");
        if !self.src[self.pos..].starts_with(&closing) {
            return Err(self.error(&format!("`<{name}>` is not closed")));
        }
        self.pos += closing.len();
        Ok(Node::Tag { name, children })
    }
}
