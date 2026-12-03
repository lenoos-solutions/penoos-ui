//! Progressive web app output for Penoos UI (doc 06 §5).
//!
//! - [`Manifest`] builds a validated `manifest.webmanifest`.
//! - [`register_js`] writes the small page script that registers the worker, announces a waiting
//!   update, applies it on request, and keeps the install prompt.
//! - [`ServiceWorker`] generates `sw.js` with a precache list, caching strategies per path, an
//!   offline page, an app shell, and an update flow that waits for the page.
//!
//! Both are generated at build time from typed values, so a typo is an error in the build and
//! not a silent failure in the browser. The service worker is tested by running the generated
//! file in Node against a small model of the service worker environment.
//!
//! ```
//! use penoos_ui_pwa::{Icon, Manifest, Match, ServiceWorker, Strategy};
//!
//! let manifest = Manifest::new("Notes", "#0b6e4f", "#ffffff")
//!     .icon(Icon::png("icons/192.png", 192))
//!     .icon(Icon::png("icons/512.png", 512));
//! assert!(manifest.to_json().unwrap().contains("\"display\":\"standalone\""));
//!
//! let worker = ServiceWorker::new("notes")
//!     .precache("/", "r1")
//!     .precache("/offline.html", "r1")
//!     .offline_page("/offline.html")
//!     .rule(Match::Prefix, "/api/", Strategy::NetworkFirst);
//! assert!(worker.to_js().unwrap().contains("PRECACHE_URLS"));
//! ```

mod manifest;
mod register;
mod sw;

pub use manifest::{Display, Icon, Manifest, ManifestError, Purpose};
pub use register::register_js;
pub use sw::{Match, Precache, Rule, ServiceWorker, Strategy, SwError};
