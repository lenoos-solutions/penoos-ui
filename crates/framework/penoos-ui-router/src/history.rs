//! History modes. The router talks to a [`History`], so the same router runs on the web,
//! natively, and in tests.
//!
//! [`MemoryHistory`] is the in-memory stack for native targets and tests. A browser history
//! (`pushState` and `popstate`) implements the same trait in the web backend.

use crate::url::Location;

/// A stack of visited locations with a current position.
pub trait History: 'static {
    /// The current location as a path with query and hash.
    fn current(&self) -> String;
    /// Adds a location after the current one and drops any forward entries.
    fn push(&mut self, url: &str);
    /// Replaces the current location.
    fn replace(&mut self, url: &str);
    /// Returns the location `delta` steps away without moving, or `None` when out of range.
    fn peek(&self, delta: i32) -> Option<String>;
    /// Moves `delta` steps. A move that is out of range does nothing.
    fn go(&mut self, delta: i32);
    /// Records that the environment moved the history to `url`, for example the browser's back
    /// button. Returns how many steps it moved, so the router can undo a cancelled move with
    /// `go(-delta)`. Histories that only the router moves return 0.
    fn sync_external(&mut self, _url: &str) -> i32 {
        0
    }
}

/// An in-memory history.
#[derive(Clone, Debug)]
pub struct MemoryHistory {
    entries: Vec<String>,
    index: usize,
}

impl MemoryHistory {
    /// A history that starts at `initial`.
    pub fn new(initial: &str) -> Self {
        Self {
            entries: vec![initial.to_owned()],
            index: 0,
        }
    }

    /// The number of entries, including forward entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Always false: a history has at least its initial entry.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The position of the current entry.
    pub fn position(&self) -> usize {
        self.index
    }

    fn target(&self, delta: i32) -> Option<usize> {
        let target = i64::try_from(self.index).ok()? + i64::from(delta);
        usize::try_from(target)
            .ok()
            .filter(|t| *t < self.entries.len())
    }
}

impl History for MemoryHistory {
    fn current(&self) -> String {
        self.entries[self.index].clone()
    }

    fn push(&mut self, url: &str) {
        self.entries.truncate(self.index + 1);
        self.entries.push(url.to_owned());
        self.index += 1;
    }

    fn replace(&mut self, url: &str) {
        self.entries[self.index] = url.to_owned();
    }

    fn peek(&self, delta: i32) -> Option<String> {
        self.target(delta).map(|i| self.entries[i].clone())
    }

    fn go(&mut self, delta: i32) {
        if let Some(target) = self.target(delta) {
            self.index = target;
        }
    }

    /// Moves to the nearest entry for `url`. A location the stack never saw becomes a new entry.
    fn sync_external(&mut self, url: &str) -> i32 {
        let wanted = Location::parse(url);
        let found = (0..self.entries.len())
            .filter(|i| Location::parse(&self.entries[*i]) == wanted)
            .min_by_key(|i| i.abs_diff(self.index));
        match found {
            Some(i) => {
                let delta = i as i64 - self.index as i64;
                self.index = i;
                i32::try_from(delta).unwrap_or(0)
            }
            None => {
                self.push(url);
                0
            }
        }
    }
}
