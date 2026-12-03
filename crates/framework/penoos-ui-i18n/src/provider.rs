//! The locale provider: the current locale as a signal, catalogs per locale, and `t`.
//!
//! `t` reads the locale signal and a catalog revision, so a view that calls it updates when the
//! locale changes or a catalog finishes loading, without a remount. Lookup follows the fallback
//! chain (`fa-IR`, then `fa`, then the default). A key that no catalog has is reported once and
//! shows nothing in production, and `[missing: key]` in development: a raw key is never shown to
//! a user.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use penoos_ui_providers::{Provider, install, nearest};
use penoos_ui_reactive::Signal;

use crate::catalog::Catalog;
use crate::locale::{Direction, direction, fallback_chain, normalize};
use crate::message::Args;

/// Why a locale could not be set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocaleError {
    /// The tag is not a valid locale tag.
    Invalid(String),
    /// The locale is not one the app supports.
    Unsupported(String),
}

impl std::fmt::Display for LocaleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(t) => write!(f, "`{t}` is not a locale tag"),
            Self::Unsupported(t) => write!(f, "locale `{t}` is not supported"),
        }
    }
}

impl std::error::Error for LocaleError {}

/// What `t` reports to the app's logger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Report {
    /// No catalog in the chain has the key.
    Missing {
        /// The key.
        key: String,
        /// The locale that was asked for.
        locale: String,
    },
    /// The key was found, but the message could not be formatted with the arguments given.
    Format {
        /// The key.
        key: String,
        /// The reason.
        reason: String,
    },
}

type Logger = Rc<dyn Fn(&Report)>;

struct Inner {
    default: String,
    supported: Vec<String>,
    locale: Signal<String>,
    direction: Signal<Direction>,
    revision: Signal<u64>,
    catalogs: RefCell<HashMap<String, Vec<Catalog>>>,
    reported: RefCell<HashSet<(String, String)>>,
    logger: RefCell<Option<Logger>>,
    dev: Cell<bool>,
}

/// The localization provider. Clones share state.
#[derive(Clone)]
pub struct LocaleProvider {
    inner: Rc<Inner>,
}

impl Provider for LocaleProvider {}

impl LocaleProvider {
    /// A provider for `supported` locales that starts in `default`. `default` is added to the
    /// supported list when it is not there.
    ///
    /// # Errors
    ///
    /// Returns [`LocaleError::Invalid`] when a tag is not valid.
    pub fn new(supported: &[&str], default: &str) -> Result<Self, LocaleError> {
        let norm = |t: &str| normalize(t).ok_or_else(|| LocaleError::Invalid(t.to_owned()));
        let default = norm(default)?;
        let mut list = vec![default.clone()];
        for tag in supported {
            let tag = norm(tag)?;
            if !list.contains(&tag) {
                list.push(tag);
            }
        }
        Ok(Self {
            inner: Rc::new(Inner {
                direction: Signal::new(direction(&default)),
                locale: Signal::new(default.clone()),
                default,
                supported: list,
                revision: Signal::new(0),
                catalogs: RefCell::new(HashMap::new()),
                reported: RefCell::new(HashSet::new()),
                logger: RefCell::new(None),
                dev: Cell::new(false),
            }),
        })
    }

    /// A provider for tests: English only, in development mode.
    pub fn fake() -> Self {
        let provider = Self::new(&["en"], "en").expect("`en` is a valid tag");
        provider.set_dev(true);
        provider
    }

    /// Installs this provider in the current scope.
    ///
    /// # Errors
    ///
    /// Returns the context error when there is no owner scope.
    pub fn install(&self) -> Result<(), penoos_ui_reactive::ReactiveError> {
        install(self)
    }

    /// In development a missing key shows `[missing: key]`. In production it shows nothing.
    pub fn set_dev(&self, dev: bool) {
        self.inner.dev.set(dev);
    }

    /// Sends missing-key and format reports to `logger`. Each key is reported once per locale.
    pub fn set_logger(&self, logger: impl Fn(&Report) + 'static) {
        *self.inner.logger.borrow_mut() = Some(Rc::new(logger));
    }

