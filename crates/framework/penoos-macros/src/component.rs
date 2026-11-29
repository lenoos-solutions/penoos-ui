//! `#[component]`: checks that a function is a component and leaves it otherwise unchanged.
//!
//! A component is a PascalCase function that takes exactly one props argument and is
//! synchronous. Components return a view built by `view!`.

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Error, ItemFn, Result};

pub fn expand(item: &ItemFn) -> Result<TokenStream2> {
    let name = &item.sig.ident;
    if !name.to_string().starts_with(char::is_uppercase) {
        return Err(Error::new_spanned(
            name,
            "a component name must start with an uppercase letter",
        ));
    }
    if item.sig.inputs.len() != 1 {
        return Err(Error::new_spanned(
            &item.sig.inputs,
            "a component takes exactly one props argument",
        ));
    }
    if item.sig.asyncness.is_some() {
        return Err(Error::new_spanned(
            item.sig.asyncness,
            "a component must be synchronous",
        ));
    }
    Ok(quote! {
        #[allow(non_snake_case)]
        #item
    })
}
