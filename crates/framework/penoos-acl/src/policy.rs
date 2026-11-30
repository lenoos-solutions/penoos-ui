//! The rule engine: a thread-safe policy that decides actions for a subject.
//!
//! The policy has no I/O and no reactive state, so the same rules run in the browser and in a
//! server function. Evaluation follows doc 22 §6.4:
//!
//! 1. Every rule for the action runs. Rules are cheap, so a `Deny` can override an `Allow`.
//! 2. Any `Deny` denies. Otherwise any `Allow` allows.
//! 3. When every rule is `Undecided`, or there is no rule, the action is **denied**
//!    (deny by default, OWASP A01).
//!
//! A rule that panics counts as `Deny`, so a bug in a rule can never open access.

use std::any::Any;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

/// Who is asking. The app supplies it from its session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Subject {
    /// The subject id. Empty for an anonymous subject.
    pub id: String,
    /// Roles such as `admin` or `editor`.
    pub roles: Vec<String>,
    /// Permissions such as `post.read`.
    pub permissions: Vec<String>,
    /// Typed-by-convention attributes such as `team = "core"`.
    pub attributes: BTreeMap<String, String>,
}

impl Subject {
    /// A subject with an id and nothing else.
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            ..Self::default()
        }
    }

    /// The subject used when nobody is signed in.
    pub fn anonymous() -> Self {
        Self::default()
    }

    /// Adds a role.
    #[must_use]
    pub fn role(mut self, role: &str) -> Self {
        self.roles.push(role.to_owned());
        self
    }

    /// Adds a permission.
    #[must_use]
    pub fn permission(mut self, permission: &str) -> Self {
        self.permissions.push(permission.to_owned());
        self
    }

    /// Sets an attribute.
    #[must_use]
    pub fn attribute(mut self, key: &str, value: &str) -> Self {
        self.attributes.insert(key.to_owned(), value.to_owned());
        self
    }

    /// Returns true when nobody is signed in.
    pub fn is_anonymous(&self) -> bool {
        self.id.is_empty()
    }

    /// Returns true when the subject has `role`.
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }

    /// Returns true when the subject has `permission`.
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.iter().any(|p| p == permission)
    }
}

/// What one rule says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// The rule allows the action.
    Allow,
    /// The rule denies the action. It overrides any `Allow`.
    Deny,
    /// The rule has no opinion.
    Undecided,
}

impl Decision {
    /// `Allow` when `condition` holds, otherwise `Undecided`.
    pub fn allow_if(condition: bool) -> Self {
        if condition {
            Self::Allow
        } else {
            Self::Undecided
        }
    }

    /// `Deny` when `condition` holds, otherwise `Undecided`.
    pub fn deny_if(condition: bool) -> Self {
        if condition {
            Self::Deny
        } else {
            Self::Undecided
        }
    }
}

/// A thing an action applies to, such as a post.
pub trait Resource: Any {
    /// The kind of resource, such as `post`.
    fn kind(&self) -> &str;
    /// The id of this resource. Together with the kind and the action it keys the decision cache.
    fn id(&self) -> String;
    /// `self` as `Any`, so a typed rule can read the concrete value. Implement it as `self`.
    fn as_any(&self) -> &dyn Any;
}

/// Stands in for "no resource", for route and feature checks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoResource;

impl Resource for NoResource {
    fn kind(&self) -> &str {
        ""
    }

    fn id(&self) -> String {
        String::new()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Why a decision came out as it did. For dev traces, never for production logs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// At least one rule denied.
    DeniedByRule,
    /// At least one rule allowed and none denied.
    AllowedByRule,
    /// Rules exist, but none had an opinion.
    Undecided,
    /// No rule exists for the action.
    NoRule,
}

/// The result of evaluating the sync rules for one action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// The combined decision. `Undecided` means a caller may try async rules.
    pub decision: Decision,
    /// Why.
    pub reason: Reason,
}

