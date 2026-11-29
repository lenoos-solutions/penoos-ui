//! The service worker generator.
//!
//! [`ServiceWorker::to_js`] writes a self-contained `sw.js`:
//!
//! - **Precache**: the listed files are cached at install. If any file fails, the whole install
//!   fails, so a worker never runs with a half-filled cache.
//! - **Update flow**: a new worker waits instead of taking over. The page asks it to take over
//!   with `postMessage({ type: "SKIP_WAITING" })`, usually after the user agrees, so a running
//!   session is not swapped under the user. Old caches are deleted when the new worker activates.
//! - **Navigations**: network first. Offline, the exact page from the cache, then the app shell,
//!   then the offline page.
//! - **Strategies per path**: `cache-first`, `network-first`, `stale-while-revalidate`, or
//!   `network-only`, matched by prefix, suffix, or exact path.
//! - **Safety**: only same-origin `GET` requests are handled. Server function paths are never
//!   cached. Only complete, same-origin, cacheable responses are stored (no errors, no opaque
//!   responses, nothing marked `no-store`). The runtime cache is capped.
//!
//! All text that goes into the file passes through the JSON encoder, so no value can end its
//! string and add code.

use std::fmt;

use penoos_json::{to_json_string, Value};

/// How a request is answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// The cache first, the network when it misses. For files that never change.
    CacheFirst,
    /// The network first, the cache when offline. For data that should be fresh.
    NetworkFirst,
    /// The cache at once, and a refresh in the background. For files where speed beats freshness.
    StaleWhileRevalidate,
    /// The network only. The worker does not touch the request.
    NetworkOnly,
}

impl Strategy {
    fn as_str(self) -> &'static str {
        match self {
            Self::CacheFirst => "cache-first",
            Self::NetworkFirst => "network-first",
            Self::StaleWhileRevalidate => "stale-while-revalidate",
            Self::NetworkOnly => "network-only",
        }
    }
}

/// How a rule matches a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    /// The path starts with the value.
    Prefix,
    /// The path ends with the value, such as `.woff2`.
    Suffix,
    /// The path equals the value.
    Exact,
}

impl Match {
    fn as_str(self) -> &'static str {
        match self {
            Self::Prefix => "prefix",
            Self::Suffix => "suffix",
            Self::Exact => "exact",
        }
    }
}

/// A caching rule for runtime requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// How `value` is compared with the path.
    pub kind: Match,
    /// The text to compare.
    pub value: String,
    /// What to do on a match.
    pub strategy: Strategy,
}

/// A file to cache at install, and the revision that identifies its content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Precache {
    /// The absolute path, such as `/app.3f2a1b9c.js`.
    pub url: String,
    /// A hash or version of the content. A changed revision makes a new cache.
    pub revision: String,
}

/// What is wrong with a service worker configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwError(pub Vec<String>);

impl fmt::Display for SwError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid service worker: {}", self.0.join("; "))
    }
}

impl std::error::Error for SwError {}

/// The service worker configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceWorker {
    /// Names the caches together with the content revisions.
    pub name: String,
    /// Files cached at install.
    pub precache: Vec<Precache>,
    /// Rules for runtime requests, checked in order.
    pub rules: Vec<Rule>,
    /// The page shown for a navigation that fails and is not cached.
    pub offline_page: Option<String>,
    /// The app shell served for any navigation when offline, for a single-page app.
    pub app_shell: Option<String>,
    /// The path prefixes that are never cached, such as server functions.
    pub never_cache: Vec<String>,
    /// The most entries the runtime cache keeps.
    pub max_runtime_entries: usize,
}

