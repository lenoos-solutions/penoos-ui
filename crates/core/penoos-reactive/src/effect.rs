//! Effects, watchers, batching, and untracked reads.

use crate::runtime::{batch as run_batch, create_effect, untracked as run_untracked};

/// Runs `f` now and again whenever a signal or memo it read changes.
///
/// The effect lives in the current scope. Outside any scope it is never disposed.
pub fn effect(f: impl FnMut() + 'static) {
    create_effect(Box::new(f), false);
}

/// When a watcher's callback runs after its source changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WatchFlush {
    /// Queued like any effect. Runs after the batch or write that changed the source.
    #[default]
    Post,
    /// Runs during the write that changed the source, even inside a [`batch`].
    Sync,
}

/// Options for [`watch`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WatchOptions {
    /// Call the callback once with the initial value and no old value.
    pub immediate: bool,
    /// When the callback runs after a change. Defaults to [`WatchFlush::Post`].
    pub flush: WatchFlush,
}

/// Watches `source` and calls `callback(new, old)` when its value changes.
///
/// `old` is `None` only for the immediate call (see [`WatchOptions::immediate`]). Without
/// `immediate`, the first run only records the value. `callback` runs untracked, so reads inside
/// it do not subscribe the watcher.
pub fn watch<T, S, F>(mut source: S, mut callback: F, options: WatchOptions)
where
    T: PartialEq + 'static,
    S: FnMut() -> T + 'static,
    F: FnMut(&T, Option<&T>) + 'static,
{
    let mut previous: Option<T> = None;
    let mut first = true;
    create_effect(
        Box::new(move || {
            let next = source();
            if first {
                first = false;
                if options.immediate {
                    run_untracked(|| callback(&next, None));
                }
            } else if let Some(prev) = previous.take() {
                if prev != next {
                    run_untracked(|| callback(&next, Some(&prev)));
                }
            }
            previous = Some(next);
        }),
        options.flush == WatchFlush::Sync,
    );
}

/// Groups writes so that dependent effects run once, after `f` returns.
pub fn batch<R>(f: impl FnOnce() -> R) -> R {
    run_batch(f)
}

/// Runs `f` without tracking any reads it makes.
pub fn untrack<R>(f: impl FnOnce() -> R) -> R {
    run_untracked(f)
}
