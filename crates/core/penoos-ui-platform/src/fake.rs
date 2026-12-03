//! In-memory test doubles for the platform ports. They are deterministic and
//! single-threaded, matching the web target.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::time::Duration;

use crate::{
    Clock, Drag, DragHandler, FocusHandler, KeyListenerId, KeyPress, KeyValueStore, Keyboard,
    NetError, Network, Pointer, PointerListenerId, PointerPress, PressHandler, Request, Response,
    StorageError, TimerId, Timers,
};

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

/// A timer waiting in a [`FakeTimers`]: its id, due time, and callback.
type ScheduledTimer = (u64, Duration, Box<dyn FnOnce()>);

/// A key listener shared between the keyboard and the snapshot taken during a press.
type KeyHandler = Rc<RefCell<Box<dyn FnMut(&KeyPress)>>>;

/// Timers that run only when the test advances virtual time. A timer fires once its delay has
/// passed, in order of due time, and a callback may schedule more timers.
#[derive(Default)]
pub struct FakeTimers {
    now: Cell<Duration>,
    next_id: Cell<u64>,
    pending: RefCell<Vec<ScheduledTimer>>,
}

impl FakeTimers {
    /// Creates a timer set at virtual time zero with nothing pending.
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves virtual time forward by `by`, running every timer that comes due on the way.
    pub fn advance(&self, by: Duration) {
        let target = self.now.get() + by;
        loop {
            let next = {
                let mut pending = self.pending.borrow_mut();
                let due = pending
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, at, _))| *at <= target)
                    .min_by_key(|(_, (id, at, _))| (*at, *id))
                    .map(|(index, _)| index);
                due.map(|index| pending.remove(index))
            };
            let Some((_, at, callback)) = next else {
                break;
            };
            self.now.set(at);
            callback();
        }
        self.now.set(target);
    }

    /// Returns how many timers are waiting to fire.
    pub fn pending(&self) -> usize {
        self.pending.borrow().len()
    }
}

impl Timers for FakeTimers {
    fn set_timeout(&self, delay: Duration, callback: Box<dyn FnOnce()>) -> TimerId {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        let due = self.now.get() + delay;
        self.pending.borrow_mut().push((id, due, callback));
        TimerId(id)
    }

    fn clear_timeout(&self, id: TimerId) {
        self.pending
            .borrow_mut()
            .retain(|(pending, _, _)| *pending != id.0);
    }
}

/// A keyboard that delivers each press to its listeners when the test presses a key.
#[derive(Default)]
pub struct FakeKeyboard {
    next_id: Cell<u64>,
    listeners: RefCell<Vec<(u64, KeyHandler)>>,
}

impl FakeKeyboard {
    /// Creates a keyboard with no listeners.
    pub fn new() -> Self {
        Self::default()
    }

    /// Delivers `press` to every listener. Listeners removed during the press still finish it.
    pub fn press(&self, press: &KeyPress) {
        let snapshot: Vec<_> = self
            .listeners
            .borrow()
            .iter()
            .map(|(_, handler)| Rc::clone(handler))
            .collect();
        for handler in snapshot {
            (handler.borrow_mut())(press);
        }
    }

    /// Returns how many listeners are registered.
    pub fn listener_count(&self) -> usize {
        self.listeners.borrow().len()
    }
}

impl Keyboard for FakeKeyboard {
    fn listen(&self, handler: Box<dyn FnMut(&KeyPress)>) -> KeyListenerId {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.listeners
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(handler))));
        KeyListenerId(id)
    }

    fn unlisten(&self, id: KeyListenerId) {
        self.listeners
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
    }
}

/// A press handler shared between the pointer and the snapshot taken during a press.
type SharedPressHandler<T> = Rc<RefCell<PressHandler<T>>>;

/// A pointer that delivers presses to its listeners when the test presses. Containment follows
/// the parents the test declares with [`FakePointer::attach`].
pub struct FakePointer<T> {
    next_id: Cell<u64>,
    parents: RefCell<Vec<(T, T)>>,
    listeners: RefCell<Vec<(u64, SharedPressHandler<T>)>>,
    drags: RefCell<Vec<(u64, SharedDragHandler)>>,
    focuses: RefCell<Vec<(u64, SharedFocusHandler<T>)>>,
}

