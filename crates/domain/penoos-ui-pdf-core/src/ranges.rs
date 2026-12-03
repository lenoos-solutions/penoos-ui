//! Loaded byte ranges of a file, and the read-tracking view that parsing uses over them.
//!
//! A sparse document parses a file whose bytes are only partly loaded. Every read goes through a
//! [`View`]. A read of a byte that is not loaded is refused: the view returns nothing for it and
//! records the range in [`Refusals`]. The caller then fails, so an unloaded byte is never read as
//! zero. `Document::missing_ranges` reports the recorded ranges, so a caller can load them and
//! parse again.

use std::cell::RefCell;
use std::ops::Range;

/// The byte ranges of a file that are loaded, as sorted, disjoint, non-adjacent `[start, end)`
/// spans.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadedRanges {
    spans: Vec<Range<u64>>,
}

impl LoadedRanges {
    /// A set with no bytes loaded.
    pub fn new() -> Self {
        Self::default()
    }

    /// Marks the `len` bytes at `start` as loaded. Spans that touch or overlap the new one merge
    /// with it.
    pub fn insert(&mut self, start: u64, len: u64) {
        if len == 0 {
            return;
        }
        let (mut start, mut end) = (start, start.saturating_add(len));
        let mut out = Vec::with_capacity(self.spans.len() + 1);
        let mut placed = false;
        for span in self.spans.drain(..) {
            if span.end < start {
                out.push(span);
            } else if span.start > end {
                if !placed {
                    out.push(start..end);
                    placed = true;
                }
                out.push(span);
            } else {
                start = start.min(span.start);
                end = end.max(span.end);
            }
        }
        if !placed {
            out.push(start..end);
        }
        self.spans = out;
    }

    /// Whether the `len` bytes at `start` are all loaded. An empty range is always loaded.
    pub fn contains(&self, start: u64, len: u64) -> bool {
        if len == 0 {
            return true;
        }
        let end = start.saturating_add(len);
        let at = self.spans.partition_point(|span| span.start <= start);
        at > 0 && self.spans[at - 1].end >= end
    }

    /// The loaded spans, in file order.
    pub fn spans(&self) -> &[Range<u64>] {
        &self.spans
    }
}

/// Reads that were refused because they needed bytes that are not loaded.
#[derive(Debug, Default)]
pub(crate) struct Refusals {
    /// The refused ranges, merged as in [`LoadedRanges`].
    ranges: LoadedRanges,
    /// How many reads were refused. A caller compares this before and after a read.
    pub(crate) events: u64,
    /// Start of the most recent refused range.
    pub(crate) last: u64,
}

impl Refusals {
    /// Records that the `len` bytes at `start` were needed and are not loaded.
    pub(crate) fn refuse(&mut self, start: u64, len: u64) {
        self.ranges.insert(start, len);
        self.events += 1;
        self.last = start;
    }

    /// The refused ranges, in file order.
    pub(crate) fn ranges(&self) -> &[Range<u64>] {
        self.ranges.spans()
    }
}

/// Read access to the bytes of a file. Over a sparse file, a byte that is not loaded reads as
/// nothing and is recorded as refused.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View<'a> {
    data: &'a [u8],
    /// The loaded set and the refusal log, for a sparse file. `None` when every byte is present.
    access: Option<(&'a LoadedRanges, &'a RefCell<Refusals>)>,
}

impl<'a> View<'a> {
    /// A view of bytes that are all present. No read is refused.
    pub(crate) fn full(data: &'a [u8]) -> Self {
        Self { data, access: None }
    }

    /// A view of `data` in which only the bytes in `loaded` may be read.
    pub(crate) fn sparse(
        data: &'a [u8],
        loaded: &'a LoadedRanges,
        refusals: &'a RefCell<Refusals>,
    ) -> Self {
        Self {
            data,
            access: Some((loaded, refusals)),
        }
    }

    /// The length of the whole file, loaded or not.
    pub(crate) fn size(&self) -> usize {
        self.data.len()
    }

    /// Whether `start..start + len` may be read. Records a refusal when it may not.
    fn allowed(&self, start: usize, len: usize) -> bool {
        let Some((loaded, refusals)) = self.access else {
            return true;
        };
        if loaded.contains(start as u64, len as u64) {
            return true;
        }
        refusals.borrow_mut().refuse(start as u64, len as u64);
        false
    }

    /// The byte at `index`. `None` past the end of the file, or when the byte is not loaded.
    pub(crate) fn get(&self, index: usize) -> Option<&'a u8> {
        let data: &'a [u8] = self.data;
        let byte = data.get(index)?;
        self.allowed(index, 1).then_some(byte)
    }

    /// The bytes `start..end`. `None` when the range is out of bounds or not loaded.
    pub(crate) fn slice(&self, start: usize, end: usize) -> Option<&'a [u8]> {
        if start > end || end > self.data.len() {
            return None;
        }
        let data: &'a [u8] = self.data;
        self.allowed(start, end - start).then(|| &data[start..end])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_merges_touching_and_overlapping_spans() {
        let mut loaded = LoadedRanges::new();
        loaded.insert(0, 10);
        loaded.insert(20, 10);
        loaded.insert(10, 10);
        assert_eq!(loaded.spans().len(), 1);
        assert_eq!(loaded.spans()[0], 0..30);
        loaded.insert(40, 5);
        loaded.insert(25, 30);
        assert_eq!(loaded.spans().len(), 1);
        assert_eq!(loaded.spans()[0], 0..55);
    }

    #[test]
    fn contains_needs_one_span_to_cover_the_whole_range() {
        let mut loaded = LoadedRanges::new();
        loaded.insert(10, 10);
        loaded.insert(30, 10);
        assert!(loaded.contains(12, 5));
        assert!(!loaded.contains(15, 20), "straddles a gap");
        assert!(!loaded.contains(5, 3));
        assert!(loaded.contains(0, 0), "an empty range is always loaded");
    }

    #[test]
    fn sparse_view_refuses_unloaded_bytes_and_records_them() {
        let data = [7u8; 64];
        let mut loaded = LoadedRanges::new();
        loaded.insert(0, 16);
        let refusals = RefCell::new(Refusals::default());
        let view = View::sparse(&data, &loaded, &refusals);
        assert_eq!(view.get(3), Some(&7));
        assert_eq!(view.get(40), None);
        assert!(view.slice(10, 20).is_none());
        assert_eq!(refusals.borrow().events, 2);
        assert_eq!(refusals.borrow().ranges(), &[10..20, 40..41]);
        assert_eq!(view.get(64), None, "past the end is not a refusal");
        assert_eq!(refusals.borrow().events, 2);
    }

    #[test]
    fn full_view_never_refuses() {
        let data = [1u8; 4];
        let view = View::full(&data);
        assert_eq!(view.get(3), Some(&1));
        assert_eq!(view.slice(0, 4), Some(&data[..]));
    }
}
