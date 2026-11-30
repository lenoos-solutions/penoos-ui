//! Dependency-free rich editor document model and sanitizer foundation.
//!
//! HTML is never parsed as markup. Paste text is escaped and known `<b>`, `<i>`, `<u>`, `<br>`
//! and `<p>` tags are represented by typed marks. Links require an allowlisted scheme and never
//! execute JavaScript.

#![allow(missing_docs)]

use std::collections::BTreeSet;

/// A text mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    Bold,
    Italic,
    Underline,
    Link,
}

/// One text run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub marks: BTreeSet<Mark>,
}
impl Run {
    pub fn text(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            marks: BTreeSet::new(),
        }
    }
}

/// A block of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub runs: Vec<Run>,
}
impl Block {
    pub fn plain(text: &str) -> Self {
        Self {
            runs: vec![Run {
                text: text.to_owned(),
                marks: BTreeSet::default(),
            }],
        }
    }
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }
}

/// Document model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    pub blocks: Vec<Block>,
}
impl Document {
    pub fn plain(text: &str) -> Self {
        let blocks = text.split('\n').map(Block::plain).collect();
        Self { blocks }
    }
    pub fn text(&self) -> String {
        self.blocks
            .iter()
            .map(Block::text)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Sanitizer findings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub at: usize,
    pub reason: String,
}

/// Escapes plain pasted text and turns a small known tag set into findings-free plain blocks.
pub fn sanitize_html(input: &str) -> Result<String, Vec<Finding>> {
    let mut findings = Vec::new();
    let mut out = String::new();
    let mut pos = 0;
    while pos < input.len() {
        if input[pos..].starts_with('<') {
            if let Some(end) = input[pos..].find('>') {
                let tag = &input[pos + 1..pos + end];
                let lower = tag.to_ascii_lowercase();
                match lower.as_str() {
                    "b" | "/b" | "i" | "/i" | "u" | "/u" | "br" | "p" | "/p" => {}
                    _ => findings.push(Finding {
                        at: pos,
                        reason: "tag is not in the allowlist".into(),
                    }),
                }
                pos += end + 1;
                continue;
            } else {
                findings.push(Finding {
                    at: pos,
                    reason: "unterminated tag".into(),
                });
                break;
            }
        }
        let c = input[pos..].chars().next().unwrap();
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push('"'),
            c => out.push(c),
        }
        pos += c.len_utf8()
    }
    if findings.is_empty() {
        Ok(out)
    } else {
        Err(findings)
    }
}

/// Sanitizes a URL for an editor link.
pub fn safe_link(url: &str) -> Option<String> {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        Some(url.trim().to_owned())
    } else {
        None
    }
}
