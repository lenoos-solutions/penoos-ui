//! Route patterns: static text, typed parameters, segment globs, and a trailing rest.
//!
//! | Segment          | Matches                    | Captured as |
//! |------------------|----------------------------|-------------|
//! | `users`          | exactly that text          | nothing     |
//! | `:id` / `:id<u64>` | one segment (typed or not) | `id`        |
//! | `*.pdf`, `file-?`, `[ab]`, `{a,b}` | one segment with glob characters | nothing |
//! | `**`, `*`, `*name` (last only) | zero or more segments | `rest` or `name` |
//!
//! When several patterns match one URL, the most specific wins, per segment from the left:
//! static, then typed parameter, parameter, glob, rest. Matching is case-sensitive.

use std::fmt;

/// The type a `:name<type>` parameter must parse as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamType {
    /// Any text. The default.
    Str,
    /// `u64`.
    U64,
    /// `i64`.
    I64,
    /// `u32`.
    U32,
    /// `i32`.
    I32,
    /// `f64`, finite values only.
    F64,
    /// `true` or `false`.
    Bool,
}

impl ParamType {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "str" => Self::Str,
            "u64" => Self::U64,
            "i64" => Self::I64,
            "u32" => Self::U32,
            "i32" => Self::I32,
            "f64" => Self::F64,
            "bool" => Self::Bool,
            _ => return None,
        })
    }

    /// The name used in patterns and error messages.
    pub fn name(self) -> &'static str {
        match self {
            Self::Str => "str",
            Self::U64 => "u64",
            Self::I64 => "i64",
            Self::U32 => "u32",
            Self::I32 => "i32",
            Self::F64 => "f64",
            Self::Bool => "bool",
        }
    }

    /// Returns true when `value` parses as this type.
    pub fn accepts(self, value: &str) -> bool {
        match self {
            Self::Str => true,
            Self::U64 => value.parse::<u64>().is_ok(),
            Self::I64 => value.parse::<i64>().is_ok(),
            Self::U32 => value.parse::<u32>().is_ok(),
            Self::I32 => value.parse::<i32>().is_ok(),
            Self::F64 => value.parse::<f64>().is_ok_and(f64::is_finite),
            Self::Bool => matches!(value, "true" | "false"),
        }
    }
}

/// An error in a pattern string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternError {
    /// The pattern that was rejected.
    pub pattern: String,
    /// What is wrong with it.
    pub reason: String,
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid route pattern `{}`: {}",
            self.pattern, self.reason
        )
    }
}

impl std::error::Error for PatternError {}

/// The captured parameters of a match, in pattern order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params {
    values: Vec<(String, String)>,
}

impl Params {
    /// Returns the raw text of a parameter.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// Parses a parameter as `T`. `None` when it is missing or does not parse.
    pub fn parse<T: std::str::FromStr>(&self, name: &str) -> Option<T> {
        self.get(name)?.parse().ok()
    }

    /// Iterates over every name and value in pattern order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.values.iter().map(|(n, v)| (n.as_str(), v.as_str()))
    }

    fn push(&mut self, name: &str, value: String) {
        self.values.push((name.to_owned(), value));
    }
}

/// A typed parameter that did not parse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamError {
    /// The parameter name.
    pub name: String,
    /// The type the pattern declared.
    pub expected: ParamType,
    /// The text that was found.
    pub found: String,
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "parameter `{}` must be {}, found `{}`",
            self.name,
            self.expected.name(),
            self.found
        )
    }
}

impl std::error::Error for ParamError {}

/// The outcome of matching a path against one pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Matched {
    /// The shape matches and every typed parameter parsed.
    Yes(Params),
    /// The shape matches, but a typed parameter did not parse.
    BadParam(ParamError),
    /// The path does not fit the pattern.
    No,
}

#[derive(Clone, Debug)]
enum Segment {
    Static(String),
    Param {
        name: String,
        ty: ParamType,
        typed: bool,
    },
    Glob(Glob),
    Rest(String),
}

/// A compiled route pattern.
#[derive(Clone, Debug)]
pub struct Pattern {
    source: String,
    segments: Vec<Segment>,
}

