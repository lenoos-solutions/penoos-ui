use penoos_ui_platform::Clock;

/// [`Clock`] backed by `performance.now()`, which is monotonic.
#[derive(Debug, Clone, Copy, Default)]
pub struct WebClock;

impl Clock for WebClock {
    fn now_ms(&self) -> f64 {
        web_sys::window()
            .and_then(|window| window.performance())
            .expect("performance API is unavailable in this context")
            .now()
    }
}
