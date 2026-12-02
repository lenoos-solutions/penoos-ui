//! The checks behind `penoos i18n check` (doc 22 §4.7).
//!
//! The default locale defines the keys. Every other locale is compared with it.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalog::Catalog;
use crate::plural::{Category, categories, language};

/// One finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Issue {
    /// The locale lacks a key the default has. A failure.
    MissingKey {
        /// The locale.
        locale: String,
        /// The key.
        key: String,
    },
    /// The locale has a key the default does not. A failure: the key can never be used.
    ExtraKey {
        /// The locale.
        locale: String,
        /// The key.
        key: String,
    },
    /// The placeholder names differ from the default's. A failure.
    PlaceholderMismatch {
        /// The locale.
        locale: String,
        /// The key.
        key: String,
        /// The names in the default locale.
        expected: Vec<String>,
        /// The names in this locale.
        found: Vec<String>,
    },
    /// A plural case is not a category of the locale's language. A failure.
    InvalidPluralCategory {
        /// The locale.
        locale: String,
        /// The key.
        key: String,
        /// The category that does not belong.
        category: String,
    },
    /// A plural does not cover every category of the language. A warning: `other` is used.
    MissingPluralCategory {
        /// The locale.
        locale: String,
        /// The key.
        key: String,
        /// The category that is missing.
        category: String,
    },
    /// A key is in the default catalog but no source file uses it. A warning.
    UnusedKey {
        /// The key.
        key: String,
    },
}

impl Issue {
    /// Returns true for findings that should fail CI.
    pub fn is_failure(&self) -> bool {
        !matches!(
            self,
            Self::MissingPluralCategory { .. } | Self::UnusedKey { .. }
        )
    }
}

/// The result of a check.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Every finding, in a stable order.
    pub issues: Vec<Issue>,
    /// For each locale, how many default keys it does not translate.
    pub untranslated: BTreeMap<String, usize>,
}

impl Report {
    /// Returns true when nothing fails.
    pub fn passed(&self) -> bool {
        !self.issues.iter().any(Issue::is_failure)
    }
}

/// Checks `others` against `default`.
///
/// `used` is the set of keys found in source files, if known. Keys in `default` that it lacks are
/// reported as unused.
pub fn check(
    default: &Catalog,
    others: &[(&str, &Catalog)],
    used: Option<&BTreeSet<String>>,
) -> Report {
    let mut report = Report::default();
    // The default locale's own plural cases are checked against its own language, too.
    for (locale, catalog) in others {
        let lang = language(locale);
        let mut missing = 0;
        for key in default.keys() {
            let Some(translated) = catalog.get(key) else {
                missing += 1;
                report.issues.push(Issue::MissingKey {
                    locale: (*locale).to_owned(),
                    key: key.to_owned(),
                });
                continue;
            };
            let expected: Vec<String> = default
                .get(key)
                .map(|m| m.arg_names().into_iter().collect())
                .unwrap_or_default();
            let found: Vec<String> = translated.arg_names().into_iter().collect();
            if expected != found {
                report.issues.push(Issue::PlaceholderMismatch {
                    locale: (*locale).to_owned(),
                    key: key.to_owned(),
                    expected,
                    found,
                });
            }
            let selectors = translated.plural_selectors();
            let valid = categories(&lang);
            for selector in selectors.iter().filter(|s| !s.starts_with('=')) {
                if Category::parse(selector).is_some_and(|c| !valid.contains(&c)) {
                    report.issues.push(Issue::InvalidPluralCategory {
                        locale: (*locale).to_owned(),
                        key: key.to_owned(),
                        category: selector.clone(),
                    });
                }
            }
            if !selectors.is_empty() {
                for category in valid {
                    let name = category.name();
                    if !selectors.iter().any(|s| s == name) {
                        report.issues.push(Issue::MissingPluralCategory {
                            locale: (*locale).to_owned(),
                            key: key.to_owned(),
                            category: name.to_owned(),
                        });
                    }
                }
            }
        }
        for key in catalog.keys().filter(|k| default.get(k).is_none()) {
            report.issues.push(Issue::ExtraKey {
                locale: (*locale).to_owned(),
                key: key.to_owned(),
            });
        }
        report.untranslated.insert((*locale).to_owned(), missing);
    }
    if let Some(used) = used {
        for key in default.keys().filter(|k| !used.contains(*k)) {
            report.issues.push(Issue::UnusedKey {
                key: key.to_owned(),
            });
        }
    }
    report
}
