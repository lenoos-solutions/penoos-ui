//! The reactive access layer: [`Acl`] wraps a [`Policy`] with the current subject as a signal,
//! async rules, and a decision cache.
//!
//! A check reads the subject and a revision signal, so an effect that calls [`Acl::check`] runs
//! again when the subject changes or an async decision arrives. Async rules run only when no
//! sync rule decided (doc 22 §6.4). While one runs the answer is [`Access::Pending`], which
//! callers treat as "not yet": never enabled before the decision.
//!
//! Stale results are dropped. A subject change clears the cache and forgets every check in
//! flight, and [`Acl::invalidate`] does the same for one entry, so an answer that arrives later
//! for an older subject never reaches the cache.
//!
//! Timeouts need a timer port and are not part of this layer yet: a rule that never finishes
//! leaves its entry `Pending`. Wrap the rule's future with the platform timer so it ends in
//! `Deny`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use penoos_platform::Clock;
use penoos_reactive::Signal;

use crate::policy::{Decision, Policy, Resource, Subject};

/// The result of a reactive check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Allowed.
    Allow,
    /// Denied, including when no rule decided.
    Deny,
    /// An async rule is still running.
    Pending,
}

/// Runs a future to completion in the background. On the web it is `spawn_local`, and in tests
/// it feeds an executor.
pub type Spawner = Rc<dyn Fn(Pin<Box<dyn Future<Output = ()>>>)>;

type AsyncRule =
    Rc<dyn Fn(&Subject, Option<&dyn Resource>) -> Option<Pin<Box<dyn Future<Output = Decision>>>>>;

/// Action, resource kind, and resource id.
type Key = (String, String, String);

struct Entry {
    allowed: bool,
    at_ms: f64,
}

struct Inner {
    policy: Policy,
    async_rules: RefCell<HashMap<String, Vec<AsyncRule>>>,
    subject: Signal<Option<Subject>>,
    version: Cell<u64>,
    revision: Signal<u64>,
    cache: RefCell<HashMap<Key, Entry>>,
    inflight: RefCell<HashMap<Key, u64>>,
    next_ticket: Cell<u64>,
    clock: Rc<dyn Clock>,
    ttl_ms: Cell<f64>,
    spawner: Spawner,
}

/// A reactive access checker. Clones share state.
#[derive(Clone)]
pub struct Acl {
    inner: Rc<Inner>,
}

fn key(action: &str, resource: Option<&dyn Resource>) -> Key {
    match resource {
        Some(r) => (action.to_owned(), r.kind().to_owned(), r.id()),
        None => (action.to_owned(), String::new(), String::new()),
    }
}

impl Acl {
    /// Creates a checker for `policy`. The subject starts as signed out.
    pub fn new(policy: Policy, clock: Rc<dyn Clock>, spawner: Spawner) -> Self {
        Self {
            inner: Rc::new(Inner {
                policy,
                async_rules: RefCell::new(HashMap::new()),
                subject: Signal::new(None),
                version: Cell::new(0),
                revision: Signal::new(0),
                cache: RefCell::new(HashMap::new()),
                inflight: RefCell::new(HashMap::new()),
                next_ticket: Cell::new(0),
                clock,
                ttl_ms: Cell::new(60_000.0),
                spawner,
            }),
        }
    }

    /// Sets how long an async decision stays cached. The default is 60 seconds.
    pub fn set_ttl_ms(&self, ttl_ms: f64) {
        self.inner.ttl_ms.set(ttl_ms);
    }

    /// Adds an async rule for resources of type `R`. It runs only when no sync rule decided.
    /// `R` is cloned for the check, so the future owns its input.
    pub fn async_rule<R, F, Fut>(&self, action: &str, rule: F)
    where
        R: Resource + Clone,
        F: Fn(Subject, R) -> Fut + 'static,
        Fut: Future<Output = Decision> + 'static,
    {
        let rule: AsyncRule = Rc::new(move |subject, resource| {
            let resource = resource?.as_any().downcast_ref::<R>()?.clone();
            let future: Pin<Box<dyn Future<Output = Decision>>> =
                Box::pin(rule(subject.clone(), resource));
            Some(future)
        });
        self.inner
            .async_rules
            .borrow_mut()
            .entry(action.to_owned())
            .or_default()
            .push(rule);
    }

