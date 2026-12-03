//! Error boundaries: [`boundary`] renders a fallback when a subtree fails to build.

use std::panic::{AssertUnwindSafe, catch_unwind};

use penoos_ui_reactive::{Scope, untrack};

use crate::mount::BuildGuard;
use crate::{Renderer, Shared, append_child, create_text, insert_before};

/// Builds `build` inside its own scope. If it panics, the scope is disposed and `fallback`
/// renders instead, receiving the panic message.
///
/// Only the synchronous build is guarded. A panic raised later, by an effect that runs when a
/// signal changes, is not caught here, because the effect runs outside the boundary's build.
/// Such errors should be reported as `Result` values by the data source.
pub fn boundary<R, B, F>(r: &Shared<R>, parent: &R::Node, build: B, fallback: F)
where
    R: Renderer,
    B: FnOnce(&Shared<R>) -> R::Node,
    F: FnOnce(&Shared<R>, &str) -> R::Node,
{
    let _build = BuildGuard::enter(true);
    let marker = create_text(r, "");
    append_child(r, parent, &marker);

    let scope = Scope::new();
    let outcome = scope.run(|| untrack(|| catch_unwind(AssertUnwindSafe(|| build(r)))));
    let node = match outcome {
        Ok(node) => node,
        Err(payload) => {
            scope.dispose();
            let message = panic_message(payload.as_ref());
            fallback(r, &message)
        }
    };
    insert_before(r, parent, &node, Some(&marker));
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown error".to_owned()
    }
}