impl ServiceWorker {
    /// A worker named `name` with no files and server functions excluded.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            precache: Vec::new(),
            rules: Vec::new(),
            offline_page: None,
            app_shell: None,
            never_cache: vec!["/_fn/".to_owned()],
            max_runtime_entries: 50,
        }
    }

    /// Adds a file to precache.
    #[must_use]
    pub fn precache(mut self, url: &str, revision: &str) -> Self {
        self.precache.push(Precache {
            url: url.to_owned(),
            revision: revision.to_owned(),
        });
        self
    }

    /// Adds a runtime rule.
    #[must_use]
    pub fn rule(mut self, kind: Match, value: &str, strategy: Strategy) -> Self {
        self.rules.push(Rule {
            kind,
            value: value.to_owned(),
            strategy,
        });
        self
    }

    /// Sets the offline page. It must also be precached.
    #[must_use]
    pub fn offline_page(mut self, url: &str) -> Self {
        self.offline_page = Some(url.to_owned());
        self
    }

    /// Sets the app shell. It must also be precached.
    #[must_use]
    pub fn app_shell(mut self, url: &str) -> Self {
        self.app_shell = Some(url.to_owned());
        self
    }

    /// A short identifier of the content, used in the cache names. It changes when any file or
    /// revision changes.
    pub fn version(&self) -> String {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut feed = |text: &str| {
            for byte in text.bytes().chain([0]) {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
        };
        feed(&self.name);
        for entry in &self.precache {
            feed(&entry.url);
            feed(&entry.revision);
        }
        for rule in &self.rules {
            feed(rule.kind.as_str());
            feed(&rule.value);
            feed(rule.strategy.as_str());
        }
        format!("{hash:016x}")
    }

    /// Lists every problem with the configuration.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let path_ok = |p: &str| {
            p.starts_with('/')
                && !p.starts_with("//")
                && p.len() <= 2000
                && !p.contains("..")
                && !p.contains('\\')
                && !p.chars().any(|c| {
                    c.is_control() || c == ' ' || c == '"' || c == '\'' || c == '<' || c == '>'
                })
        };
        if self.name.is_empty()
            || !self
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            problems.push("`name` must be letters, digits, `-`, and `_`".to_owned());
        }
        if self.precache.is_empty() {
            problems.push("nothing is precached, so the app cannot start offline".to_owned());
        }
        for entry in &self.precache {
            if !path_ok(&entry.url) {
                problems.push(format!(
                    "precache URL `{}` must be an absolute path on this site",
                    entry.url
                ));
            }
            if entry.revision.is_empty() {
                problems.push(format!("precache `{}` needs a revision", entry.url));
            }
        }
        for (field, url) in [
            ("offline_page", &self.offline_page),
            ("app_shell", &self.app_shell),
        ] {
            if let Some(url) = url {
                if !self.precache.iter().any(|p| &p.url == url) {
                    problems.push(format!("`{field}` `{url}` must be in the precache list"));
                }
            }
        }
        for rule in &self.rules {
            let ok = match rule.kind {
                Match::Suffix => {
                    !rule.value.is_empty() && !rule.value.chars().any(char::is_control)
                }
                _ => path_ok(&rule.value),
            };
            if !ok {
                problems.push(format!("rule value `{}` is not valid", rule.value));
            }
        }
        for prefix in &self.never_cache {
            if !path_ok(prefix) {
                problems.push(format!("`never_cache` entry `{prefix}` is not a path"));
            }
        }
        if !(1..=1000).contains(&self.max_runtime_entries) {
            problems.push("`max_runtime_entries` must be 1 to 1000".to_owned());
        }
        problems
    }

    /// The worker as JavaScript.
    ///
    /// # Errors
    ///
    /// Returns an [`SwError`] listing every problem with the configuration.
    pub fn to_js(&self) -> Result<String, SwError> {
        let problems = self.problems();
        if !problems.is_empty() {
            return Err(SwError(problems));
        }
        let json = |v: &Value| to_json_string(v).expect("strings always encode");
        let strings = |items: Vec<&String>| {
            json(&Value::Array(
                items
                    .into_iter()
                    .map(|s| Value::String(s.clone()))
                    .collect(),
            ))
        };
        let urls = strings(self.precache.iter().map(|p| &p.url).collect());
        let never = strings(self.never_cache.iter().collect());
        let rules = json(&Value::Array(
            self.rules
                .iter()
                .map(|r| {
                    Value::object([
                        ("match", Value::String(r.kind.as_str().to_owned())),
                        ("value", Value::String(r.value.clone())),
                        ("strategy", Value::String(r.strategy.as_str().to_owned())),
                    ])
                })
                .collect(),
        ));
        let optional = |url: &Option<String>| match url {
            Some(u) => json(&Value::String(u.clone())),
            None => "null".to_owned(),
        };
        Ok(TEMPLATE
            .replace(
                "%VERSION%",
                &json(&Value::String(format!("{}-{}", self.name, self.version()))),
            )
            .replace("%PRECACHE%", &urls)
            .replace("%RULES%", &rules)
            .replace("%NEVER%", &never)
            .replace("%OFFLINE%", &optional(&self.offline_page))
            .replace("%SHELL%", &optional(&self.app_shell))
            .replace("%MAX%", &self.max_runtime_entries.to_string()))
    }
}

