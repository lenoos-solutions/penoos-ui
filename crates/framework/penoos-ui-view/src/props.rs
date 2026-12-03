//! Error returned when a component's props cannot be built.

use std::fmt;

/// A prop was missing or failed its validator before the props were built.
///
/// `#[derive(Props)]` returns this from `build()` when a field without `Option` or a default
/// was never set, or when a field's `#[prop(validate = fn)]` returns an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropsError {
    component: &'static str,
    prop: &'static str,
    /// `None` for a missing prop, or the validator's message for an invalid one.
    reason: Option<String>,
}

impl PropsError {
    /// Creates the error for a missing required prop of `component`.
    pub fn missing(component: &'static str, prop: &'static str) -> Self {
        Self {
            component,
            prop,
            reason: None,
        }
    }

    /// Creates the error for a prop of `component` whose validator rejected its value.
    pub fn invalid(component: &'static str, prop: &'static str, message: String) -> Self {
        Self {
            component,
            prop,
            reason: Some(message),
        }
    }

    /// The name of the props type that was being built.
    pub fn component(&self) -> &'static str {
        self.component
    }

    /// The name of the prop that caused the error.
    pub fn prop(&self) -> &'static str {
        self.prop
    }

    /// The validator's message, or `None` when the prop is missing.
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

impl fmt::Display for PropsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.reason {
            None => write!(
                f,
                "component `{}` is missing required prop `{}`",
                self.component, self.prop
            ),
            Some(message) => write!(
                f,
                "component `{}` rejected prop `{}`: {}",
                self.component, self.prop, message
            ),
        }
    }
}

impl std::error::Error for PropsError {}
