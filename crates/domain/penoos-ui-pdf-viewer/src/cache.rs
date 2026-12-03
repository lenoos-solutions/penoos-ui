//! Least-recently-used cache of rendered pages.
//!
//! An entry is keyed by page, scale and rotation. The scale is kept in 1/65536 units, so two keys
//! match only when their scales agree to that precision. The budget has two limits: a count of
//! entries, and a byte total in which an entry costs `width * height * 4`. The cache does not
//! know about files or limits; the viewer keeps it in step with its window and its layers.

use std::ops::Range;
use std::sync::Arc;

use penoos_ui_pdf_render::RasterImage;

/// Entries kept when the viewer does not choose a count.
pub(crate) const DEFAULT_ENTRIES: usize = 12;
/// Bytes kept when the viewer does not choose a budget: 128 MiB.
pub(crate) const DEFAULT_BYTES: usize = 128 * 1024 * 1024;
/// Scale units per device unit in a [`PageKey`].
const SCALE_UNIT: f64 = 65_536.0;

/// Identifies one rendered page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PageKey {
    pub(crate) page: usize,
    scale: u32,
    pub(crate) rotation: u16,
}

impl PageKey {
    /// The key of `page` at `scale` (device units per point) and `rotation` in degrees.
    pub(crate) fn new(page: usize, scale: f64, rotation: u16) -> Self {
        let units = (scale * SCALE_UNIT).round().clamp(1.0, f64::from(u32::MAX));
        Self {
            page,
            scale: units as u32,
            rotation,
        }
    }

    /// The scale of the key. An image is rendered at this value, so a cached image always matches
    /// its key.
    pub(crate) fn scale(&self) -> f64 {
        f64::from(self.scale) / SCALE_UNIT
    }
}

/// Lookups answered from the cache, lookups that missed, and entries removed from the cache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    /// Lookups that found an entry.
    pub hits: usize,
    /// Lookups that found no entry.
    pub misses: usize,
    /// Entries removed to fit the budget, outside a window, or by a clear.
    pub evictions: usize,
}

/// A cached image and its cost in bytes.
struct Entry {
    key: PageKey,
    image: Arc<RasterImage>,
    bytes: usize,
}

/// LRU cache of rendered pages, least recently used first.
pub(crate) struct PageCache {
    entries: Vec<Entry>,
    max_entries: usize,
    max_bytes: usize,
    bytes: usize,
    stats: CacheStats,
}

/// Bytes an image takes in the cache: 4 per pixel.
pub(crate) fn image_bytes(image: &RasterImage) -> usize {
    image.width as usize * image.height as usize * 4
}

impl PageCache {
    /// An empty cache that holds at most `max_entries` images and `max_bytes` bytes.
    pub(crate) fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
            max_bytes,
            bytes: 0,
            stats: CacheStats::default(),
        }
    }

    /// The image under `key`, which becomes the most recently used entry. Counts a hit or a miss.
    pub(crate) fn get(&mut self, key: &PageKey) -> Option<Arc<RasterImage>> {
        match self.position(key) {
            Some(at) => {
                let entry = self.entries.remove(at);
                let image = Arc::clone(&entry.image);
                self.entries.push(entry);
                self.stats.hits += 1;
                Some(image)
            }
            None => {
                self.stats.misses += 1;
                None
            }
        }
    }

    /// Whether `key` is cached. Does not count as a lookup and does not change the order.
    pub(crate) fn contains(&self, key: &PageKey) -> bool {
        self.position(key).is_some()
    }

    /// Stores `image` under `key` as the most recently used entry, and evicts the least recently
    /// used entries until both limits hold. Replacing a key does not count as an eviction.
    ///
    /// Returns `false` and stores nothing when the image alone is over the byte budget, or when
    /// the cache holds no entries at all.
    pub(crate) fn insert(&mut self, key: PageKey, image: Arc<RasterImage>) -> bool {
        let bytes = image_bytes(&image);
        if self.max_entries == 0 || bytes > self.max_bytes {
            return false;
        }
        if let Some(at) = self.position(&key) {
            let old = self.entries.remove(at);
            self.bytes -= old.bytes;
        }
        while !self.entries.is_empty()
            && (self.entries.len() >= self.max_entries || self.bytes + bytes > self.max_bytes)
        {
            let old = self.entries.remove(0);
            self.bytes -= old.bytes;
            self.stats.evictions += 1;
        }
        self.bytes += bytes;
        self.entries.push(Entry { key, image, bytes });
        true
    }

    /// Keeps the entries for which `keep` returns true, in their order. Returns how many were
    /// removed, and counts them as evictions.
    pub(crate) fn retain(&mut self, keep: impl Fn(&PageKey) -> bool) -> usize {
        let before = self.entries.len();
        let mut kept = Vec::with_capacity(before);
        for entry in std::mem::take(&mut self.entries) {
            if keep(&entry.key) {
                kept.push(entry);
            } else {
                self.bytes -= entry.bytes;
            }
        }
        self.entries = kept;
        let dropped = before - self.entries.len();
        self.stats.evictions += dropped;
        dropped
    }

    /// Drops every entry whose page is outside `window`. Returns how many were removed.
    pub(crate) fn evict_outside(&mut self, window: &Range<usize>) -> usize {
        self.retain(|key| window.contains(&key.page))
    }

    /// Drops every entry.
    pub(crate) fn clear(&mut self) {
        self.retain(|_| false);
    }

    /// Number of cached images.
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    /// Total bytes of the cached images.
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }

    /// The entry limit and the byte budget.
    pub(crate) fn limits(&self) -> (usize, usize) {
        (self.max_entries, self.max_bytes)
    }

    /// The hit, miss and eviction counts since the cache was created.
    pub(crate) fn stats(&self) -> CacheStats {
        self.stats
    }

    fn position(&self, key: &PageKey) -> Option<usize> {
        self.entries.iter().position(|entry| entry.key == *key)
    }
}

