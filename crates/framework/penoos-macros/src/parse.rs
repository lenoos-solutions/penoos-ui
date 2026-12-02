//! Parser for the `view!` template grammar.
//!
//! ```text
//! node      = element | string | "{" expr "}"
//! element   = "<" tag attr* ( "/>" | ">" node* "</" tag ">" )
//! attr      = name "=" value | name | ("on" | "class" | "model" | "style" | "can" | "use") ":" name "=" value
//!           | ("on" | "can") ":" name ("." modifier)+ "=" value
//!           | "show" "=" value | "ref" "=" value
//! modifier  = "prevent" | "stop" | "once" | "passive"   (on:)
//!           | "hide" | "disable"                          (can:)
//! value     = string | path | "{" expr "}"
//! ```
//!
//! Attribute values are a string, a bare path, or a braced expression. A bare expression is
//! not allowed because `>` would parse as a comparison and end the tag.

use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::{Error, Expr, ExprPath, Ident, LitStr, Result, Token, braced};

/// A parsed `view!` body: exactly one root node.
pub struct Template {
    pub root: Node,
}

/// A child or root node.
pub enum Node {
    Element(Element),
    Text(LitStr),
    Dynamic(Expr),
}

/// An element with its tag, attributes, and children.
pub struct Element {
    pub tag: Tag,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
}

/// A tag name. `custom` is true for `custom:` names.
pub struct Tag {
    pub name: String,
    pub span: Span,
    pub custom: bool,
}

/// An attribute.
pub struct Attr {
    pub kind: AttrKind,
}

/// The kinds of attribute that `view!` supports.
pub enum AttrKind {
    /// A static attribute with a string value. An empty string for a bare name.
    Static { name: String, value: String },
    /// An attribute whose value is an expression that is re-evaluated when its signals change.
    Dynamic { name: String, value: Expr },
    /// `class:name={expr}`: adds or removes a class based on a `bool` expression.
    Class { name: String, value: Expr },
    /// `on:event={handler}`: registers a handler that runs when the event fires.
    Listener {
        event: String,
        modifiers: Vec<String>,
        handler: Expr,
    },
    /// `model:value={model}`: two-way binding of a form control's value to a `Model<String>`.
    Model { value: Expr },
    /// `style:property={expr}`: sets one inline style property from an expression.
    Style { property: String, value: Expr },
    /// `show={cond}`: toggles visibility with `display: none`, keeping the node and its effects.
    Show { value: Expr },
    /// `ref={handle}`: stores the element's node in a `NodeRef`.
    Ref { value: Expr },
    /// `can:action.mode={resource}`: shows or enables the element by an access check.
    Can {
        action: String,
        modifiers: Vec<String>,
        resource: Expr,
    },
    /// `use:directive={value}`: attaches a `Directive` to the element.
    Use { directive: Ident, value: Expr },
}

impl Parse for Template {
    fn parse(input: ParseStream) -> Result<Self> {
        let root = input.parse::<Node>()?;
        if !input.is_empty() {
            return Err(input.error("view! takes exactly one root node"));
        }
        Ok(Template { root })
    }
}

impl Parse for Node {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(Token![<]) {
            return Ok(Node::Element(parse_element(input)?));
        }
        if input.peek(LitStr) {
            return Ok(Node::Text(input.parse()?));
        }
        if input.peek(syn::token::Brace) {
            return Ok(Node::Dynamic(parse_braced(input)?));
        }
        Err(input.error("expected an element, a string literal, or `{expr}`"))
    }
}

fn parse_braced(input: ParseStream) -> Result<Expr> {
    let content;
    braced!(content in input);
    let expr = content.parse::<Expr>()?;
    if !content.is_empty() {
        return Err(content.error("expected a single expression inside `{}`"));
    }
    Ok(expr)
}

