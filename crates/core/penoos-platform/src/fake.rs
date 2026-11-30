//! In-memory test doubles for the platform ports. They are deterministic and
//! single-threaded, matching the web target.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::pin::Pin;

use crate::{Clock, KeyValueStore, NetError, Network, Request, Response, StorageError};

/// A clock that only moves when told to.
#[derive(Debug, Default)]
pub struct FakeClock {
    now: Cell<f64>,
}

impl FakeClock {
    /// Creates a clock that starts at `start_ms`.
    pub fn new(start_ms: f64) -> Self {
        Self {
            now: Cell::new(start_ms),
        }
    }

    /// Moves the clock forward by `ms`. Negative values are ignored so time stays monotonic.
    pub fn advance(&self, ms: f64) {
        if ms > 0.0 {
            self.now.set(self.now.get() + ms);
        }
    }
}

impl Clock for FakeClock {
    fn now_ms(&self) -> f64 {
        self.now.get()
    }
}

/// A key-value store kept in memory. It can be made to fail on writes.
#[derive(Debug, Default)]
pub struct MemoryStore {
    entries: RefCell<BTreeMap<String, String>>,
    failure: RefCell<Option<StorageError>>,
}

impl MemoryStore {
    /// Creates an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes every later `set` fail with `error`. Pass `None` to restore writes.
    pub fn fail_writes_with(&self, error: Option<StorageError>) {
        *self.failure.borrow_mut() = error;
    }
}

impl KeyValueStore for MemoryStore {
    fn get(&self, key: &str) -> Option<String> {
        self.entries.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        if let Some(error) = self.failure.borrow().clone() {
            return Err(error);
        }
        self.entries
            .borrow_mut()
            .insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn remove(&self, key: &str) {
        self.entries.borrow_mut().remove(key);
    }

    fn keys(&self) -> Vec<String> {
        self.entries.borrow().keys().cloned().collect()
    }
}

/// A network double. It replays queued responses in order and records every request.
#[derive(Debug, Default)]
pub struct FakeNetwork {
    responses: RefCell<VecDeque<Result<Response, NetError>>>,
    sent: RefCell<Vec<Request>>,
}

impl FakeNetwork {
    /// Creates a network with no queued responses.
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues the result of the next request.
    pub fn enqueue(&self, result: Result<Response, NetError>) {
        self.responses.borrow_mut().push_back(result);
    }

    /// Returns a copy of every request sent so far, in order.
    pub fn sent(&self) -> Vec<Request> {
        self.sent.borrow().clone()
    }
}

impl Network for FakeNetwork {
    fn send<'a>(
        &'a self,
        request: Request,
    ) -> Pin<Box<dyn Future<Output = Result<Response, NetError>> + 'a>> {
        self.sent.borrow_mut().push(request);
        let next = self.responses.borrow_mut().pop_front();
        Box::pin(async move {
            next.unwrap_or_else(|| Err(NetError::Transport("no queued response".to_owned())))
        })
    }
}
