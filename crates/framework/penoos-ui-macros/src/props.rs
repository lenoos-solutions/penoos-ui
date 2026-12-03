//! `#[derive(Props)]`: generates a builder for a props struct.
//!
//! Each field is required unless its type is `Option<T>` or it has `#[prop(default = expr)]`.
//! `build()` returns `PropsError` naming the first required field that was never set.

use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Error, Expr, Fields, Ident, Result, Type};

struct Field {
    ident: Ident,
    ty: Type,
    default: Option<Expr>,
    validate: Option<Expr>,
}

pub fn expand(input: &DeriveInput) -> Result<TokenStream2> {
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(
            input,
            "`#[derive(Props)]` supports structs only",
        ));
    };
    let Fields::Named(named) = &data.fields else {
        return Err(Error::new_spanned(
            input,
            "`#[derive(Props)]` requires named fields",
        ));
    };
    if !input.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &input.generics,
            "`#[derive(Props)]` does not support generic props yet",
        ));
    }

    let fields = named
        .named
        .iter()
        .map(parse_field)
        .collect::<Result<Vec<_>>>()?;

    let name = &input.ident;
    let name_text = name.to_string();
    let vis = &input.vis;
    let builder = format_ident!("{}Builder", name);

    let idents: Vec<&Ident> = fields.iter().map(|f| &f.ident).collect();
    let types: Vec<&Type> = fields.iter().map(|f| &f.ty).collect();
    let locals = fields.iter().map(|f| {
        let id = &f.ident;
        match &f.default {
            Some(expr) => quote! { let #id = self.#id.unwrap_or_else(|| #expr); },
            None if is_option(&f.ty) => quote! { let #id = self.#id.unwrap_or_default(); },
            None => quote! {
                let #id = self.#id.ok_or_else(|| ::penoos_ui_view::PropsError::missing(
                    #name_text,
                    stringify!(#id),
                ))?;
            },
        }
    });
    let checks = fields.iter().filter_map(|f| {
        let id = &f.ident;
        let validator = f.validate.as_ref()?;
        Some(quote! {
            if let ::core::result::Result::Err(message) = (#validator)(&#id) {
                return ::core::result::Result::Err(::penoos_ui_view::PropsError::invalid(
                    #name_text,
                    stringify!(#id),
                    message,
                ));
            }
        })
    });

    Ok(quote! {
        #vis struct #builder {
            #( #idents: ::core::option::Option<#types>, )*
        }

        impl #name {
            /// Starts building the props. Set each field, then call `build()`.
            #vis fn builder() -> #builder {
                #builder {
                    #( #idents: ::core::option::Option::None, )*
                }
            }
        }

        impl #builder {
            #(
                /// Sets this prop.
                #vis fn #idents(mut self, value: #types) -> Self {
                    self.#idents = ::core::option::Option::Some(value);
                    self
                }
            )*

            /// Builds the props. Returns `PropsError` for the first missing required prop or
            /// the first field whose validator rejects its value.
            #vis fn build(self) -> ::core::result::Result<#name, ::penoos_ui_view::PropsError> {
                #( #locals )*
                #( #checks )*
                ::core::result::Result::Ok(#name {
                    #( #idents, )*
                })
            }
        }
    })
}

fn parse_field(field: &syn::Field) -> Result<Field> {
    let ident = field
        .ident
        .clone()
        .ok_or_else(|| Error::new_spanned(field, "expected a named field"))?;
    let mut default = None;
    let mut validate = None;
    for attr in field.attrs.iter().filter(|a| a.path().is_ident("prop")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("default") {
                default = Some(meta.value()?.parse::<Expr>()?);
                Ok(())
            } else if meta.path.is_ident("validate") {
                validate = Some(meta.value()?.parse::<Expr>()?);
                Ok(())
            } else {
                Err(meta.error("unknown prop option; expected `default = expr` or `validate = fn`"))
            }
        })?;
    }
    Ok(Field {
        ident,
        ty: field.ty.clone(),
        default,
        validate,
    })
}

fn is_option(ty: &Type) -> bool {
    matches!(ty, Type::Path(path) if path
        .path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "Option"))
}
