//! Rules and the issues they report.

use penoos_ui_json::{Decode, Segment, Value};
use std::fmt;
use std::ops::RangeInclusive;

/// One problem found by a rule, addressed by a path relative to the checked value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    path: Vec<Segment>,
    /// Stable identifier for logs and telemetry, for example `VAL-REQUIRED`.
    pub code: &'static str,
    /// The rule family that failed, for example `required_rule`.
    pub kind: &'static str,
    /// An i18n message key.
    pub message: &'static str,
}

impl Issue {
    /// Creates an issue for the value being checked.
    pub fn new(code: &'static str, kind: &'static str, message: &'static str) -> Self {
        Self {
            path: Vec::new(),
            code,
            kind,
            message,
        }
    }

    /// The path from the checked value to the failing value.
    pub fn path(&self) -> &[Segment] {
        &self.path
    }

    pub(crate) fn prefixed(mut self, segment: Segment) -> Self {
        self.path.insert(0, segment);
        self
    }
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.code)
    }
}

/// The kind of value a rule checks. A form builder uses it to choose a control. `Other` covers
/// rules that have no matching control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleKind {
    /// Text, checked by [`string`].
    Text,
    /// A whole number, checked by [`integer`].
    Number,
    /// A boolean, checked by [`boolean`].
    Bool,
    /// Any other rule: arrays, custom checks, and nested schemas.
    Other,
}

/// A check on a JSON value. Implement this trait for custom rules.
pub trait Rule {
    /// Returns every problem with `value`. An empty list means the value passes.
    fn check(&self, value: &Value) -> Vec<Issue>;

    /// The kind of value this rule checks. Custom rules keep the default, `Other`.
    fn kind(&self) -> RuleKind {
        RuleKind::Other
    }
}

fn type_issue(expected: &'static str) -> Issue {
    Issue::new("VAL-TYPE", "type_rule", expected)
}

/// Rule for strings. Lengths count Unicode scalar values.
#[derive(Debug, Default, Clone, Copy)]
pub struct StringRule {
    min: Option<usize>,
    max: Option<usize>,
    email: bool,
}

impl StringRule {
    /// Requires at least `min` characters.
    #[must_use]
    pub fn min_len(mut self, min: usize) -> Self {
        self.min = Some(min);
        self
    }

    /// Allows at most `max` characters.
    #[must_use]
    pub fn max_len(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Requires a plausible email address. The check is a shape check, not a delivery check.
    #[must_use]
    pub fn email(mut self) -> Self {
        self.email = true;
        self
    }
}

impl Rule for StringRule {
    fn kind(&self) -> RuleKind {
        RuleKind::Text
    }

    fn check(&self, value: &Value) -> Vec<Issue> {
        let Some(text) = value.as_str() else {
            return vec![type_issue("validation.expected_string")];
        };
        let mut issues = Vec::new();
        let length = text.chars().count();
        if self.min.is_some_and(|min| length < min) {
            issues.push(Issue::new(
                "VAL-MIN-LENGTH",
                "length_rule",
                "validation.min_length",
            ));
        }
        if self.max.is_some_and(|max| length > max) {
            issues.push(Issue::new(
                "VAL-MAX-LENGTH",
                "length_rule",
                "validation.max_length",
            ));
        }
        if self.email && !is_email(text) {
            issues.push(Issue::new("VAL-EMAIL", "email_rule", "validation.email"));
        }
        issues
    }
}

/// Shape check: one `@`, a non-empty local part, a dotted domain with non-empty labels, and no whitespace.
fn is_email(text: &str) -> bool {
    if text.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    if local.is_empty() || domain.contains('@') {
        return false;
    }
    let labels: Vec<&str> = domain.split('.').collect();
    labels.len() >= 2 && labels.iter().all(|label| !label.is_empty())
}

/// Rule for safe integers (see `penoos_ui_json::Decode for i64`).
#[derive(Debug, Default, Clone)]
pub struct IntegerRule {
    range: Option<RangeInclusive<i64>>,
}

impl IntegerRule {
    /// Requires the value to fall inside `range`.
    #[must_use]
    pub fn range(mut self, range: RangeInclusive<i64>) -> Self {
        self.range = Some(range);
        self
    }
}

impl Rule for IntegerRule {
    fn kind(&self) -> RuleKind {
        RuleKind::Number
    }

    fn check(&self, value: &Value) -> Vec<Issue> {
        let Ok(number) = i64::decode(value) else {
            return vec![type_issue("validation.expected_integer")];
        };
        match &self.range {
            Some(range) if !range.contains(&number) => {
                vec![Issue::new("VAL-RANGE", "range_rule", "validation.range")]
            }
            _ => Vec::new(),
        }
    }
}

/// Rule for booleans.
#[derive(Debug, Default, Clone, Copy)]
pub struct BooleanRule;

impl Rule for BooleanRule {
    fn kind(&self) -> RuleKind {
        RuleKind::Bool
    }

    fn check(&self, value: &Value) -> Vec<Issue> {
        if value.as_bool().is_some() {
            Vec::new()
        } else {
            vec![type_issue("validation.expected_boolean")]
        }
    }
}

/// Rule for arrays. Each element is checked with the item rule. Issues are addressed by index.
pub struct ArrayRule {
    items: Box<dyn Rule>,
}

impl Rule for ArrayRule {
    fn check(&self, value: &Value) -> Vec<Issue> {
        let Some(items) = value.as_array() else {
            return vec![type_issue("validation.expected_array")];
        };
        items
            .iter()
            .enumerate()
            .flat_map(|(index, item)| {
                self.items
                    .check(item)
                    .into_iter()
                    .map(move |issue| issue.prefixed(Segment::Index(index)))
            })
            .collect()
    }
}

/// A rule defined by a predicate, with its own code and message.
pub struct CustomRule {
    code: &'static str,
    kind: &'static str,
    message: &'static str,
    predicate: Box<dyn Fn(&Value) -> bool>,
}

impl Rule for CustomRule {
    fn check(&self, value: &Value) -> Vec<Issue> {
        if (self.predicate)(value) {
            Vec::new()
        } else {
            vec![Issue::new(self.code, self.kind, self.message)]
        }
    }
}

/// Starts a string rule.
pub fn string() -> StringRule {
    StringRule::default()
}

/// Starts an integer rule.
pub fn integer() -> IntegerRule {
    IntegerRule::default()
}

/// Starts a boolean rule.
pub fn boolean() -> BooleanRule {
    BooleanRule
}

/// Starts an array rule where every element must pass `items`.
pub fn array(items: impl Rule + 'static) -> ArrayRule {
    ArrayRule {
        items: Box::new(items),
    }
}

/// Builds a rule from a predicate. `code`, `kind`, and `message` are reported when it returns `false`.
pub fn custom(
    code: &'static str,
    kind: &'static str,
    message: &'static str,
    predicate: impl Fn(&Value) -> bool + 'static,
) -> CustomRule {
    CustomRule {
        code,
        kind,
        message,
        predicate: Box::new(predicate),
    }
}
