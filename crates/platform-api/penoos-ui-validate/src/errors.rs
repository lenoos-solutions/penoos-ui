//! Field errors and the nested error tree that mirrors the validated data.

use crate::rule::Issue;
use penoos_ui_json::{Segment, Value};

/// A single problem at one place in the data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    /// Stable identifier for logs and telemetry.
    pub code: &'static str,
    /// The rule family that failed.
    pub kind: &'static str,
    /// The nearest object member name, or an empty string for array elements at the root.
    pub field: String,
    /// An i18n message key.
    pub message: &'static str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ErrorNode {
    errors: Vec<FieldError>,
    children: Vec<(Segment, ErrorNode)>,
}

impl ErrorNode {
    fn child_mut(&mut self, segment: &Segment) -> &mut ErrorNode {
        let index = match self.children.iter().position(|(s, _)| s == segment) {
            Some(index) => index,
            None => {
                self.children.push((segment.clone(), ErrorNode::default()));
                self.children.len() - 1
            }
        };
        &mut self.children[index].1
    }

    fn find(&self, path: &[Segment]) -> Option<&ErrorNode> {
        match path.split_first() {
            None => Some(self),
            Some((head, rest)) => self
                .children
                .iter()
                .find(|(s, _)| s == head)
                .and_then(|(_, node)| node.find(rest)),
        }
    }

    /// Renders the tree in the shape from doc 07 §9.2. Arrays become arrays with `null` gaps.
    fn to_value(&self) -> Value {
        let indexed: Vec<(usize, &ErrorNode)> = self
            .children
            .iter()
            .filter_map(|(segment, node)| match segment {
                Segment::Index(i) => Some((*i, node)),
                Segment::Field(_) => None,
            })
            .collect();
        if !indexed.is_empty() {
            let len = indexed.iter().map(|(i, _)| i + 1).max().unwrap_or(0);
            return Value::Array(
                (0..len)
                    .map(|i| {
                        indexed
                            .iter()
                            .find(|(j, _)| *j == i)
                            .map_or(Value::Null, |(_, node)| node.to_value())
                    })
                    .collect(),
            );
        }
        let mut members = Vec::new();
        if !self.errors.is_empty() {
            let errors = self.errors.iter().map(error_value).collect();
            members.push(("errors".to_owned(), Value::Array(errors)));
        }
        for (segment, node) in &self.children {
            if let Segment::Field(name) = segment {
                members.push((name.clone(), node.to_value()));
            }
        }
        Value::Object(members)
    }
}

fn error_value(error: &FieldError) -> Value {
    Value::object([
        ("code", Value::String(error.code.to_owned())),
        ("type", Value::String(error.kind.to_owned())),
        ("field", Value::String(error.field.clone())),
        ("message", Value::String(error.message.to_owned())),
    ])
}

/// All problems found by one validation run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationErrors {
    root: ErrorNode,
    count: usize,
}

impl ValidationErrors {
    pub(crate) fn from_issues(issues: Vec<Issue>) -> Self {
        let count = issues.len();
        let mut root = ErrorNode::default();
        for issue in issues {
            let field = issue
                .path()
                .iter()
                .rev()
                .find_map(|segment| match segment {
                    Segment::Field(name) => Some(name.clone()),
                    Segment::Index(_) => None,
                })
                .unwrap_or_default();
            let mut node = &mut root;
            for segment in issue.path() {
                node = node.child_mut(segment);
            }
            node.errors.push(FieldError {
                code: issue.code,
                kind: issue.kind,
                field,
                message: issue.message,
            });
        }
        Self { root, count }
    }

    /// The number of problems.
    pub fn len(&self) -> usize {
        self.count
    }

    /// Returns `true` if there are no problems. A validation result with errors never reports empty.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// The errors at `path`, or an empty slice if the path has none.
    pub fn at(&self, path: &[Segment]) -> &[FieldError] {
        self.root
            .find(path)
            .map_or(&[], |node| node.errors.as_slice())
    }

    /// Renders the error tree as a JSON value that mirrors the validated data.
    pub fn to_value(&self) -> Value {
        self.root.to_value()
    }
}