fn parse_element(input: ParseStream) -> Result<Element> {
    input.parse::<Token![<]>()?;
    let tag = parse_tag(input)?;

    let mut attrs = Vec::new();
    while !input.peek(Token![>]) && !input.peek(Token![/]) {
        attrs.push(parse_attr(input)?);
    }

    if input.peek(Token![/]) {
        input.parse::<Token![/]>()?;
        input.parse::<Token![>]>()?;
        return Ok(Element {
            tag,
            attrs,
            children: Vec::new(),
        });
    }
    input.parse::<Token![>]>()?;

    if !tag.custom && crate::catalogue::is_void_element(&tag.name) {
        return Err(Error::new(
            tag.span,
            format!(
                "void element `{}` must be self-closing; write `<{} />`",
                tag.name, tag.name
            ),
        ));
    }

    let mut children = Vec::new();
    loop {
        if input.is_empty() {
            return Err(Error::new(
                tag.span,
                format!("missing closing tag for `<{}>`", tag.name),
            ));
        }
        if input.peek(Token![<]) && input.peek2(Token![/]) {
            break;
        }
        children.push(input.parse::<Node>()?);
    }

    input.parse::<Token![<]>()?;
    input.parse::<Token![/]>()?;
    let closing = parse_tag(input)?;
    if closing.name != tag.name || closing.custom != tag.custom {
        return Err(Error::new(
            closing.span,
            format!(
                "closing tag `</{}>` does not match `<{}>`",
                closing.name, tag.name
            ),
        ));
    }
    input.parse::<Token![>]>()?;

    Ok(Element {
        tag,
        attrs,
        children,
    })
}

fn parse_tag(input: ParseStream) -> Result<Tag> {
    let first = input.call(Ident::parse_any)?;
    let span = first.span();
    if first == "custom" && input.peek(Token![:]) {
        input.parse::<Token![:]>()?;
        let (name, _) = parse_name(input)?;
        if !name.contains('-') {
            return Err(Error::new(
                span,
                format!("custom element `custom:{name}` must contain a hyphen"),
            ));
        }
        return Ok(Tag {
            name,
            span,
            custom: true,
        });
    }
    Ok(Tag {
        name: first.unraw().to_string(),
        span,
        custom: false,
    })
}

/// Parses a name made of identifiers joined by hyphens, such as `aria-label`.
fn parse_name(input: ParseStream) -> Result<(String, Span)> {
    let first = input.call(Ident::parse_any)?;
    let span = first.span();
    let mut name = first.unraw().to_string();
    while input.peek(Token![-]) {
        input.parse::<Token![-]>()?;
        let part = input.call(Ident::parse_any)?;
        name.push('-');
        name.push_str(&part.unraw().to_string());
    }
    Ok((name, span))
}

/// Parses `.prevent`, `.stop`, `.once`, and `.passive` after an event name. Only `on:` takes them.
fn parse_modifiers(input: ParseStream, directive: &str, span: Span) -> Result<Vec<String>> {
    let mut modifiers = Vec::new();
    while input.peek(Token![.]) {
        input.parse::<Token![.]>()?;
        let (modifier, modifier_span) = parse_name(input)?;
        let allowed: &[&str] = match directive {
            "on" => &["prevent", "stop", "once", "passive"],
            "can" => &["hide", "disable"],
            _ => {
                return Err(Error::new(
                    modifier_span,
                    format!("`{directive}:` does not take modifiers"),
                ));
            }
        };
        if directive == "can" && !allowed.contains(&modifier.as_str()) {
            return Err(Error::new(
                modifier_span,
                format!("unknown modifier `.{modifier}`; expected `.hide` or `.disable`"),
            ));
        }
        if !allowed.contains(&modifier.as_str()) {
            return Err(Error::new(
                modifier_span,
                format!(
                    "unknown modifier `.{modifier}`; expected `.prevent`, `.stop`, `.once` or \
                     `.passive`"
                ),
            ));
        }
        if modifiers.contains(&modifier) {
            return Err(Error::new(
                modifier_span,
                format!("duplicate modifier `.{modifier}`"),
            ));
        }
        modifiers.push(modifier);
    }
    if modifiers.iter().any(|m| m == "passive") && modifiers.iter().any(|m| m == "prevent") {
        return Err(Error::new(
            span,
            "`.passive` and `.prevent` cannot be combined: a passive listener never prevents the default",
        ));
    }
    Ok(modifiers)
}