impl Verdict {
    /// Returns true only for an explicit allow.
    pub fn is_allowed(self) -> bool {
        self.decision == Decision::Allow
    }
}

/// The error of [`Policy::require`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denied {
    /// The action that was refused.
    pub action: String,
    /// Why it was refused.
    pub reason: Reason,
}

impl fmt::Display for Denied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not allowed", self.action)
    }
}

impl std::error::Error for Denied {}

type Rule = Arc<dyn Fn(&Subject, Option<&dyn Resource>) -> Decision + Send + Sync>;

/// A set of sync rules. Clones share the rules.
#[derive(Clone, Default)]
pub struct Policy {
    rules: Arc<HashMap<String, Vec<Rule>>>,
}

impl Policy {
    /// A policy with no rules, which denies everything.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a rule that looks only at the subject, for route and feature checks.
    #[must_use]
    pub fn rule(
        self,
        action: &str,
        rule: impl Fn(&Subject) -> Decision + Send + Sync + 'static,
    ) -> Self {
        self.push(action, Arc::new(move |subject, _| rule(subject)))
    }

    /// Adds a rule for resources of type `R`. For any other resource the rule is `Undecided`.
    #[must_use]
    pub fn rule_for<R: Resource>(
        self,
        action: &str,
        rule: impl Fn(&Subject, &R) -> Decision + Send + Sync + 'static,
    ) -> Self {
        self.push(
            action,
            Arc::new(move |subject, resource| {
                match resource.and_then(|r| r.as_any().downcast_ref::<R>()) {
                    Some(resource) => rule(subject, resource),
                    None => Decision::Undecided,
                }
            }),
        )
    }

    fn push(mut self, action: &str, rule: Rule) -> Self {
        Arc::make_mut(&mut self.rules)
            .entry(action.to_owned())
            .or_default()
            .push(rule);
        self
    }

    /// Returns true when at least one rule exists for `action`.
    pub fn has_rules(&self, action: &str) -> bool {
        self.rules.contains_key(action)
    }

    /// Runs every rule for `action` and combines them.
    pub fn evaluate(
        &self,
        subject: &Subject,
        action: &str,
        resource: Option<&dyn Resource>,
    ) -> Verdict {
        let Some(rules) = self.rules.get(action) else {
            return Verdict {
                decision: Decision::Undecided,
                reason: Reason::NoRule,
            };
        };
        let (mut allow, mut deny) = (false, false);
        for rule in rules {
            let decision = catch_unwind(AssertUnwindSafe(|| rule(subject, resource)))
                .unwrap_or(Decision::Deny);
            match decision {
                Decision::Allow => allow = true,
                Decision::Deny => deny = true,
                Decision::Undecided => {}
            }
        }
        match (deny, allow) {
            (true, _) => Verdict {
                decision: Decision::Deny,
                reason: Reason::DeniedByRule,
            },
            (false, true) => Verdict {
                decision: Decision::Allow,
                reason: Reason::AllowedByRule,
            },
            (false, false) => Verdict {
                decision: Decision::Undecided,
                reason: Reason::Undecided,
            },
        }
    }

    /// Returns true only when the sync rules explicitly allow the action.
    pub fn check(&self, subject: &Subject, action: &str, resource: Option<&dyn Resource>) -> bool {
        self.evaluate(subject, action, resource).is_allowed()
    }

    /// Checks `action` and fails with [`Denied`] unless a rule allows it. A server function
    /// calls this before it changes data, so an action with no rule is refused.
    ///
    /// # Errors
    ///
    /// Returns [`Denied`] when the action is denied, undecided, or has no rule.
    pub fn require(
        &self,
        subject: &Subject,
        action: &str,
        resource: Option<&dyn Resource>,
    ) -> Result<(), Denied> {
        let verdict = self.evaluate(subject, action, resource);
        if verdict.is_allowed() {
            Ok(())
        } else {
            Err(Denied {
                action: action.to_owned(),
                reason: verdict.reason,
            })
        }
    }
}
