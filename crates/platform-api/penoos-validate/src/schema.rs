//! Object schemas. A schema is itself a rule, so schemas nest.

use crate::errors::ValidationErrors;
use crate::rule::{Issue, Rule};
use penoos_json::{Segment, Value};

struct Member {
    name: String,
    rule: Box<dyn Rule>,
    required: bool,
}

/// A schema for a JSON object. It checks every member and collects all problems.
#[derive(Default)]
pub struct Schema {
    members: Vec<Member>,
}

impl Schema {
    /// Creates an empty schema.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a member that must be present and not `null`.
    #[must_use]
    pub fn required(self, name: &str, rule: impl Rule + 'static) -> Self {
        self.member(name, rule, true)
    }

    /// Adds a member that may be absent or `null`. When it has a value, the rule applies.
    #[must_use]
    pub fn optional(self, name: &str, rule: impl Rule + 'static) -> Self {
        self.member(name, rule, false)
    }

    fn member(mut self, name: &str, rule: impl Rule + 'static, required: bool) -> Self {
        self.members.push(Member {
            name: name.to_owned(),
            rule: Box::new(rule),
            required,
        });
        self
    }

    /// Validates `input`. Returns every problem, not only the first one.
    pub fn validate(&self, input: &Value) -> Result<(), ValidationErrors> {
        let issues = self.check(input);
        if issues.is_empty() {
            Ok(())
        } else {
            Err(ValidationErrors::from_issues(issues))
        }
    }
}

impl Rule for Schema {
    fn check(&self, value: &Value) -> Vec<Issue> {
        if value.as_object().is_none() {
            return vec![Issue::new(
                "VAL-TYPE",
                "type_rule",
                "validation.expected_object",
            )];
        }
        let mut issues = Vec::new();
        for member in &self.members {
            let segment = Segment::Field(member.name.clone());
            match value.get(&member.name) {
                None | Some(Value::Null) if member.required => issues.push(
                    Issue::new("VAL-REQUIRED", "required_rule", "validation.required")
                        .prefixed(segment),
                ),
                None | Some(Value::Null) => {}
                Some(child) => issues.extend(
                    member
                        .rule
                        .check(child)
                        .into_iter()
                        .map(|issue| issue.prefixed(segment.clone())),
                ),
            }
        }
        issues
    }
}
