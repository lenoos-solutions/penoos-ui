//! Expands a parsed `view!` template into a build closure for `penoos_view::mount`.
//!
//! The generated closure creates every static node once. Each dynamic part is wrapped in an
//! effect that reruns only when the signals it reads change.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::{Error, Ident, Result};

use crate::catalogue::is_html_element;
use crate::parse::{Attr, AttrKind, Element, Node, Tag, Template};

/// Expands the template into `|__r| { ...; root }`.
pub fn expand(template: &Template) -> Result<TokenStream> {
    let mut gen = Gen::default();
    let root = gen.node(&template.root)?;
    let stmts = gen.stmts;
    Ok(quote! {
        move |__r| {
            #(#stmts)*
            #root
        }
    })
}

#[derive(Default)]
struct Gen {
    next: usize,
    stmts: Vec<TokenStream>,
}

impl Gen {
    fn fresh(&mut self) -> Ident {
        let id = format_ident!("__n{}", self.next, span = Span::call_site());
        self.next += 1;
        id
    }

    fn node(&mut self, node: &Node) -> Result<Ident> {
        match node {
            Node::Element(element) => self.element(element),
            Node::Text(text) => {
                let id = self.fresh();
                let value = text.value();
                self.stmts
                    .push(quote! { let #id = ::penoos_view::create_text(__r, #value); });
                Ok(id)
            }
            Node::Dynamic(expr) => {
                let id = self.fresh();
                self.stmts
                    .push(quote! { let #id = ::penoos_view::create_text(__r, ""); });
                self.bind(&id, |r, n| {
                    quote! {
                        let __v = (#expr);
                        ::penoos_view::set_text(&#r, &#n, &::std::format!("{}", __v));
                    }
                });
                Ok(id)
            }
        }
    }

    fn element(&mut self, element: &Element) -> Result<Ident> {
        check_tag(&element.tag)?;
        let id = self.fresh();
        let tag = &element.tag.name;
        self.stmts
            .push(quote! { let #id = ::penoos_view::create_element(__r, #tag); });
        for attr in &element.attrs {
            self.attr(&id, attr)?;
        }
        for child in &element.children {
            let child_id = self.node(child)?;
            self.stmts
                .push(quote! { ::penoos_view::append_child(__r, &#id, &#child_id); });
        }
        Ok(id)
    }

    fn attr(&mut self, node: &Ident, attr: &Attr) -> Result<()> {
        match &attr.kind {
            AttrKind::Static { name, value } => {
                self.stmts.push(quote! {
                    ::penoos_view::set_attribute(__r, &#node, #name, #value);
                });
            }
            AttrKind::Dynamic { name, value } => {
                self.bind(node, |r, n| {
                    quote! {
                        let __v = (#value);
                        ::penoos_view::set_attribute(&#r, &#n, #name, &::std::format!("{}", __v));
                    }
                });
            }
            AttrKind::Class { name, value } => {
                self.bind(node, |r, n| {
                    quote! {
                        let __v: bool = (#value);
                        ::penoos_view::set_class(&#r, &#n, #name, __v);
                    }
                });
            }
            AttrKind::Listener { event, handler } => {
                self.stmts.push(quote! {
                    ::penoos_view::add_listener(__r, &#node, #event, ::std::boxed::Box::new(#handler));
                });
            }
        }
        Ok(())
    }

    /// Emits an effect that runs `body` now and again whenever its signals change.
    fn bind(&mut self, node: &Ident, body: impl FnOnce(&Ident, &Ident) -> TokenStream) {
        let r = self.fresh();
        let n = self.fresh();
        let body = body(&r, &n);
        self.stmts.push(quote! {
            {
                let #r = ::std::rc::Rc::clone(__r);
                let #n = #node.clone();
                ::penoos_reactive::effect(move || { #body });
            }
        });
    }
}

fn check_tag(tag: &Tag) -> Result<()> {
    if tag.custom || is_html_element(&tag.name) {
        return Ok(());
    }
    Err(Error::new(
        tag.span,
        format!(
            "unknown HTML element `{}`; use `custom:{}` for a custom element",
            tag.name, tag.name
        ),
    ))
}
