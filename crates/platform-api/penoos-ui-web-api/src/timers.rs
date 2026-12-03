//! `setTimeout` and `setInterval` handles that cancel when dropped.

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::error::WebError;

/// A one-shot timer. Dropping it before it fires cancels it.
pub struct Timeout {
    window: web_sys::Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

impl Timeout {
    /// Runs `callback` once after `delay_ms` milliseconds.
    pub fn after(delay_ms: u32, callback: impl FnOnce() + 'static) -> Result<Self, WebError> {
        let window = window()?;
        let callback = Closure::once(callback);
        let handle = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                to_i32(delay_ms),
            )
            .map_err(WebError::from_js)?;
        Ok(Self {
            window,
            handle,
            _callback: callback,
        })
    }
}

impl Drop for Timeout {
    fn drop(&mut self) {
        self.window.clear_timeout_with_handle(self.handle);
    }
}

/// A repeating timer. Dropping it stops further calls.
pub struct Interval {
    window: web_sys::Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

impl Interval {
    /// Runs `callback` every `period_ms` milliseconds until the handle is dropped.
    pub fn every(period_ms: u32, callback: impl FnMut() + 'static) -> Result<Self, WebError> {
        let window = window()?;
        let callback = Closure::<dyn FnMut()>::new(callback);
        let handle = window
            .set_interval_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                to_i32(period_ms),
            )
            .map_err(WebError::from_js)?;
        Ok(Self {
            window,
            handle,
            _callback: callback,
        })
    }
}

impl Drop for Interval {
    fn drop(&mut self) {
        self.window.clear_interval_with_handle(self.handle);
    }
}

fn window() -> Result<web_sys::Window, WebError> {
    web_sys::window().ok_or(WebError::Missing("window"))
}

fn to_i32(ms: u32) -> i32 {
    i32::try_from(ms).unwrap_or(i32::MAX)
}