impl Pattern {
    /// Compiles a pattern such as `/users/:id<u64>` or `/docs/**`.
    ///
    /// # Errors
    ///
    /// Returns a [`PatternError`] for a bad parameter name or type, a glob that does not
    /// compile, or a rest segment that is not last.
    pub fn parse(source: &str) -> Result<Self, PatternError> {
        let fail = |reason: &str| PatternError {
            pattern: source.to_owned(),
            reason: reason.to_owned(),
        };
        let parts: Vec<&str> = source.split('/').filter(|s| !s.is_empty()).collect();
        let mut segments = Vec::with_capacity(parts.len());
        let mut names: Vec<String> = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            let last = i + 1 == parts.len();
            let segment = if let Some(spec) = part.strip_prefix(':') {
                let (name, ty, typed) = match spec.split_once('<') {
                    Some((name, rest)) => {
                        let ty_name = rest
                            .strip_suffix('>')
                            .ok_or_else(|| fail("a parameter type must end with `>`"))?;
                        let ty = ParamType::parse(ty_name)
                            .ok_or_else(|| fail(&format!("unknown parameter type `{ty_name}`")))?;
                        (name, ty, true)
                    }
                    None => (spec, ParamType::Str, false),
                };
                check_name(name).map_err(|r| fail(&r))?;
                Segment::Param {
                    name: name.to_owned(),
                    ty,
                    typed,
                }
            } else if *part == "**" || (*part == "*" && last) {
                Segment::Rest("rest".to_owned())
            } else if let Some(name) = part.strip_prefix('*').filter(|n| is_name(n)) {
                Segment::Rest(name.to_owned())
            } else if part.contains(['*', '?', '[', '{']) {
                Segment::Glob(Glob::parse(part).map_err(|r| fail(&r))?)
            } else {
                Segment::Static((*part).to_owned())
            };
            if matches!(segment, Segment::Rest(_)) && !last {
                return Err(fail("`**` may appear only at the end of a pattern"));
            }
            let captured = match &segment {
                Segment::Param { name, .. } | Segment::Rest(name) => Some(name),
                _ => None,
            };
            if let Some(name) = captured {
                if names.contains(name) {
                    return Err(fail(&format!("parameter `{name}` is used twice")));
                }
                names.push(name.clone());
            }
            segments.push(segment);
        }
        Ok(Self {
            source: source.to_owned(),
            segments,
        })
    }

    /// Returns true when the pattern has only static segments, so it matches exactly one path.
    pub fn is_static(&self) -> bool {
        self.segments
            .iter()
            .all(|s| matches!(s, Segment::Static(_)))
    }

    /// The pattern text as it was written.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Matches decoded path segments against this pattern.
    pub fn matches(&self, path: &[String]) -> Matched {
        let mut params = Params::default();
        let mut bad = None;
        for (i, segment) in self.segments.iter().enumerate() {
            match segment {
                Segment::Rest(name) => {
                    let rest = path.get(i..).unwrap_or(&[]);
                    params.push(name, rest.join("/"));
                    return finish(params, bad);
                }
                _ if i >= path.len() => return Matched::No,
                Segment::Static(text) if *text == path[i] => {}
                Segment::Glob(glob) if glob.is_match(&path[i]) => {}
                Segment::Param { name, ty, .. } => {
                    if !ty.accepts(&path[i]) && bad.is_none() {
                        bad = Some(ParamError {
                            name: name.clone(),
                            expected: *ty,
                            found: path[i].clone(),
                        });
                    }
                    params.push(name, path[i].clone());
                }
                _ => return Matched::No,
            }
        }
        if path.len() == self.segments.len() {
            finish(params, bad)
        } else {
            Matched::No
        }
    }

    /// The specificity of each segment, higher is more specific. Used to order matches.
    pub(crate) fn ranks(&self) -> Vec<u8> {
        self.segments
            .iter()
            .map(|segment| match segment {
                Segment::Static(_) => 4,
                Segment::Param { typed: true, .. } => 3,
                Segment::Param { .. } => 2,
                Segment::Glob(_) => 1,
                Segment::Rest(_) => 0,
            })
            .collect()
    }

    /// A string that is equal for two patterns that match the same URL shape. Parameter names
    /// are ignored. Two routes with the same shape would be ambiguous.
    pub(crate) fn shape(&self) -> String {
        self.segments
            .iter()
            .map(|segment| match segment {
                Segment::Static(text) => format!("s:{text}"),
                Segment::Param { ty, typed, .. } => format!("p:{}:{typed}", ty.name()),
                Segment::Glob(glob) => format!("g:{}", glob.source),
                Segment::Rest(_) => "**".to_owned(),
            })
            .collect::<Vec<_>>()
            .join("/")
    }

    /// Builds a path from named values. `lookup` returns the text for a parameter name.
    pub(crate) fn build(
        &self,
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Result<String, BuildError> {
        let mut out = String::new();
        for segment in &self.segments {
            out.push('/');
            match segment {
                Segment::Static(text) => out.push_str(&crate::url::encode(text)),
                Segment::Param { name, ty, .. } => {
                    let value = lookup(name).ok_or_else(|| BuildError::Missing(name.clone()))?;
                    if !ty.accepts(&value) {
                        return Err(BuildError::Invalid(ParamError {
                            name: name.clone(),
                            expected: *ty,
                            found: value,
                        }));
                    }
                    out.push_str(&crate::url::encode(&value));
                }
                Segment::Rest(name) => {
                    let value = lookup(name).unwrap_or_default();
                    let encoded: Vec<String> = value
                        .split('/')
                        .filter(|s| !s.is_empty())
                        .map(crate::url::encode)
                        .collect();
                    out.push_str(&encoded.join("/"));
                }
                Segment::Glob(_) => return Err(BuildError::Glob(self.source.clone())),
            }
        }
        let trimmed = out.trim_end_matches('/');
        Ok(if trimmed.is_empty() {
            "/".to_owned()
        } else {
            trimmed.to_owned()
        })
    }
}

