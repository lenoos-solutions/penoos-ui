//! The policy engine: rule order, deny-by-default, typed resources, and failure modes.

use std::any::Any;
use std::sync::Arc;

use penoos_ui_acl::{Decision, Policy, Reason, Resource, Subject};

#[derive(Clone)]
struct Post {
    id: u32,
    owner: String,
}

impl Resource for Post {
    fn kind(&self) -> &str {
        "post"
    }

    fn id(&self) -> String {
        self.id.to_string()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct Comment;

impl Resource for Comment {
    fn kind(&self) -> &str {
        "comment"
    }

    fn id(&self) -> String {
        "1".into()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn post(owner: &str) -> Post {
    Post {
        id: 1,
        owner: owner.into(),
    }
}

#[test]
fn no_rule_means_deny() {
    let policy = Policy::new();
    let verdict = policy.evaluate(&Subject::new("1").role("admin"), "anything", None);
    assert_eq!(verdict.decision, Decision::Undecided);
    assert_eq!(verdict.reason, Reason::NoRule);
    assert!(!verdict.is_allowed());
    let error = policy
        .require(&Subject::new("1"), "anything", None)
        .unwrap_err();
    assert_eq!(error.action, "anything");
    assert_eq!(error.reason, Reason::NoRule);
}

#[test]
fn allow_needs_a_rule_that_says_so() {
    let policy = Policy::new().rule("report.read", |s| Decision::allow_if(s.has_role("analyst")));
    assert!(policy.check(&Subject::new("1").role("analyst"), "report.read", None));
    assert!(!policy.check(&Subject::new("2"), "report.read", None));
    let undecided = policy.evaluate(&Subject::new("2"), "report.read", None);
    assert_eq!(undecided.reason, Reason::Undecided);
}

#[test]
fn deny_overrides_allow_whatever_the_order() {
    let admin = Subject::new("1")
        .role("admin")
        .attribute("suspended", "yes");
    let allow = |s: &Subject| Decision::allow_if(s.has_role("admin"));
    let deny = |s: &Subject| Decision::deny_if(s.attributes.contains_key("suspended"));

    let first = Policy::new().rule("x", allow).rule("x", deny);
    let second = Policy::new().rule("x", deny).rule("x", allow);
    for policy in [first, second] {
        let verdict = policy.evaluate(&admin, "x", None);
        assert_eq!(verdict.decision, Decision::Deny);
        assert_eq!(verdict.reason, Reason::DeniedByRule);
    }
    let fine = Subject::new("2").role("admin");
    assert!(
        Policy::new()
            .rule("x", allow)
            .rule("x", deny)
            .check(&fine, "x", None)
    );
}

#[test]
fn typed_rules_read_the_resource_and_ignore_other_types() {
    let policy = Policy::new().rule_for("post.edit", |s: &Subject, p: &Post| {
        Decision::allow_if(s.id == p.owner || s.has_role("editor"))
    });
    let ada = Subject::new("ada");
    assert!(policy.check(&ada, "post.edit", Some(&post("ada"))));
    assert!(!policy.check(&ada, "post.edit", Some(&post("grace"))));
    assert!(policy.check(
        &Subject::new("x").role("editor"),
        "post.edit",
        Some(&post("grace"))
    ));
    assert!(
        !policy.check(&ada, "post.edit", Some(&Comment)),
        "a rule for posts ignores comments"
    );
    assert!(
        !policy.check(&ada, "post.edit", None),
        "and a missing resource"
    );
}

#[test]
fn a_panicking_rule_denies_instead_of_opening_access() {
    let policy = Policy::new()
        .rule("x", |_| Decision::Allow)
        .rule("x", |_| panic!("rule bug"));
    assert_eq!(
        policy.evaluate(&Subject::new("1"), "x", None).decision,
        Decision::Deny
    );
}

#[test]
fn anonymous_subjects_are_denied_unless_a_rule_allows_them() {
    let policy = Policy::new()
        .rule("page.view", |_| Decision::Allow)
        .rule("page.edit", |s| Decision::allow_if(!s.is_anonymous()));
    let nobody = Subject::anonymous();
    assert!(nobody.is_anonymous());
    assert!(policy.check(&nobody, "page.view", None));
    assert!(!policy.check(&nobody, "page.edit", None));
    assert!(policy.check(&Subject::new("1"), "page.edit", None));
}

#[test]
fn the_policy_works_across_threads() {
    let policy = Arc::new(Policy::new().rule("x", |s| Decision::allow_if(s.has_permission("x"))));
    let handles: Vec<_> = (0..4)
        .map(|n| {
            let policy = Arc::clone(&policy);
            std::thread::spawn(move || {
                let subject = if n % 2 == 0 {
                    Subject::new("a").permission("x")
                } else {
                    Subject::new("b")
                };
                policy.check(&subject, "x", None)
            })
        })
        .collect();
    let results: Vec<bool> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(results, [true, false, true, false]);
}

#[test]
fn clones_share_rules_but_adding_one_does_not_change_the_original() {
    let base = Policy::new().rule("a", |_| Decision::Allow);
    let extended = base.clone().rule("b", |_| Decision::Allow);
    let nobody = Subject::anonymous();
    assert!(base.check(&nobody, "a", None) && !base.check(&nobody, "b", None));
    assert!(extended.check(&nobody, "a", None) && extended.check(&nobody, "b", None));
    assert!(extended.has_rules("b") && !base.has_rules("b"));
}