    /// Adds an async rule that looks only at the subject, for route and feature checks. It runs
    /// for checks with and without a resource.
    pub fn async_action_rule<F, Fut>(&self, action: &str, rule: F)
    where
        F: Fn(Subject) -> Fut + 'static,
        Fut: Future<Output = Decision> + 'static,
    {
        let rule: AsyncRule = Rc::new(move |subject, _| {
            let future: Pin<Box<dyn Future<Output = Decision>>> = Box::pin(rule(subject.clone()));
            Some(future)
        });
        self.inner
            .async_rules
            .borrow_mut()
            .entry(action.to_owned())
            .or_default()
            .push(rule);
    }

    /// Sets the subject, for example after sign-in or a role change. Cached and pending
    /// decisions of the old subject are dropped, and readers check again.
    pub fn set_subject(&self, subject: Option<Subject>) {
        let inner = &self.inner;
        inner.version.set(inner.version.get() + 1);
        inner.cache.borrow_mut().clear();
        inner.inflight.borrow_mut().clear();
        inner.subject.set(subject);
    }

    /// The current subject. Reading it inside an effect subscribes to changes.
    pub fn subject(&self) -> Option<Subject> {
        self.inner.subject.get()
    }

    /// Forgets the cached decision for one action and resource, so the next check asks again.
    pub fn invalidate(&self, action: &str, resource: Option<&dyn Resource>) {
        let key = key(action, resource);
        self.inner.cache.borrow_mut().remove(&key);
        self.inner.inflight.borrow_mut().remove(&key);
        self.inner.revision.update(|n| *n += 1);
    }

    /// Checks `action`, optionally on `resource`. Sync rules decide first. Reading the result
    /// inside an effect subscribes to the subject and to async answers.
    pub fn check(&self, action: &str, resource: Option<&dyn Resource>) -> Access {
        let inner = &self.inner;
        let subject = inner.subject.get().unwrap_or_else(Subject::anonymous);
        let _ = inner.revision.get();

        match inner.policy.evaluate(&subject, action, resource).decision {
            Decision::Allow => return Access::Allow,
            Decision::Deny => return Access::Deny,
            Decision::Undecided => {}
        }
        let rules: Vec<AsyncRule> = inner
            .async_rules
            .borrow()
            .get(action)
            .cloned()
            .unwrap_or_default();
        if rules.is_empty() {
            return Access::Deny;
        }

        let key = key(action, resource);
        let now = inner.clock.now_ms();
        if let Some(entry) = inner.cache.borrow().get(&key) {
            if now - entry.at_ms <= inner.ttl_ms.get() {
                return if entry.allowed {
                    Access::Allow
                } else {
                    Access::Deny
                };
            }
        }
        if inner.inflight.borrow().contains_key(&key) {
            return Access::Pending;
        }
        let futures: Vec<_> = rules
            .iter()
            .filter_map(|rule| rule(&subject, resource))
            .collect();
        if futures.is_empty() {
            return Access::Deny;
        }
        self.start(key, futures);
        Access::Pending
    }

    /// Returns true only when the check allows. A pending check is not allowed yet.
    pub fn can(&self, action: &str, resource: Option<&dyn Resource>) -> bool {
        self.check(action, resource) == Access::Allow
    }

    fn start(&self, key: Key, futures: Vec<Pin<Box<dyn Future<Output = Decision>>>>) {
        let inner = Rc::clone(&self.inner);
        let version = inner.version.get();
        let ticket = inner.next_ticket.get();
        inner.next_ticket.set(ticket + 1);
        inner.inflight.borrow_mut().insert(key.clone(), ticket);
        (self.inner.spawner)(Box::pin(async move {
            let (mut allow, mut deny) = (false, false);
            for future in futures {
                match future.await {
                    Decision::Allow => allow = true,
                    Decision::Deny => deny = true,
                    Decision::Undecided => {}
                }
            }
            // A newer subject or an invalidation forgot this check, so its answer is stale.
            let current = inner.inflight.borrow().get(&key) == Some(&ticket);
            if !current || inner.version.get() != version {
                return;
            }
            inner.inflight.borrow_mut().remove(&key);
            inner.cache.borrow_mut().insert(
                key,
                Entry {
                    allowed: allow && !deny,
                    at_ms: inner.clock.now_ms(),
                },
            );
            inner.revision.update(|n| *n += 1);
        }));
    }
}

/// Makes `acl` available to the current scope and its descendants, for [`use_acl`].
///
/// # Errors
///
/// Returns the context error when there is no owner scope.
pub fn provide_acl(acl: &Acl) -> Result<(), penoos_reactive::ReactiveError> {
    penoos_reactive::provide(acl.clone())
}

/// The nearest [`Acl`] provided by the current scope or an ancestor.
pub fn use_acl() -> Option<Acl> {
    penoos_reactive::use_context::<Acl>()
        .ok()
        .map(|acl| (*acl).clone())
}