fn parse_attr(input: ParseStream) -> Result<Attr> {
    let (name, span) = parse_name(input)?;

    if input.peek(Token![:]) {
        input.parse::<Token![:]>()?;
        let (sub, _) = parse_name(input)?;
        let modifiers = parse_modifiers(input, &name, span)?;
        input.parse::<Token![=]>()?;
        let kind = match name.as_str() {
            "on" => {
                check_lowercase(&sub, span)?;
                AttrKind::Listener {
                    event: sub,
                    modifiers,
                    handler: parse_value_expr(input, "on:")?,
                }
            }
            "class" => AttrKind::Class {
                name: sub,
                value: parse_value_expr(input, "class:")?,
            },
            "model" => {
                if sub != "value" {
                    return Err(Error::new(
                        span,
                        format!("`model:` only supports `value`, found `{sub}`"),
                    ));
                }
                AttrKind::Model {
                    value: parse_value_expr(input, "model:")?,
                }
            }
            "can" => AttrKind::Can {
                action: sub,
                modifiers,
                resource: parse_value_expr(input, "can:")?,
            },
            "style" => AttrKind::Style {
                property: sub,
                value: parse_value_expr(input, "style:")?,
            },
            "use" => AttrKind::Use {
                directive: syn::parse_str::<Ident>(&sub).map_err(|_| {
                    Error::new(
                        span,
                        format!("`use:` needs a Rust identifier, found `{sub}`"),
                    )
                })?,
                value: parse_value_expr(input, "use:")?,
            },
            _ => {
                return Err(Error::new(
                    span,
                    format!(
                        "unknown directive `{name}:`; expected `on:`, `class:`, `model:`, \
                         `style:`, `can:` or `use:`"
                    ),
                ));
            }
        };
        return Ok(Attr { kind });
    }

    check_lowercase(&name, span)?;
    if !input.peek(Token![=]) {
        return Ok(Attr {
            kind: AttrKind::Static {
                name,
                value: String::new(),
            },
        });
    }
    input.parse::<Token![=]>()?;

    if name == "show" || name == "ref" {
        let value = parse_value_expr(input, &format!("{name}="))?;
        let kind = if name == "show" {
            AttrKind::Show { value }
        } else {
            AttrKind::Ref { value }
        };
        return Ok(Attr { kind });
    }

    let kind = if input.peek(LitStr) {
        let value: LitStr = input.parse()?;
        AttrKind::Static {
            name,
            value: value.value(),
        }
    } else {
        AttrKind::Dynamic {
            name,
            value: parse_value_expr(input, "")?,
        }
    };
    Ok(Attr { kind })
}

/// Parses a value that must be braced or a bare path. The `=` must already be consumed.
fn parse_value_expr(input: ParseStream, prefix: &str) -> Result<Expr> {
    if input.peek(syn::token::Brace) {
        return parse_braced(input);
    }
    if input.peek(LitStr) {
        return Err(input.error(format!(
            "`{prefix}` directives take `{{expr}}` or a path, not a string"
        )));
    }
    let path: syn::Path = input.parse()?;
    Ok(Expr::Path(ExprPath {
        attrs: Vec::new(),
        qself: None,
        path,
    }))
}

fn check_lowercase(name: &str, span: Span) -> Result<()> {
    let valid = name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if valid && !name.is_empty() {
        Ok(())
    } else {
        Err(Error::new(
            span,
            format!("attribute name `{name}` must be lowercase HTML (letters, digits, hyphens)"),
        ))
    }
}
