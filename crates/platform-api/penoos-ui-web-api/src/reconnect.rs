//! A `WebSocket` that reopens itself after an unexpected close.
//!
//! Retries follow a [`ReconnectPolicy`]. A successful open resets the attempt
//! count. A close requested through [`ReconnectingSocket::close`] never retries.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use crate::backoff::ReconnectPolicy;
use crate::socket::{SocketError, SocketEvent, WebSocket};
use crate::timers::Timeout;

type Sink = Rc<RefCell<Box<dyn FnMut(SocketEvent)>>>;

struct Shared {
    url: String,
    policy: ReconnectPolicy,
    attempt: u32,
    stopped: bool,
    socket: Option<WebSocket>,
    retry: Option<Timeout>,
    sink: Sink,
}

/// A WebSocket that retries with backoff. Events come from the current connection.
///
/// Drop it to stop all retries. Avoid dropping it from inside its own callback.
pub struct ReconnectingSocket {
    shared: Rc<RefCell<Shared>>,
}

impl ReconnectingSocket {
    /// Opens `url` now and retries on unexpected closes according to `policy`.
    ///
    /// # Errors
    ///
    /// Returns [`SocketError::InvalidUrl`] when the first connection attempt
    /// cannot be created. Later failures are reported through `on_event`.
    pub fn connect(
        url: &str,
        policy: ReconnectPolicy,
        on_event: impl FnMut(SocketEvent) + 'static,
    ) -> Result<Self, SocketError> {
        let shared = Rc::new(RefCell::new(Shared {
            url: url.to_owned(),
            policy,
            attempt: 0,
            stopped: false,
            socket: None,
            retry: None,
            sink: Rc::new(RefCell::new(Box::new(on_event))),
        }));
        open(&shared)?;
        Ok(Self { shared })
    }

    /// Sends a text frame on the current connection.
    ///
    /// # Errors
    ///
    /// Returns [`SocketError::Send`] when no connection is open.
    pub fn send_text(&self, text: &str) -> Result<(), SocketError> {
        match &self.shared.borrow().socket {
            Some(socket) => socket.send_text(text),
            None => Err(SocketError::Send("not connected".to_owned())),
        }
    }

    /// Sends a binary frame on the current connection.
    ///
    /// # Errors
    ///
    /// Returns [`SocketError::Send`] when no connection is open.
    pub fn send_bytes(&self, bytes: &[u8]) -> Result<(), SocketError> {
        match &self.shared.borrow().socket {
            Some(socket) => socket.send_bytes(bytes),
            None => Err(SocketError::Send("not connected".to_owned())),
        }
    }

    /// Closes the connection and cancels any pending retry. No further retries happen.
    pub fn close(&self) {
        let mut shared = self.shared.borrow_mut();
        shared.stopped = true;
        shared.retry = None;
        if let Some(socket) = &shared.socket {
            socket.close();
        }
    }
}

fn open(shared: &Rc<RefCell<Shared>>) -> Result<(), SocketError> {
    let (url, weak) = {
        let state = shared.borrow();
        (state.url.clone(), Rc::downgrade(shared))
    };
    let socket = WebSocket::connect(&url, move |event| {
        if let Some(shared) = weak.upgrade() {
            on_socket_event(&shared, event);
        }
    })?;
    shared.borrow_mut().socket = Some(socket);
    Ok(())
}

fn on_socket_event(shared: &Rc<RefCell<Shared>>, event: SocketEvent) {
    let (sink, reconnect_in) = {
        let mut state = shared.borrow_mut();
        let reconnect_in = match &event {
            SocketEvent::Open => {
                state.attempt = 0;
                None
            }
            SocketEvent::Close { .. } if !state.stopped => next_delay(&mut state),
            _ => None,
        };
        (Rc::clone(&state.sink), reconnect_in)
    };
    // The lock is released before user code runs, so the callback may call back into the socket.
    (sink.borrow_mut())(event);
    if let Some(delay) = reconnect_in {
        schedule_retry(shared, delay);
    }
}

/// Returns the delay before the next retry, or `None` once attempts are exhausted.
/// Marks the socket as stopped when no retry is left.
fn next_delay(state: &mut Shared) -> Option<u64> {
    match state.policy.delay_ms(state.attempt) {
        Some(delay) => {
            state.attempt = state.attempt.saturating_add(1);
            Some(delay)
        }
        None => {
            state.stopped = true;
            None
        }
    }
}

fn schedule_retry(shared: &Rc<RefCell<Shared>>, delay_ms: u64) {
    let weak: Weak<RefCell<Shared>> = Rc::downgrade(shared);
    let delay = u32::try_from(delay_ms).unwrap_or(u32::MAX);
    let timer = Timeout::after(delay, move || {
        if let Some(shared) = weak.upgrade() {
            // A failed reopen is reported as an error; it does not retry on its own.
            if open(&shared).is_err() {
                shared.borrow_mut().stopped = true;
            }
        }
    });
    match timer {
        // Replacing a fired timer is safe here because this runs from the socket's
        // close callback, not from the timer's own callback.
        Ok(timer) => shared.borrow_mut().retry = Some(timer),
        Err(_) => shared.borrow_mut().stopped = true,
    }
}
