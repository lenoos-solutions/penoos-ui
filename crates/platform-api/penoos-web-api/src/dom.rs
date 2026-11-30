//! Minimal DOM access: lookup, creation, text, attributes, and classes.
//!
//! The surface is small on purpose. Use [`Element::raw`] for anything it does not cover.

use wasm_bindgen::JsCast;

use crate::error::WebError;

/// Returns the active document.
pub fn document() -> Result<web_sys::Document, WebError> {
    web_sys::window()
        .ok_or(WebError::Missing("window"))?
        .document()
        .ok_or(WebError::Missing("document"))
}

/// Returns the document's `<body>` element.
pub fn body() -> Result<Element, WebError> {
    let raw = document()?.body().ok_or(WebError::Missing("body"))?;
    Ok(Element {
        raw: raw.unchecked_into(),
    })
}

/// Returns the first element matching `selector`, or `None`.
///
/// # Errors
///
/// Returns [`WebError::Js`] when the selector is invalid.
pub fn query(selector: &str) -> Result<Option<Element>, WebError> {
    let found = document()?
        .query_selector(selector)
        .map_err(WebError::from_js)?;
    Ok(found.map(|raw| Element { raw }))
}

/// A DOM element with the text, attribute, and class operations components need.
#[derive(Debug, Clone)]
pub struct Element {
    raw: web_sys::Element,
}

impl Element {
    /// Creates a detached element with the given tag name.
    pub fn create(tag: &str) -> Result<Self, WebError> {
        let raw = document()?.create_element(tag).map_err(WebError::from_js)?;
        Ok(Self { raw })
    }

    /// Returns the underlying `web_sys` element.
    pub fn raw(&self) -> &web_sys::Element {
        &self.raw
    }

    /// Returns the element's text content.
    pub fn text(&self) -> Option<String> {
        self.raw.text_content()
    }

    /// Replaces the element's children with a single text node.
    pub fn set_text(&self, text: &str) {
        self.raw.set_text_content(Some(text));
    }

    /// Returns the value of an attribute, if present.
    pub fn attribute(&self, name: &str) -> Option<String> {
        self.raw.get_attribute(name)
    }

    /// Sets an attribute.
    pub fn set_attribute(&self, name: &str, value: &str) -> Result<(), WebError> {
        self.raw
            .set_attribute(name, value)
            .map_err(WebError::from_js)
    }

    /// Removes an attribute. Removing a missing attribute is not an error.
    pub fn remove_attribute(&self, name: &str) -> Result<(), WebError> {
        self.raw.remove_attribute(name).map_err(WebError::from_js)
    }

    /// Adds a class name.
    pub fn add_class(&self, class: &str) -> Result<(), WebError> {
        self.raw
            .class_list()
            .add_1(class)
            .map_err(WebError::from_js)
    }

    /// Removes a class name.
    pub fn remove_class(&self, class: &str) -> Result<(), WebError> {
        self.raw
            .class_list()
            .remove_1(class)
            .map_err(WebError::from_js)
    }

    /// Returns `true` when the element has the class name.
    pub fn has_class(&self, class: &str) -> bool {
        self.raw.class_list().contains(class)
    }

    /// Appends `child` as the last child of this element.
    pub fn append_child(&self, child: &Element) -> Result<(), WebError> {
        self.raw
            .append_child(&child.raw)
            .map(|_| ())
            .map_err(WebError::from_js)
    }

    /// Removes the element from the document. Removing a detached element does nothing.
    pub fn remove(&self) {
        self.raw.remove();
    }
}