/// A focus handler shared between the pointer and the snapshot taken during an event.
type SharedFocusHandler<T> = Rc<RefCell<FocusHandler<T>>>;

/// A drag handler shared between the pointer and the snapshot taken during an event.
type SharedDragHandler = Rc<RefCell<DragHandler>>;

impl<T: Clone + PartialEq + 'static> FakePointer<T> {
    /// Creates a pointer with no listeners and no declared parents.
    pub fn new() -> Self {
        Self {
            next_id: Cell::new(0),
            parents: RefCell::new(Vec::new()),
            listeners: RefCell::new(Vec::new()),
            drags: RefCell::new(Vec::new()),
            focuses: RefCell::new(Vec::new()),
        }
    }

    /// Delivers a focus move to `target` to every focus listener, as if the test moved focus.
    pub fn focus_moved_to(&self, target: T) {
        let snapshot: Vec<_> = self
            .focuses
            .borrow()
            .iter()
            .map(|(_, handler)| Rc::clone(handler))
            .collect();
        for handler in snapshot {
            (handler.borrow_mut())(&target);
        }
    }

    /// Declares that `child` sits inside `parent`. A node with no declared parent sits at the top.
    pub fn attach(&self, child: T, parent: T) {
        self.parents.borrow_mut().push((child, parent));
    }

    /// Delivers a press at `(x, y)` on `target` to every listener. Listeners removed during the
    /// press still finish it.
    pub fn press(&self, x: f64, y: f64, target: T) {
        let snapshot: Vec<_> = self
            .listeners
            .borrow()
            .iter()
            .map(|(_, handler)| Rc::clone(handler))
            .collect();
        let press = PointerPress { x, y, target };
        for handler in snapshot {
            (handler.borrow_mut())(&press);
        }
    }

    /// Returns how many press listeners are registered.
    pub fn listener_count(&self) -> usize {
        self.listeners.borrow().len()
    }

    /// Delivers a pointer movement to every drag listener.
    pub fn move_to(&self, x: f64, y: f64) {
        self.deliver_drag(&Drag::Move { x, y });
    }

    /// Delivers the release that ends a drag to every drag listener.
    pub fn release_at(&self, x: f64, y: f64) {
        self.deliver_drag(&Drag::End { x, y });
    }

    fn deliver_drag(&self, event: &Drag) {
        let snapshot: Vec<_> = self
            .drags
            .borrow()
            .iter()
            .map(|(_, handler)| Rc::clone(handler))
            .collect();
        for handler in snapshot {
            (handler.borrow_mut())(event);
        }
    }

    fn parent_of(&self, node: &T) -> Option<T> {
        self.parents
            .borrow()
            .iter()
            .find(|(child, _)| child == node)
            .map(|(_, parent)| parent.clone())
    }
}

impl<T: Clone + PartialEq + 'static> Default for FakePointer<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + PartialEq + 'static> Pointer for FakePointer<T> {
    type Target = T;

    fn listen(&self, handler: Box<dyn FnMut(&PointerPress<T>)>) -> PointerListenerId {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.listeners
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(handler))));
        PointerListenerId(id)
    }

    fn listen_drag(&self, handler: DragHandler) -> PointerListenerId {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.drags
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(handler))));
        PointerListenerId(id)
    }

    fn listen_focus(&self, handler: FocusHandler<T>) -> PointerListenerId {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.focuses
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(handler))));
        PointerListenerId(id)
    }

    fn unlisten(&self, id: PointerListenerId) {
        self.listeners
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
        self.drags
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
        self.focuses
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
    }

    fn contains(&self, container: &T, node: &T) -> bool {
        // The walk stops after as many steps as there are declared parents, so a cycle in the
        // declarations cannot loop forever.
        let mut current = node.clone();
        for _ in 0..=self.parents.borrow().len() {
            if current == *container {
                return true;
            }
            match self.parent_of(&current) {
                Some(parent) => current = parent,
                None => return false,
            }
        }
        false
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
