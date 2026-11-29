//! Procedural macros for Penoos UI.
//!
//! [`view!`] builds a view from HTML-like markup. The tag names are checked against the HTML
//! element catalogue at compile time. The expansion is a build closure for
//! `penoos_view::mount`, so the crate that uses `view!` also depends on `penoos-view` and
//! `penoos-reactive`.

use proc_macro::TokenStream;

mod catalogue;
mod expand;
mod parse;

/// Builds a view from markup. The result is a closure for `penoos_view::mount`.
///
/// ```text
/// let count = Signal::new(0);
/// let build = view! {
///     <button class:active={count.get() > 0} on:click={move || count.update(|c| *c += 1)}>
///         "Clicks: " {count.get()}
///     </button>
/// };
/// let mounted = penoos_view::mount(build, renderer);
/// ```
///
/// Rules:
///
/// - One root node. Each element is a standard HTML name, or `custom:name` with a hyphen.
/// - Static attributes take string literals. Dynamic attributes take `{expr}` or a bare path.
/// - `{expr}` children are text bound to a signal. The effect reruns when its signals change.
/// - `class:name={expr}` adds or removes a class. `on:event={handler}` registers a handler.
/// - Void elements take no children. Closing tags must match.
#[proc_macro]
pub fn view(input: TokenStream) -> TokenStream {
    match syn::parse::<parse::Template>(input) {
        Ok(template) => expand::expand(&template)
            .unwrap_or_else(|error| error.to_compile_error())
            .into(),
        Err(error) => error.to_compile_error().into(),
    }
}
