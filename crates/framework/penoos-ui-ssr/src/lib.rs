//! Server-side rendering for Penoos UI.
//!
//! - [`SsrRenderer`] implements the `penoos-ui-view` renderer over an in-memory tree and writes
//!   escaped HTML, so `view!` code renders on the server unchanged.
//! - [`render_to_string`] builds a view inside its own reactive scope, writes it, and disposes
//!   the scope, so a request leaves nothing behind.
//! - [`Document`] wraps the rendered app in a page with the head, serialized loader data, and
//!   scripts. [`Document::parts`] separates the shell from the tail for streaming.
//! - [`escape`] holds the escaping and validation rules for text, attributes, URLs, and JSON
//!   embedded in a script element.
//!
//! The crate depends on no HTTP framework. A server adapter calls it with a request's route.
//!
//! ```
//! use penoos_ui_ssr::render_to_string;
//! use penoos_ui_view::{append_child, create_element, create_text};
//!
//! let page = render_to_string(|r| {
//!     let p = create_element(r, "p");
//!     append_child(r, &p, &create_text(r, "1 < 2"));
//!     p
//! });
//! assert_eq!(page.html, "<p>1 &lt; 2</p>");
//! ```

mod document;
pub mod escape;
mod renderer;

pub use document::{APP_ID, DATA_ID, Document, DocumentError};
pub use renderer::{SsrNode, SsrRenderer};

use penoos_ui_reactive::Scope;
use penoos_ui_view::{Shared, mount};

/// The result of a server render.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    /// The HTML of the view.
    pub html: String,
    /// What the renderer refused to write, such as `on*` attributes and script URLs.
    pub warnings: Vec<String>,
}

/// Renders `build` to HTML.
///
/// The view is built inside a fresh reactive scope that is disposed afterwards, and queued
/// `on_mount` hooks are dropped, because they run in the browser. A panic in `build`
/// propagates after the scope is disposed.
pub fn render_to_string<F>(build: F) -> Rendered
where
    F: FnOnce(&Shared<SsrRenderer>) -> SsrNode,
{
    /// Disposes the scope when it goes out of scope, including while a panic unwinds.
    struct Disposer(Option<Scope>);
    impl Drop for Disposer {
        fn drop(&mut self) {
            if let Some(scope) = self.0.take() {
                scope.dispose();
            }
        }
    }

    let guard = Disposer(Some(Scope::new()));
    let scope = guard.0.as_ref().expect("the scope is set until drop");
    scope.run(|| {
        let mounted = mount(build, SsrRenderer::new());
        mounted.discard_mount_hooks();
        let renderer = mounted.renderer.borrow();
        Rendered {
            html: renderer.to_html(mounted.root),
            warnings: renderer.warnings().to_vec(),
        }
    })
}