impl Default for PageCache {
    fn default() -> Self {
        Self::new(DEFAULT_ENTRIES, DEFAULT_BYTES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(page: usize) -> PageKey {
        PageKey::new(page, 1.0, 0)
    }

    fn image(width: u32, height: u32) -> Arc<RasterImage> {
        let pixels = vec![0; width as usize * height as usize * 4];
        Arc::new(RasterImage {
            width,
            height,
            pixels,
        })
    }

    #[test]
    fn the_least_recently_used_entry_goes_first() {
        let mut cache = PageCache::new(2, usize::MAX);
        cache.insert(key(0), image(1, 1));
        cache.insert(key(1), image(1, 1));
        assert!(cache.get(&key(0)).is_some());
        cache.insert(key(2), image(1, 1));
        assert!(cache.contains(&key(0)));
        assert!(!cache.contains(&key(1)));
        assert!(cache.contains(&key(2)));
        assert_eq!(cache.stats().evictions, 1);
    }

    #[test]
    fn the_byte_budget_evicts_until_the_new_image_fits() {
        // Each 10 x 10 image costs 400 bytes, so two fit in a budget of 1000.
        let mut cache = PageCache::new(usize::MAX, 1000);
        cache.insert(key(0), image(10, 10));
        cache.insert(key(1), image(10, 10));
        cache.insert(key(2), image(10, 10));
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.bytes(), 800);
        assert!(!cache.contains(&key(0)));
        assert_eq!(cache.stats().evictions, 1);
    }

    #[test]
    fn an_image_over_the_budget_is_refused_and_evicts_nothing() {
        let mut cache = PageCache::new(usize::MAX, 500);
        assert!(cache.insert(key(0), image(10, 10)));
        assert!(!cache.insert(key(1), image(20, 20)));
        assert!(cache.contains(&key(0)));
        assert_eq!(cache.stats().evictions, 0);
    }

    #[test]
    fn replacing_a_key_keeps_one_entry_and_the_new_byte_total() {
        let mut cache = PageCache::new(4, usize::MAX);
        cache.insert(key(0), image(10, 10));
        cache.insert(key(0), image(20, 20));
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.bytes(), 1600);
        assert_eq!(cache.stats().evictions, 0);
    }

    #[test]
    fn evict_outside_drops_only_the_pages_beyond_the_window() {
        let mut cache = PageCache::new(8, usize::MAX);
        for page in 0..5 {
            cache.insert(key(page), image(1, 1));
        }
        assert_eq!(cache.evict_outside(&(2..4)), 3);
        assert!(cache.contains(&key(2)));
        assert!(cache.contains(&key(3)));
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.bytes(), 8);
    }

    #[test]
    fn hits_and_misses_are_counted_and_contains_is_not_a_lookup() {
        let mut cache = PageCache::default();
        assert!(cache.get(&key(0)).is_none());
        cache.insert(key(0), image(1, 1));
        assert!(cache.get(&key(0)).is_some());
        assert!(cache.contains(&key(0)));
        assert_eq!(
            cache.stats(),
            CacheStats {
                hits: 1,
                misses: 1,
                evictions: 0
            }
        );
    }

    #[test]
    fn keys_differ_by_scale_and_rotation() {
        assert_ne!(PageKey::new(0, 1.0, 0), PageKey::new(0, 1.5, 0));
        assert_ne!(PageKey::new(0, 1.0, 0), PageKey::new(0, 1.0, 90));
        assert_eq!(PageKey::new(3, 0.5, 0).scale(), 0.5);
    }
}
