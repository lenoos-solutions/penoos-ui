//! Error boundary for work that can fail with a `Result` or panic.

use std::fmt;
use std::panic::{UnwindSafe, catch_unwind};

/// Why a guarded call did not produce a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundaryError<E> {
    /// The closure returned `Err`.
    Failed(E),
    /// The closure panicked. The payload is the panic message when it is a string.
    Panicked(String),
}

impl<E: fmt::Display> fmt::Display for BoundaryError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failed(error) => write!(f, "failed: {error}"),
            Self::Panicked(message) => write!(f, "panicked: {message}"),
        }
    }
}

/// Runs `work` and converts both `Err` returns and panics into a [`BoundaryError`].
///
/// Panics are caught only when the target unwinds. On targets built with `panic = "abort"`
/// the process aborts before this function can return.
pub fn guard<T, E, F>(work: F) -> Result<T, BoundaryError<E>>
where
    F: FnOnce() -> Result<T, E> + UnwindSafe,
{
    match catch_unwind(work) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(BoundaryError::Failed(error)),
        Err(payload) => Err(BoundaryError::Panicked(panic_message(payload.as_ref()))),
    }
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "non-string panic payload".to_owned()
    }
}