    /// The supported locales, default first.
    pub fn supported(&self) -> &[String] {
        &self.inner.supported
    }

    /// The default locale.
    pub fn default_locale(&self) -> &str {
        &self.inner.default
    }

    /// The current locale. Reading it in an effect subscribes to changes.
    pub fn locale(&self) -> String {
        self.inner.locale.get()
    }

    /// The current writing direction. Reading it in an effect subscribes to changes.
    pub fn direction(&self) -> Direction {
        self.inner.direction.get()
    }

    /// Switches the locale. `tag` may be more specific than a supported locale (`en-GB` selects
    /// `en` when only `en` is supported).
    ///
    /// # Errors
    ///
    /// Returns [`LocaleError`] when the tag is invalid or no supported locale matches it.
    pub fn set_locale(&self, tag: &str) -> Result<(), LocaleError> {
        let norm = normalize(tag).ok_or_else(|| LocaleError::Invalid(tag.to_owned()))?;
        let chosen = fallback_chain(&norm, "")
            .into_iter()
            .find(|candidate| self.inner.supported.contains(candidate))
            .ok_or_else(|| LocaleError::Unsupported(norm.clone()))?;
        self.inner.direction.set(direction(&chosen));
        self.inner.locale.set(chosen);
        Ok(())
    }

    /// Adds a catalog for `locale`. Namespaces are separate catalogs, searched in the order
    /// they were added. Readers of `t` update, so a lazily loaded namespace appears when it arrives.
    ///
    /// # Errors
    ///
    /// Returns [`LocaleError`] when the locale is not supported.
    pub fn add_catalog(&self, locale: &str, catalog: Catalog) -> Result<(), LocaleError> {
        let norm = normalize(locale).ok_or_else(|| LocaleError::Invalid(locale.to_owned()))?;
        if !self.inner.supported.contains(&norm) {
            return Err(LocaleError::Unsupported(norm));
        }
        self.inner
            .catalogs
            .borrow_mut()
            .entry(norm)
            .or_default()
            .push(catalog);
        self.inner.revision.update(|n| *n += 1);
        Ok(())
    }

    /// Looks up `key` and formats it with `args`.
    pub fn t(&self, key: &str, args: &Args) -> String {
        let locale = self.inner.locale.get();
        let _ = self.inner.revision.get();
        let chain = fallback_chain(&locale, &self.inner.default);
        let found = {
            let catalogs = self.inner.catalogs.borrow();
            chain.iter().find_map(|tag| {
                let list = catalogs.get(tag)?;
                list.iter()
                    .find_map(|catalog| catalog.get(key))
                    .map(|message| (tag.clone(), message.clone()))
            })
        };
        match found {
            Some((tag, message)) => match message.format(&tag, args) {
                Ok(text) => text,
                Err(error) => {
                    self.report(
                        &locale,
                        Report::Format {
                            key: key.to_owned(),
                            reason: error.to_string(),
                        },
                    );
                    self.placeholder(key)
                }
            },
            None => {
                self.report(
                    &locale,
                    Report::Missing {
                        key: key.to_owned(),
                        locale: locale.clone(),
                    },
                );
                self.placeholder(key)
            }
        }
    }

    fn placeholder(&self, key: &str) -> String {
        if self.inner.dev.get() {
            format!("[missing: {key}]")
        } else {
            String::new()
        }
    }

    fn report(&self, locale: &str, report: Report) {
        let key = match &report {
            Report::Missing { key, .. } | Report::Format { key, .. } => key.clone(),
        };
        if !self
            .inner
            .reported
            .borrow_mut()
            .insert((locale.to_owned(), key))
        {
            return;
        }
        let logger = self.inner.logger.borrow().clone();
        if let Some(logger) = logger {
            logger(&report);
        }
    }
}

/// The nearest locale provider, or `None` when none is installed.
pub fn use_i18n() -> Option<LocaleProvider> {
    nearest::<LocaleProvider>()
}
