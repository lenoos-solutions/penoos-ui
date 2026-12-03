//! The provider contract (doc 22 §2): install once, nearest wins, read through `use_*`.

use penoos_ui_reactive::{ReactiveError, provide, use_context};

/// An app-wide service that a subtree reads through context.
///
/// A provider is installed with [`install`] at the app root. A subtree installs its own to
/// override the parent: the nearest provider wins, and the parent is untouched. Each provider
/// exposes reactive handles (signals), so a change reaches every reader without a remount.
/// Every provider also has a fake for tests, built the same way as the real one.
pub trait Provider: Clone + 'static {}

/// Installs `provider` in the current scope. Descendants find it with [`nearest`].
///
/// # Errors
///
/// Returns the context error when there is no owner scope.
pub fn install<P: Provider>(provider: &P) -> Result<(), ReactiveError> {
    provide(provider.clone())
}

/// The nearest provider of type `P` in the current scope or an ancestor.
pub fn nearest<P: Provider>() -> Option<P> {
    use_context::<P>().ok().map(|provider| (*provider).clone())
}
