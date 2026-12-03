//! The `can` directive: `can:verb={resource}` shows or enables an element by an access check.
//!
//! The template names the verb, such as `delete`. The action that is checked is the resource's
//! kind and the verb joined by a dot, so `can:delete={post}` checks `post.delete`, the name the
//! rules are registered under. A resource with no kind ([`NoResource`]) checks the verb alone.
//!
//! It is a UX control. It never replaces the server check in a server function (doc 22 §6.6).
//!
//! | State | `hide` (default) | `.disable` |
//! |-------|------------------|-----------|
//! | Allowed | shown | enabled |
//! | Denied | `hidden` and `display: none` | `disabled`, `aria-disabled="true"` |
//! | Pending | like denied, plus `aria-busy="true"` | like denied, plus `aria-busy="true"` |
//!
//! Nothing is enabled before the decision. The element stays in place, so a decision that
//! changes with the subject or the resource needs no remount. Taking the element out of the
//! tree is the job of `<Show>` or a feature gate, because a detached node would lose its
//! listeners and its place.
//!
//! Without an installed [`Acl`] every check denies.

use penoos_ui_view::{Renderer, Shared, remove_attribute, set_attribute, set_style};

use crate::acl::{Access, Acl, use_acl};
use crate::policy::{NoResource, Resource};

/// How a denied or pending element is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CanMode {
    /// Hide the element. The default.
    #[default]
    Hide,
    /// Keep the element and disable it.
    Disable,
}

/// Applies the check to `node`. The `view!` macro calls this for `can:action={resource}`.
///
/// `resource` is evaluated inside an effect, so a change of the resource or of the subject
/// updates the element. The [`Acl`] comes from the scope's context.
pub fn can<R, T, F>(r: &Shared<R>, node: &R::Node, verb: &str, mode: CanMode, resource: F)
where
    R: Renderer,
    T: Resource,
    F: Fn() -> T + 'static,
{
    let acl = use_acl();
    let (r, node, verb) = (Shared::clone(r), node.clone(), verb.to_owned());
    penoos_ui_reactive::effect(move || {
        let value = resource();
        let access = match &acl {
            Some(acl) => check(acl, &verb, &value),
            None => Access::Deny,
        };
        apply(&r, &node, mode, access);
    });
}

fn check(acl: &Acl, verb: &str, resource: &dyn Resource) -> Access {
    if resource.as_any().is::<NoResource>() || resource.kind().is_empty() {
        return acl.check(verb, None);
    }
    acl.check(&format!("{}.{verb}", resource.kind()), Some(resource))
}

fn apply<R: Renderer>(r: &Shared<R>, node: &R::Node, mode: CanMode, access: Access) {
    let allowed = access == Access::Allow;
    match mode {
        CanMode::Hide => {
            toggle(r, node, "hidden", "", !allowed);
            set_style(r, node, "display", if allowed { "" } else { "none" });
        }
        CanMode::Disable => {
            toggle(r, node, "disabled", "", !allowed);
            toggle(r, node, "aria-disabled", "true", !allowed);
        }
    }
    toggle(r, node, "aria-busy", "true", access == Access::Pending);
}

fn toggle<R: Renderer>(r: &Shared<R>, node: &R::Node, name: &str, value: &str, on: bool) {
    if on {
        set_attribute(r, node, name, value);
    } else {
        remove_attribute(r, node, name);
    }
}
