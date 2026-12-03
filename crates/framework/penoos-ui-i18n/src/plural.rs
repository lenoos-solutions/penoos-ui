//! CLDR plural categories for the languages Penoos UI ships rules for.
//!
//! Only integer counts have exact rules here. A count with a fractional part is `other`, which
//! is what CLDR gives for English and most languages; French, Portuguese, and Persian also give
//! `one` for 0 to 1.99 but this crate treats such counts as `other` until the number formatter
//! lands. Unknown languages use the English rules.

/// A plural category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    /// Zero (Arabic).
    Zero,
    /// One.
    One,
    /// Two (Arabic, Hebrew).
    Two,
    /// A few (Arabic, Russian).
    Few,
    /// Many (Arabic, Russian).
    Many,
    /// Everything else. Every language has it.
    Other,
}

impl Category {
    /// The name used in messages: `zero`, `one`, `two`, `few`, `many`, or `other`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::One => "one",
            Self::Two => "two",
            Self::Few => "few",
            Self::Many => "many",
            Self::Other => "other",
        }
    }

    /// Reads a category name.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "zero" => Self::Zero,
            "one" => Self::One,
            "two" => Self::Two,
            "few" => Self::Few,
            "many" => Self::Many,
            "other" => Self::Other,
            _ => return None,
        })
    }
}

/// The primary language subtag of a locale tag, lower-cased: `fa-IR` gives `fa`.
pub fn language(tag: &str) -> String {
    tag.split(['-', '_'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// The categories a language uses, in order. A message for the language should cover them all.
pub fn categories(lang: &str) -> &'static [Category] {
    use Category::{Few, Many, One, Other, Two, Zero};
    match language(lang).as_str() {
        "ar" => &[Zero, One, Two, Few, Many, Other],
        "ru" | "uk" | "pl" => &[One, Few, Many, Other],
        "he" => &[One, Two, Other],
        "ja" | "zh" | "ko" | "vi" | "th" | "id" | "ms" => &[Other],
        _ => &[One, Other],
    }
}

/// The plural category of `n` in `lang`.
pub fn category(lang: &str, n: f64) -> Category {
    use Category::{Few, Many, One, Other, Two, Zero};
    if !n.is_finite() || n < 0.0 || n.fract() != 0.0 {
        return Other;
    }
    // Counts beyond 2^53 are not exact in f64, and no message needs them.
    let i = n as u64;
    match language(lang).as_str() {
        "ar" => match i {
            0 => Zero,
            1 => One,
            2 => Two,
            _ => match i % 100 {
                3..=10 => Few,
                11..=99 => Many,
                _ => Other,
            },
        },
        "ru" | "uk" => {
            if i % 10 == 1 && i % 100 != 11 {
                One
            } else if (2..=4).contains(&(i % 10)) && !(12..=14).contains(&(i % 100)) {
                Few
            } else {
                Many
            }
        }
        "pl" => {
            if i == 1 {
                One
            } else if (2..=4).contains(&(i % 10)) && !(12..=14).contains(&(i % 100)) {
                Few
            } else {
                Many
            }
        }
        "he" => match i {
            1 => One,
            2 => Two,
            _ => Other,
        },
        "fr" | "pt" => {
            if i <= 1 {
                One
            } else {
                Other
            }
        }
        "fa" => {
            if i <= 1 {
                One
            } else {
                Other
            }
        }
        "ja" | "zh" | "ko" | "vi" | "th" | "id" | "ms" => Other,
        _ => {
            if i == 1 {
                One
            } else {
                Other
            }
        }
    }
}
