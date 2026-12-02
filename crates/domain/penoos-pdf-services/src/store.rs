use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::event::Event;
use crate::job::JobId;

/// Events waiting for the host, in the order they were emitted.
pub(crate) struct Store {
    lane: Mutex<Lane>,
    ready: Condvar,
    budget: AtomicUsize,
}

#[derive(Default)]
struct Lane {
    events: VecDeque<Event>,
    payload_bytes: usize,
    reserved: usize,
}

/// Budget bytes held for a result that is still being made. It counts against the budget for every
/// other payload, so two jobs cannot both pass the check. Dropping it releases the bytes.
pub(crate) struct Reservation<'a> {
    store: &'a Store,
    bytes: usize,
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.store.lock().reserved -= self.bytes;
    }
}

impl Store {
    /// An empty store that refuses payloads beyond `budget` bytes.
    pub(crate) fn new(budget: usize) -> Self {
        Self {
            lane: Mutex::default(),
            ready: Condvar::new(),
            budget: AtomicUsize::new(budget),
        }
    }

    pub(crate) fn set_budget(&self, bytes: usize) {
        self.budget.store(bytes, Ordering::Relaxed);
    }

    /// Queues a control event. These are small and always accepted.
    pub(crate) fn push(&self, event: Event) {
        let mut lane = self.lock();
        Self::enqueue(&mut lane, event);
        self.ready.notify_all();
    }

    /// Queues an event that holds pixels or file bytes, unless the budget would be exceeded.
    pub(crate) fn push_payload(&self, event: Event) -> Result<(), String> {
        let budget = self.budget.load(Ordering::Relaxed);
        let mut lane = self.lock();
        Self::check_room(&lane, event.payload_bytes(), budget)?;
        Self::enqueue(&mut lane, event);
        self.ready.notify_all();
        Ok(())
    }

    /// Holds `bytes` of the budget for a result about to be rasterized. Fails, without holding
    /// anything, when the bytes would exceed the budget.
    pub(crate) fn reserve(&self, bytes: usize) -> Result<Reservation<'_>, String> {
        let budget = self.budget.load(Ordering::Relaxed);
        let mut lane = self.lock();
        Self::check_room(&lane, bytes, budget)?;
        lane.reserved += bytes;
        Ok(Reservation { store: self, bytes })
    }

    /// Queues the result made under `reservation` and releases its bytes.
    pub(crate) fn push_reserved(
        &self,
        event: Event,
        reservation: Reservation<'_>,
    ) -> Result<(), String> {
        let budget = self.budget.load(Ordering::Relaxed);
        let bytes = reservation.bytes;
        // The bytes are released here, under the lock, so Drop must not release them again.
        std::mem::forget(reservation);
        let mut lane = self.lock();
        lane.reserved -= bytes;
        Self::check_room(&lane, event.payload_bytes(), budget)?;
        Self::enqueue(&mut lane, event);
        self.ready.notify_all();
        Ok(())
    }

    /// Takes every queued event.
    pub(crate) fn drain(&self) -> Vec<Event> {
        let mut lane = self.lock();
        lane.payload_bytes = 0;
        lane.events.drain(..).collect()
    }

    /// Takes the oldest queued event of `id`, waiting up to `timeout` for one to arrive. Events of
    /// other jobs stay queued.
    pub(crate) fn take(&self, id: JobId, timeout: Duration) -> Option<Event> {
        let deadline = Instant::now() + timeout;
        let mut lane = self.lock();
        loop {
            if let Some(at) = lane.events.iter().position(|event| event.id() == id) {
                if let Some(event) = lane.events.remove(at) {
                    lane.payload_bytes = lane.payload_bytes.saturating_sub(event.payload_bytes());
                    return Some(event);
                }
            }
            let now = Instant::now();
            if now >= deadline {
                return None;
            }
            let (next, _) = self
                .ready
                .wait_timeout(lane, deadline - now)
                .unwrap_or_else(PoisonError::into_inner);
            lane = next;
        }
    }

    fn enqueue(lane: &mut Lane, event: Event) {
        lane.payload_bytes += event.payload_bytes();
        lane.events.push_back(event);
    }

    /// Fails when `bytes` more would exceed `budget`, counting queued and reserved bytes.
    fn check_room(lane: &Lane, bytes: usize, budget: usize) -> Result<(), String> {
        let used = lane.payload_bytes.saturating_add(lane.reserved);
        if used.saturating_add(bytes) > budget {
            return Err(format!(
                "a result of {bytes} bytes would exceed the event budget of {budget} bytes \
                 ({used} bytes are queued or in progress); poll for the results you have \
                 before asking for more"
            ));
        }
        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, Lane> {
        self.lane.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
