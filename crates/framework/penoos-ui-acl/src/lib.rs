//! Access control for Penoos UI.
//!
//! - [`Policy`] is a thread-safe rule engine with deny-by-default. A server function calls
//!   [`Policy::require`] before it changes data, and a rule that panics counts as a denial.
//! - [`Acl`] (feature `ui`, on by default) adds the subject as a signal, async rules, and a
//!   decision cache that drops stale answers.
//! - [`can`] is the `can:action={resource}` directive, and [`access_guard`] is the route guard.
//!
//! The decision is only as strong as the place that makes it. The directive and the guard shape
//! the UI. The server check in [`Policy::require`] is what protects data.
//!
//! ```
//! use penoos_ui_acl::{Decision, Policy, Subject};
//!
//! let policy = Policy::new()
//!     .rule("admin.read", |s| Decision::allow_if(s.has_role("admin")))
//!     .rule("admin.read", |s| Decision::deny_if(s.attributes.get("suspended").is_some()));
//!
//! let admin = Subject::new("7").role("admin");
//! assert!(policy.require(&admin, "admin.read", None).is_ok());
//! assert!(policy.require(&Subject::anonymous(), "admin.read", None).is_err());
//! assert!(policy.require(&admin, "unknown.action", None).is_err(), "no rule means no");
//! ```

#[cfg(feature = "ui")]
mod acl;
#[cfg(feature = "ui")]
mod can;
#[cfg(feature = "ui")]
mod guard;
mod policy;

#[cfg(feature = "ui")]
pub use acl::{Access, Acl, Spawner, provide_acl, use_acl};
#[cfg(feature = "ui")]
pub use can::{CanMode, can};
#[cfg(feature = "ui")]
pub use guard::access_guard;
pub use policy::{Decision, Denied, NoResource, Policy, Reason, Resource, Subject, Verdict};
