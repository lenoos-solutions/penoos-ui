//! Command line parsing: a command, positional arguments, and `--flag value` options.
//!
//! It reads only what the commands declare, so a typo in a flag is an error and not ignored.

use std::collections::BTreeMap;

/// Parsed arguments of one command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    /// Words that are not options, in order.
    pub positional: Vec<String>,
    options: BTreeMap<String, Option<String>>,
}

/// A problem with the arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgError(pub String);

impl std::fmt::Display for ArgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ArgError {}

/// What a command accepts.
pub struct Spec<'a> {
    /// Options that take a value, such as `--out`.
    pub valued: &'a [&'a str],
    /// Options without a value, such as `--force`.
    pub flags: &'a [&'a str],
}

impl Args {
    /// Parses `raw` against `spec`.
    ///
    /// # Errors
    ///
    /// Returns an [`ArgError`] for an unknown option, a valued option without a value, a flag
    /// with a value, or a repeated option.
    pub fn parse(raw: &[String], spec: &Spec<'_>) -> Result<Self, ArgError> {
        let mut args = Self::default();
        let mut iter = raw.iter();
        while let Some(word) = iter.next() {
            let Some(name) = word.strip_prefix("--") else {
                args.positional.push(word.clone());
                continue;
            };
            let (name, inline) = match name.split_once('=') {
                Some((n, v)) => (n, Some(v.to_owned())),
                None => (name, None),
            };
            if args.options.contains_key(name) {
                return Err(ArgError(format!("`--{name}` is given twice")));
            }
            if spec.flags.contains(&name) {
                if inline.is_some() {
                    return Err(ArgError(format!("`--{name}` takes no value")));
                }
                args.options.insert(name.to_owned(), None);
            } else if spec.valued.contains(&name) {
                let value = match inline {
                    Some(v) => v,
                    None => iter
                        .next()
                        .filter(|v| !v.starts_with("--"))
                        .cloned()
                        .ok_or_else(|| ArgError(format!("`--{name}` needs a value")))?,
                };
                args.options.insert(name.to_owned(), Some(value));
            } else {
                return Err(ArgError(format!("unknown option `--{name}`")));
            }
        }
        Ok(args)
    }

    /// The value of a valued option.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.options.get(name).and_then(|v| v.as_deref())
    }

    /// Returns true when a flag was given.
    pub fn flag(&self, name: &str) -> bool {
        self.options.contains_key(name)
    }
}