/// Why a URL could not be built from a pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// A parameter has no value.
    Missing(String),
    /// A typed parameter value does not parse.
    Invalid(ParamError),
    /// The pattern has a glob segment, which cannot be filled in.
    Glob(String),
}

fn finish(params: Params, bad: Option<ParamError>) -> Matched {
    match bad {
        Some(error) => Matched::BadParam(error),
        None => Matched::Yes(params),
    }
}

fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn check_name(name: &str) -> Result<(), String> {
    if is_name(name) {
        Ok(())
    } else {
        Err(format!("`{name}` is not a valid parameter name"))
    }
}

/// A glob over one segment: `*`, `?`, `[abc]`, `[a-z]`, `[!abc]`, and `{a,b}`.
#[derive(Clone, Debug)]
struct Glob {
    source: String,
    /// One token list per `{a,b}` alternative.
    alternatives: Vec<Vec<Token>>,
}

#[derive(Clone, Debug)]
enum Token {
    Char(char),
    Any,
    One,
    Class {
        negated: bool,
        ranges: Vec<(char, char)>,
    },
}

impl Glob {
    fn parse(source: &str) -> Result<Self, String> {
        let mut alternatives = Vec::new();
        for text in expand_braces(source)? {
            alternatives.push(tokenize(&text)?);
        }
        Ok(Self {
            source: source.to_owned(),
            alternatives,
        })
    }

    fn is_match(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        self.alternatives
            .iter()
            .any(|tokens| match_tokens(tokens, &chars))
    }
}

/// Expands one level of `{a,b}` into plain alternatives.
fn expand_braces(source: &str) -> Result<Vec<String>, String> {
    let Some(open) = source.find('{') else {
        return Ok(vec![source.to_owned()]);
    };
    let close = source[open..]
        .find('}')
        .map(|i| open + i)
        .ok_or("a `{` has no closing `}`")?;
    let inner = &source[open + 1..close];
    if inner.contains('{') {
        return Err("nested `{}` groups are not supported".to_owned());
    }
    let (head, tail) = (&source[..open], &source[close + 1..]);
    let mut out = Vec::new();
    for option in inner.split(',') {
        out.extend(expand_braces(&format!("{head}{option}{tail}"))?);
    }
    Ok(out)
}

fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '*' => tokens.push(Token::Any),
            '?' => tokens.push(Token::One),
            '[' => {
                let end = chars[i + 1..]
                    .iter()
                    .position(|c| *c == ']')
                    .map(|p| i + 1 + p)
                    .ok_or("a `[` has no closing `]`")?;
                let mut body = &chars[i + 1..end];
                let negated = matches!(body.first(), Some('!' | '^'));
                if negated {
                    body = &body[1..];
                }
                if body.is_empty() {
                    return Err("an empty `[]` class".to_owned());
                }
                let mut ranges = Vec::new();
                let mut k = 0;
                while k < body.len() {
                    if k + 2 < body.len() && body[k + 1] == '-' {
                        ranges.push((body[k], body[k + 2]));
                        k += 3;
                    } else {
                        ranges.push((body[k], body[k]));
                        k += 1;
                    }
                }
                tokens.push(Token::Class { negated, ranges });
                i = end;
            }
            c => tokens.push(Token::Char(c)),
        }
        i += 1;
    }
    Ok(tokens)
}

/// Matches with backtracking only on `*`, so the work is bounded by the text length squared.
fn match_tokens(tokens: &[Token], text: &[char]) -> bool {
    let (mut t, mut s) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while s < text.len() {
        match tokens.get(t) {
            Some(Token::Any) => {
                star = Some((t, s));
                t += 1;
            }
            Some(token) if token_matches(token, text[s]) => {
                t += 1;
                s += 1;
            }
            _ => match star {
                Some((star_t, star_s)) => {
                    t = star_t + 1;
                    s = star_s + 1;
                    star = Some((star_t, star_s + 1));
                }
                None => return false,
            },
        }
    }
    tokens[t..].iter().all(|token| matches!(token, Token::Any))
}

fn token_matches(token: &Token, c: char) -> bool {
    match token {
        Token::Char(expected) => *expected == c,
        Token::One => true,
        Token::Any => false,
        Token::Class { negated, ranges } => {
            ranges.iter().any(|(lo, hi)| (*lo..=*hi).contains(&c)) != *negated
        }
    }
}
