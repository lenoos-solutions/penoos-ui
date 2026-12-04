//! Fan-out of server-sent messages to every connected browser tab.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};

/// Shares messages with every subscriber. Clones share the same subscriber list.
#[derive(Clone, Debug, Default)]
pub struct Hub {
    subscribers: Arc<Mutex<Vec<Sender<String>>>>,
}

impl Hub {
    /// Creates a hub with no subscribers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a subscriber. It receives every message sent after this call.
    pub fn subscribe(&self) -> Receiver<String> {
        let (tx, rx) = mpsc::channel();
        self.lock().push(tx);
        rx
    }

    /// Sends `message` to every live subscriber and drops the ones that have gone away.
    /// Returns the number of subscribers that received it.
    pub fn send(&self, message: &str) -> usize {
        let mut subscribers = self.lock();
        subscribers.retain(|tx| tx.send(message.to_owned()).is_ok());
        subscribers.len()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Sender<String>>> {
        self.subscribers
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
