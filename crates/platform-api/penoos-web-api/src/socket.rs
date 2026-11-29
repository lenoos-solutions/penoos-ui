//! Browser `WebSocket` client with callback delivery and drop-based cleanup.
//!
//! Text frames arrive as [`SocketEvent::Text`] and binary frames as
//! [`SocketEvent::Binary`]. Dropping a [`WebSocket`] detaches its handlers and
//! closes the connection, so no callback can fire after the owner is gone.

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::Uint8Array;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{BinaryType, CloseEvent, ErrorEvent, MessageEvent, WebSocket as RawSocket};

use crate::error::describe;
/// Events delivered to the callback passed to [`WebSocket::connect`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocketEvent {
    /// The handshake completed and the socket is open.
    Open,
    /// A text frame arrived.
    Text(String),
    /// A binary frame arrived.
    Binary(Vec<u8>),
    /// A transport error occurred. The browser gives no detail here; a `Close` follows.
    Error,
    /// The connection closed.
    Close {
        /// RFC 6455 close code.
        code: u16,
        /// Close reason sent by the peer, possibly empty.
        reason: String,
        /// `true` when the closing handshake completed.
        clean: bool,
    },
}

/// Errors from creating or using a socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocketError {
    /// The URL is not a valid `ws://` or `wss://` URL.
    InvalidUrl(String),
    /// The send failed, usually because the socket is not open.
    Send(String),
}

impl std::fmt::Display for SocketError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidUrl(reason) => write!(f, "invalid WebSocket URL: {reason}"),
            Self::Send(reason) => write!(f, "WebSocket send failed: {reason}"),
        }
    }
}

impl std::error::Error for SocketError {}

type Handler = Rc<RefCell<Box<dyn FnMut(SocketEvent)>>>;

/// A live browser WebSocket. Dropping it detaches handlers and closes the connection.
pub struct WebSocket {
    raw: RawSocket,
    _on_open: Closure<dyn FnMut()>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_error: Closure<dyn FnMut(ErrorEvent)>,
    _on_close: Closure<dyn FnMut(CloseEvent)>,
}

impl WebSocket {
    /// Opens a connection to `url` and routes its events to `on_event`.
    ///
    /// # Errors
    ///
    /// Returns [`SocketError::InvalidUrl`] when the browser rejects the URL.
    pub fn connect(
        url: &str,
        on_event: impl FnMut(SocketEvent) + 'static,
    ) -> Result<Self, SocketError> {
        let raw = RawSocket::new(url).map_err(|e| SocketError::InvalidUrl(describe(&e)))?;
        // Binary frames arrive as ArrayBuffer so they can be copied into a Vec<u8>.
        raw.set_binary_type(BinaryType::Arraybuffer);
        let handler: Handler = Rc::new(RefCell::new(Box::new(on_event)));

        let on_open = {
            let handler = Rc::clone(&handler);
            Closure::<dyn FnMut()>::new(move || (handler.borrow_mut())(SocketEvent::Open))
        };
        let on_message = {
            let handler = Rc::clone(&handler);
            Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
                if let Some(event) = decode_message(&event.data()) {
                    (handler.borrow_mut())(event);
                }
            })
        };
        let on_error = {
            let handler = Rc::clone(&handler);
            Closure::<dyn FnMut(ErrorEvent)>::new(move |_: ErrorEvent| {
                (handler.borrow_mut())(SocketEvent::Error);
            })
        };
        let on_close = {
            let handler = Rc::clone(&handler);
            Closure::<dyn FnMut(CloseEvent)>::new(move |event: CloseEvent| {
                (handler.borrow_mut())(SocketEvent::Close {
                    code: event.code(),
                    reason: event.reason(),
                    clean: event.was_clean(),
                });
            })
        };

        raw.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        raw.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        raw.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        raw.set_onclose(Some(on_close.as_ref().unchecked_ref()));

        Ok(Self {
            raw,
            _on_open: on_open,
            _on_message: on_message,
            _on_error: on_error,
            _on_close: on_close,
        })
    }

    /// Returns `true` once the handshake has completed and before the close starts.
    pub fn is_open(&self) -> bool {
        self.raw.ready_state() == RawSocket::OPEN
    }

    /// Sends a text frame.
    ///
    /// # Errors
    ///
    /// Returns [`SocketError::Send`] when the socket is not open.
    pub fn send_text(&self, text: &str) -> Result<(), SocketError> {
        self.raw
            .send_with_str(text)
            .map_err(|e| SocketError::Send(describe(&e)))
    }

    /// Sends a binary frame.
    ///
    /// # Errors
    ///
    /// Returns [`SocketError::Send`] when the socket is not open.
    pub fn send_bytes(&self, bytes: &[u8]) -> Result<(), SocketError> {
        self.raw
            .send_with_u8_array(bytes)
            .map_err(|e| SocketError::Send(describe(&e)))
    }

    /// Starts the closing handshake. The `Close` event arrives later.
    pub fn close(&self) {
        // Closing a socket that is already closed is a no-op in browsers, so the result is ignored.
        let _ = self.raw.close();
    }
}

impl Drop for WebSocket {
    fn drop(&mut self) {
        self.raw.set_onopen(None);
        self.raw.set_onmessage(None);
        self.raw.set_onerror(None);
        self.raw.set_onclose(None);
        self.close();
    }
}

/// Maps a message payload to an event. Payloads that are neither text nor `ArrayBuffer` are dropped.
fn decode_message(data: &JsValue) -> Option<SocketEvent> {
    if let Some(text) = data.as_string() {
        return Some(SocketEvent::Text(text));
    }
    data.dyn_ref::<js_sys::ArrayBuffer>()
        .map(|buffer| SocketEvent::Binary(Uint8Array::new(buffer).to_vec()))
}
