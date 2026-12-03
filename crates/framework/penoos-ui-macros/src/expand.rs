//! Expands a parsed `view!` template into a build closure for `penoos_ui_view::mount`.
//!
//! The generated closure creates every static node once. Each dynamic part is wrapped in an
//! effect that reruns only when the signals it reads change.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::{Error, Expr, Ident, Result};

use crate::catalogue::is_html_element;
use crate::parse::{Attr, AttrKind, Element, Node, Tag, Template};

/// Expands the template into `|__r| { ...; root }`.
pub fn expand(template: &Template) -> Result<TokenStream> {
    let mut r#gen = Gen::default();
    let root = r#gen.node(&template.root)?;
    let stmts = r#gen.stmts;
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
                    .push(quote! { let #id = ::penoos_ui_view::create_text(__r, #value); });
                Ok(id)
            }
            Node::Dynamic(expr) => {
                let id = self.fresh();
                self.stmts
                    .push(quote! { let #id = ::penoos_ui_view::create_text(__r, ""); });
                self.bind(&id, |r, n| {
                    quote! {
                        let __v = (#expr);
                        ::penoos_ui_view::set_text(&#r, &#n, &::std::format!("{}", __v));
                    }
                });
                Ok(id)
            }
        }
    }

    fn element(&mut self, element: &Element) -> Result<Ident> {
        if is_control(&element.tag) {
            return Err(Error::new(
                element.tag.span,
                format!(
                    "`<{}>` must be a direct child of an element",
                    element.tag.name
                ),
            ));
        }
        check_tag(&element.tag)?;
        let id = self.fresh();
        let tag = &element.tag.name;
        self.stmts
            .push(quote! { let #id = ::penoos_ui_view::create_element(__r, #tag); });
        for attr in &element.attrs {
            self.attr(&id, attr)?;
        }
        for child in &element.children {
            if let Node::Element(control) = child
                && is_control(&control.tag)
            {
                self.control(&id, control)?;
                continue;
            }
            let child_id = self.node(child)?;
            self.stmts
                .push(quote! { ::penoos_ui_view::append_child(__r, &#id, &#child_id); });
        }
        Ok(id)
    }

    /// Expands `<Show>` or `<For>` into a block that keeps its nodes under `parent`.
    fn control(&mut self, parent: &Ident, element: &Element) -> Result<()> {
        if element.tag.name == "Show" {
            self.show(parent, element)
        } else {
            self.each(parent, element)
        }
    }

    fn show(&mut self, parent: &Ident, element: &Element) -> Result<()> {
        check_attrs(element, &["when"])?;
        let when = expr_attr(element, "when")?;
        let build = self.branch(single_child(element)?, None)?;
        self.stmts.push(quote! {
            ::penoos_ui_view::show(__r, &#parent, move || { let __c: bool = (#when); __c }, #build);
        });
        Ok(())
    }

    fn each(&mut self, parent: &Ident, element: &Element) -> Result<()> {
        check_attrs(element, &["each", "key", "item"])?;
        let items = expr_attr(element, "each")?;
        let key = expr_attr(element, "key")?;
        let item = item_name(element)?;
        let build = self.branch(single_child(element)?, Some(&item))?;
        self.stmts.push(quote! {
            ::penoos_ui_view::for_each(
                __r,
                &#parent,
                move || ::std::iter::IntoIterator::into_iter(#items)
                    .collect::<::std::vec::Vec<_>>(),
                #key,
                #build,
            );
        });
        Ok(())
    }

    /// Builds a child into its own closure for a control-flow block. `item` binds the keyed
    /// value as an owned clone so the branch's effects can capture it.
    fn branch(&mut self, child: &Node, item: Option<&Ident>) -> Result<TokenStream> {
        let saved = std::mem::take(&mut self.stmts);
        let result = self.node(child);
        let stmts = std::mem::replace(&mut self.stmts, saved);
        let id = result?;
        Ok(match item {
            Some(item) => quote! {
                move |__r, #item| {
                    let #item = #item.clone();
                    #(#stmts)*
                    #id
                }
            },
            None => quote! { move |__r| { #(#stmts)* #id } },
        })
    }

    fn attr(&mut self, node: &Ident, attr: &Attr) -> Result<()> {
        match &attr.kind {
            AttrKind::Static { name, value } => {
                self.stmts.push(quote! {
                    ::penoos_ui_view::set_attribute(__r, &#node, #name, #value);
                });
            }
            AttrKind::Dynamic { name, value } => {
                self.bind(node, |r, n| {
                    quote! {
                        let __v = (#value);
                        ::penoos_ui_view::set_attribute(&#r, &#n, #name, &::std::format!("{}", __v));
                    }
                });
            }
            AttrKind::Class { name, value } => {
                self.bind(node, |r, n| {
                    quote! {
                        let __v: bool = (#value);
                        ::penoos_ui_view::set_class(&#r, &#n, #name, __v);
                    }
                });
            }
            AttrKind::Listener {
                event,
                modifiers,
                handler,
            } => {
                if modifiers.is_empty() {
                    self.stmts.push(quote! {
                        ::penoos_ui_view::add_listener(__r, &#node, #event, ::std::boxed::Box::new(#handler));
                    });
                } else {
                    let has = |m: &str| modifiers.iter().any(|x| x == m);
                    let (prevent, stop, once, passive) =
                        (has("prevent"), has("stop"), has("once"), has("passive"));
                    self.stmts.push(quote! {
                        ::penoos_ui_view::add_listener_with(
                            __r,
                            &#node,
                            #event,
                            ::std::boxed::Box::new(#handler),
                            ::penoos_ui_view::ListenerOptions {
                                prevent_default: #prevent,
                                stop_propagation: #stop,
                                once: #once,
                                passive: #passive,
                            },
                        );
                    });
                }
            }
            AttrKind::Style { property, value } => {
                self.bind(node, |r, n| {
                    quote! {
                        let __v = (#value);
                        ::penoos_ui_view::set_style(&#r, &#n, #property, &::std::format!("{}", __v));
                    }
                });
            }
            AttrKind::Show { value } => {
                self.bind(node, |r, n| {
                    quote! {
                        let __v: bool = (#value);
                        ::penoos_ui_view::set_style(&#r, &#n, "display", if __v { "" } else { "none" });
                    }
                });
            }
            AttrKind::Can {
                action,
                modifiers,
                resource,
            } => {
                let mode = if modifiers.iter().any(|m| m == "disable") {
                    quote! { ::penoos_ui_acl::CanMode::Disable }
                } else {
                    quote! { ::penoos_ui_acl::CanMode::Hide }
                };
                self.stmts.push(quote! {
                    ::penoos_ui_acl::can(__r, &#node, #action, #mode, move || (#resource));
                });
            }
            AttrKind::Ref { value } => {
                self.stmts.push(quote! {
                    (#value).set(&#node);
                });
            }
            AttrKind::Use { directive, value } => {
                self.stmts.push(quote! {
                    let _ = ::penoos_ui_view::use_directive(__r, &#node, #directive, move || (#value));
                });
            }
            AttrKind::Model { value } => {
                self.stmts.push(quote! {
                    ::penoos_ui_view::bind_model(__r, &#node, #value);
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
                ::penoos_ui_reactive::effect(move || { #body });
            }
        });
    }
}

/// `<Show>` and `<For>` are control-flow tags. They are not HTML, so their names are capitalized.
fn is_control(tag: &Tag) -> bool {
    !tag.custom && (tag.name == "Show" || tag.name == "For")
}

fn check_attrs(element: &Element, allowed: &[&str]) -> Result<()> {
    for attr in &element.attrs {
        let name = match &attr.kind {
            AttrKind::Static { name, .. } | AttrKind::Dynamic { name, .. } => name,
            _ => return Err(unsupported_attr(element)),
        };
        if !allowed.contains(&name.as_str()) {
            return Err(unsupported_attr(element));
        }
    }
    Ok(())
}

fn unsupported_attr(element: &Element) -> Error {
    Error::new(
        element.tag.span,
        format!("`<{}>` does not accept this attribute", element.tag.name),
    )
}

fn expr_attr<'a>(element: &'a Element, name: &str) -> Result<&'a Expr> {
    for attr in &element.attrs {
        if let AttrKind::Dynamic {
            name: attr_name,
            value,
        } = &attr.kind
            && attr_name == name
        {
            return Ok(value);
        }
    }
    Err(Error::new(
        element.tag.span,
        format!("`<{}>` requires `{name}={{expr}}`", element.tag.name),
    ))
}

fn item_name(element: &Element) -> Result<Ident> {
    for attr in &element.attrs {
        if let AttrKind::Static { name, value } = &attr.kind
            && name == "item"
        {
            return syn::parse_str::<Ident>(value).map_err(|_| {
                Error::new(
                    element.tag.span,
                    format!("`item` must be a Rust identifier, not `{value}`"),
                )
            });
        }
    }
    Err(Error::new(
        element.tag.span,
        format!("`<{}>` requires `item=\"name\"`", element.tag.name),
    ))
}

fn single_child(element: &Element) -> Result<&Node> {
    match element.children.as_slice() {
        [child] => Ok(child),
        _ => Err(Error::new(
            element.tag.span,
            format!(
                "`<{}>` takes exactly one child element, string, or expression",
                element.tag.name
            ),
        )),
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
