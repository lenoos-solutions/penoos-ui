//! Fine-grained reactive core for Penoos UI.
//!
//! The crate provides [`Signal`] and [`Memo`] handles over a thread-local arena, [`effect`] and
//! [`watch`] for side effects, [`batch`] and [`untrack`] for control, and [`Scope`] for ownership.
//! It has no third-party dependencies (ADR-003) and no virtual DOM (ADR-001).
//!
//! ```
//! use penoos_ui_reactive::{effect, Memo, Signal};
//! use std::cell::Cell;
//! use std::rc::Rc;
//!
//! let count = Signal::new(1);
//! let doubled = Memo::new(move || count.get() * 2);
//! let seen = Rc::new(Cell::new(0));
//! let sink = seen.clone();
//! effect(move || sink.set(doubled.get()));
//! count.set(5);
//! assert_eq!(seen.get(), 10);
//! ```

mod cleanup;
mod context;
mod effect;
mod error;
mod runtime;
mod scope;
mod signal;
mod store;

pub use cleanup::on_cleanup;
pub use context::{provide, use_context};
pub use effect::{WatchFlush, WatchOptions, batch, effect, untrack, watch};
pub use error::ReactiveError;
pub use scope::{Owner, Scope};
pub use signal::{Memo, Signal};
pub use store::{Action, Store, define_store};
