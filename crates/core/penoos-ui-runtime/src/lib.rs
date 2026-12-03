//! Minimal runtime for Penoos UI: a single-threaded executor and an error boundary.
//!
//! The reactive scheduler lives in `penoos-ui-reactive`, where effects are flushed after batches.
//! This crate covers the other two runtime pieces from doc 05 §2.6 and doc 04: async work on a
//! small executor that does not need `Send`, and error capture for `Result`s and panics. It has
//! no third-party dependencies and no `unsafe` code.
//!
//! ```
//! use penoos_ui_runtime::{block_on, guard, Executor};
//! use std::cell::Cell;
//! use std::rc::Rc;
//!
//! let done = Rc::new(Cell::new(false));
//! let flag = done.clone();
//! let mut executor = Executor::new();
//! executor.spawn(async move { flag.set(true) });
//! executor.run_until_idle();
//! assert!(done.get());
//!
//! let value = block_on(async { 2 + 2 });
//! assert_eq!(value, 4);
//! assert!(guard(|| Ok::<_, String>(value)).is_ok());
//! ```

mod boundary;
mod executor;

pub use boundary::{BoundaryError, guard};
pub use executor::{Executor, block_on};
