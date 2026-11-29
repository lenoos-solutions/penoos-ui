//! Error returned when a component's props cannot be built.

use std::fmt;

/// A required prop was not set before the props were built.
///
/// `#[derive(Props)]` returns this from `build()` when a field without `Option` or a default
/// was never set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropsError {
    component: &'static str,
    prop: &'static str,
}

impl PropsError {
    /// Creates the error for a missing required prop of `component`.
    pub fn missing(component: &'static str, prop: &'static str) -> Self {
        Self { component, prop }
    }

    /// The name of the props type that was being built.
    pub fn component(&self) -> &'static str {
        self.component
    }

    /// The name of the required prop that was not set.
    pub fn prop(&self) -> &'static str {
        self.prop
    }
}

impl fmt::Display for PropsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "component `{}` is missing required prop `{}`",
            self.component, self.prop
        )
    }
}

impl std::error::Error for PropsError {}
