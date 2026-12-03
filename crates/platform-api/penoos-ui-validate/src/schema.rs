//! Object schemas. A schema is itself a rule, so schemas nest.

use crate::errors::ValidationErrors;
use crate::rule::{Issue, Rule, RuleKind};
use penoos_ui_json::{Segment, Value};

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

    /// Describes each member in order: its name, the kind of value its rule checks, and whether
    /// it is required. A form builder uses this to create one control per member.
    pub fn fields(&self) -> Vec<FieldSpec> {
        self.members
            .iter()
            .map(|member| FieldSpec {
                name: member.name.clone(),
                kind: member.rule.kind(),
                required: member.required,
            })
            .collect()
    }
}

/// One member of a [`Schema`], as [`Schema::fields`] reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldSpec {
    /// The member's name in the object.
    pub name: String,
    /// The kind of value the member's rule checks.
    pub kind: RuleKind,
    /// Whether the member must be present and not `null`.
    pub required: bool,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boolean, integer, string};

    #[test]
    fn fields_report_each_member_with_its_kind_and_requiredness() {
        let schema = Schema::new()
            .required("name", string())
            .optional("age", integer())
            .required("news", boolean());
        let fields = schema.fields();
        assert_eq!(
            fields,
            vec![
                FieldSpec {
                    name: "name".into(),
                    kind: RuleKind::Text,
                    required: true,
                },
                FieldSpec {
                    name: "age".into(),
                    kind: RuleKind::Number,
                    required: false,
                },
                FieldSpec {
                    name: "news".into(),
                    kind: RuleKind::Bool,
                    required: true,
                },
            ]
        );
    }

    #[test]
    fn custom_rules_and_nested_schemas_are_other_kinds() {
        let schema = Schema::new().optional("inner", Schema::new()).required(
            "custom",
            crate::custom("VAL-X", "custom_rule", "validation.x", |_| true),
        );
        let kinds: Vec<RuleKind> = schema.fields().iter().map(|f| f.kind).collect();
        assert_eq!(kinds, vec![RuleKind::Other, RuleKind::Other]);
    }
}
