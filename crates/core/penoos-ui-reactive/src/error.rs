//! Recoverable errors for owner and context misuse. Read-after-dispose and self-referencing
//! memos still panic, because they are programming errors that cannot be recovered at runtime.

use std::fmt;

/// Errors returned by the fallible owner and context APIs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReactiveError {
    /// No scope is running, so there is nowhere to store or look up a value.
    NoOwner,
    /// The owning scope has already been disposed.
    Disposed,
    /// No ancestor scope provides a value of this type. Holds the type name.
    ContextNotFound(&'static str),
}

impl fmt::Display for ReactiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoOwner => f.write_str("no reactive scope is running"),
            Self::Disposed => f.write_str("the owning scope has been disposed"),
            Self::ContextNotFound(name) => write!(f, "no context provided for `{name}`"),
        }
    }
}

impl std::error::Error for ReactiveError {}
