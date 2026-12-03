//! Procedural macros for Penoos UI.
//!
//! [`view!`] builds a view from HTML-like markup. The tag names are checked against the HTML
//! element catalogue at compile time. The expansion is a build closure for
//! `penoos_ui_view::mount`, so the crate that uses `view!` also depends on `penoos-ui-view` and
//! `penoos-ui-reactive`.

use proc_macro::TokenStream;

mod catalogue;
mod component;
mod expand;
mod parse;
mod props;

/// Builds a view from markup. The result is a closure for `penoos_ui_view::mount`.
///
/// ```text
/// let count = Signal::new(0);
/// let build = view! {
///     <button class:active={count.get() > 0} on:click={move || count.update(|c| *c += 1)}>
///         "Clicks: " {count.get()}
///     </button>
/// };
/// let mounted = penoos_ui_view::mount(build, renderer);
/// ```
///
/// Rules:
///
/// - One root node. Each element is a standard HTML name, or `custom:name` with a hyphen.
/// - Static attributes take string literals. Dynamic attributes take `{expr}` or a bare path.
/// - `{expr}` children are text bound to a signal. The effect reruns when its signals change.
/// - `class:name={expr}` adds or removes a class. `on:event={handler}` registers a handler.
/// - `model:value={model}` binds a form control's value to a `Model<String>` in both directions.
/// - `style:prop={expr}` sets an inline style property. `show={cond}` toggles `display: none`
///   and keeps the node. `ref={handle}` stores the node in a `NodeRef`. `use:name={value}`
///   attaches the `Directive` named by the in-scope value `name`.
/// - Void elements take no children. Closing tags must match.
/// - `<Show when={expr}>child</Show>` shows its child while `expr` is true. It must be a direct
///   child of an element and take exactly one child.
/// - `<For each={items} key={|item| key} item="name">child</For>` renders one child per item.
///   The item is bound to `name` in the child. Keys must be unique.
#[proc_macro]
pub fn view(input: TokenStream) -> TokenStream {
    match syn::parse::<parse::Template>(input) {
        Ok(template) => expand::expand(&template)
            .unwrap_or_else(|error| error.to_compile_error())
            .into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// Derives a `<Name>Builder` for a props struct. See the `props` module for the rules.
#[proc_macro_derive(Props, attributes(prop))]
pub fn derive_props(input: TokenStream) -> TokenStream {
    match syn::parse::<syn::DeriveInput>(input) {
        Ok(input) => props::expand(&input)
            .unwrap_or_else(|error| error.to_compile_error())
            .into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// Marks a function as a component and checks its signature.
#[proc_macro_attribute]
pub fn component(attr: TokenStream, item: TokenStream) -> TokenStream {
    if !attr.is_empty() {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            "`#[component]` takes no arguments",
        )
        .to_compile_error()
        .into();
    }
    match syn::parse::<syn::ItemFn>(item) {
        Ok(function) => component::expand(&function)
            .unwrap_or_else(|error| error.to_compile_error())
            .into(),
        Err(error) => error.to_compile_error().into(),
    }
}