const TEMPLATE: &str = r#"// Generated by penoos-pwa. Do not edit.
"use strict";

const VERSION = %VERSION%;
const PRECACHE = "penoos-precache-" + VERSION;
const RUNTIME = "penoos-runtime-" + VERSION;
const PRECACHE_URLS = %PRECACHE%;
const RULES = %RULES%;
const NEVER_CACHE = %NEVER%;
const OFFLINE_URL = %OFFLINE%;
const APP_SHELL_URL = %SHELL%;
const MAX_RUNTIME_ENTRIES = %MAX%;

// A new worker installs and waits. The page decides when it takes over.
self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(PRECACHE).then((cache) => cache.addAll(PRECACHE_URLS)));
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((key) => key.startsWith("penoos-") && key !== PRECACHE && key !== RUNTIME)
            .map((key) => caches.delete(key)),
        ),
      )
      .then(() => self.clients.claim()),
  );
});

self.addEventListener("message", (event) => {
  if (event.data && event.data.type === "SKIP_WAITING") {
    self.skipWaiting();
  }
});

function matches(rule, path) {
  if (rule.match === "prefix") return path.startsWith(rule.value);
  if (rule.match === "suffix") return path.endsWith(rule.value);
  return path === rule.value;
}

// Only complete, same-origin responses that the server allows to be stored.
function cacheable(response) {
  if (!response || !response.ok || response.type !== "basic") return false;
  const control = response.headers.get("cache-control") || "";
  return !/no-store|private/i.test(control);
}

async function trim(cacheName, max) {
  const cache = await caches.open(cacheName);
  const keys = await cache.keys();
  for (let i = 0; i < keys.length - max; i++) {
    await cache.delete(keys[i]);
  }
}

async function remember(request, response) {
  if (!cacheable(response)) return;
  const cache = await caches.open(RUNTIME);
  await cache.put(request, response.clone());
  await trim(RUNTIME, MAX_RUNTIME_ENTRIES);
}

async function cacheFirst(request) {
  const cached = await caches.match(request);
  if (cached) return cached;
  const response = await fetch(request);
  await remember(request, response);
  return response;
}

async function networkFirst(request) {
  try {
    const response = await fetch(request);
    await remember(request, response);
    return response;
  } catch (error) {
    const cached = await caches.match(request);
    if (cached) return cached;
    throw error;
  }
}

async function staleWhileRevalidate(request) {
  const cached = await caches.match(request);
  const refresh = fetch(request).then(async (response) => {
    await remember(request, response);
    return response;
  });
  if (cached) {
    refresh.catch(() => {});
    return cached;
  }
  return refresh;
}

async function navigate(request) {
  try {
    const response = await fetch(request);
    await remember(request, response);
    return response;
  } catch (error) {
    const exact = await caches.match(request);
    if (exact) return exact;
    if (APP_SHELL_URL) {
      const shell = await caches.match(APP_SHELL_URL);
      if (shell) return shell;
    }
    if (OFFLINE_URL) {
      const offline = await caches.match(OFFLINE_URL);
      if (offline) return offline;
    }
    throw error;
  }
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  if (NEVER_CACHE.some((prefix) => url.pathname.startsWith(prefix))) return;

  if (request.mode === "navigate") {
    event.respondWith(navigate(request));
    return;
  }
  const rule = RULES.find((r) => matches(r, url.pathname));
  if (rule) {
    if (rule.strategy === "network-only") return;
    const handler = {
      "cache-first": cacheFirst,
      "network-first": networkFirst,
      "stale-while-revalidate": staleWhileRevalidate,
    }[rule.strategy];
    event.respondWith(handler(request));
    return;
  }
  if (PRECACHE_URLS.includes(url.pathname)) {
    event.respondWith(cacheFirst(request));
  }
});
"#;
