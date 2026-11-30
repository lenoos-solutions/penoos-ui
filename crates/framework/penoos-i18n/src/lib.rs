//! Localization for Penoos UI (doc 22 §4).
//!
//! - [`Message`] parses a subset of ICU MessageFormat: placeholders, `plural`, `select`, and
//!   typed tags. Plural categories follow CLDR ([`plural`]).
//! - [`Catalog`] reads messages from TOML, and [`typed_keys`] writes constants for them.
//! - [`locale`] normalizes tags, builds fallback chains, reads `Accept-Language`, and resolves
//!   the locale from the user, the URL, a cookie, the header, and the browser, in that order.
//! - [`LocaleProvider`] holds the locale as a signal, so [`t!`] bindings update without a
//!   remount. A missing key is reported once and never shown as a raw key.
//! - [`check`](check::check) is the engine of `penoos i18n check`.
//!
//! Numbers and dates are not formatted here: the web target uses `Intl`, and native targets use
//! the opt-in ICU4X formatter (OQ-I18N-01).
//!
//! ```
//! use penoos_i18n::{t, Catalog, LocaleProvider};
//!
//! let i18n = LocaleProvider::new(&["en", "fa"], "en").unwrap();
//! i18n.add_catalog("en", Catalog::from_toml(
//!     "\"posts.count\" = \"{count, plural, one {# post} other {# posts}}\"",
//! ).unwrap()).unwrap();
//! assert_eq!(t!(i18n, "posts.count", count = 1), "1 post");
//! assert_eq!(t!(i18n, "posts.count", count = 3), "3 posts");
//! ```

mod catalog;
pub mod check;
pub mod locale;
mod message;
pub mod plural;
mod provider;

pub use catalog::{typed_keys, Catalog, CatalogError};
pub use locale::{Direction, Sources};
pub use message::{Arg, Args, Chunk, FormatError, Message, MessageError, Node};
pub use provider::{use_i18n, LocaleError, LocaleProvider, Report};

/// Looks up a message and formats it: `t!(i18n, "posts.count", count = n)`.
///
/// Argument values are anything that converts to [`Arg`]: strings and numbers.
#[macro_export]
macro_rules! t {
    ($i18n:expr, $key:expr $(, $name:ident = $value:expr)* $(,)?) => {
        $i18n.t($key, &$crate::Args::new()$(.with(stringify!($name), $value))*)
    };
}
