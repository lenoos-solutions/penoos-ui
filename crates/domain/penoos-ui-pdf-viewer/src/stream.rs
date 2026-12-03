//! Range-based loading of a PDF file through a [`PageSource`].
//!
//! The file is read in fixed 64 KiB chunks into a buffer the size of the file. Only the chunks that
//! were read are filled, and the buffer records them as a [`LoadedRanges`]. Parsing goes through
//! `Document::open_sparse`, which refuses every byte that is not loaded. A refused parse reports the
//! ranges it needs, the loader reads them, and the parse runs again. A result is used only when a
//! parse refused nothing, so a page is never drawn from zeros that were never read.
//!
//! Opening reads the header and the last 64 KiB. The tail is doubled only when the cross-reference
//! data is not in it.

use std::ops::Range;

use penoos_ui_pdf_core::{Document, Limits, LoadedRanges, PdfError};

/// The size of every read from a source, except a read at the end of the file.
const CHUNK: u64 = 64 * 1024;
/// The first suffix that is read, which holds `startxref` and usually the xref and the page tree.
const TAIL: u64 = 64 * 1024;
/// The header is read from the start of the file.
const HEADER: u64 = 1024;
/// The most parses one open or render runs. Each round reads every range the previous parse
/// refused, so this bounds the reads of a file whose needed ranges keep changing. A classic
/// cross-reference table outside the tail is refused one chunk at a time, so the bound also caps
/// such a table at this many chunks (16 MiB).
const MAX_LOAD_ROUNDS: usize = 256;

/// Random access to the bytes of a PDF file.
pub trait PageSource {
    /// Returns exactly `len` bytes starting at `offset`.
    fn read_range(&self, offset: u64, len: usize) -> Result<Vec<u8>, PdfError>;
}

/// How much of a file has been read from its source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RangeStats {
    /// Bytes read from the source, counting whole 64 KiB chunks.
    pub bytes_read: u64,
    /// Size of the file.
    pub total_bytes: u64,
    /// Chunks read from the source.
    pub chunks: usize,
}

impl RangeStats {
    /// The stats of a file that is fully in memory.
    pub(crate) fn whole(size: u64) -> Self {
        Self {
            bytes_read: size,
            total_bytes: size,
            chunks: size.div_ceil(CHUNK) as usize,
        }
    }
}

/// A file-sized buffer that holds only the chunks read so far. Unread bytes are zero, and
/// [`ChunkedBuffer::ranges`] says which bytes are real.
pub(crate) struct ChunkedBuffer {
    data: Vec<u8>,
    loaded_chunks: Vec<bool>,
    ranges: LoadedRanges,
}

impl ChunkedBuffer {
    /// An empty buffer for a file of `size` bytes.
    pub(crate) fn new(size: u64) -> Result<Self, PdfError> {
        let len = usize::try_from(size)
            .map_err(|_| PdfError::Limit(format!("file of {size} bytes is too large")))?;
        Ok(Self {
            data: vec![0; len],
            loaded_chunks: vec![false; len.div_ceil(CHUNK as usize)],
            ranges: LoadedRanges::new(),
        })
    }

    /// The bytes and chunks read so far.
    pub(crate) fn stats(&self) -> RangeStats {
        let size = self.data.len() as u64;
        let mut stats = RangeStats {
            total_bytes: size,
            ..RangeStats::default()
        };
        for (index, _) in self
            .loaded_chunks
            .iter()
            .enumerate()
            .filter(|(_, loaded)| **loaded)
        {
            stats.bytes_read += CHUNK.min(size - index as u64 * CHUNK);
            stats.chunks += 1;
        }
        stats
    }

    /// Reads every chunk that overlaps `start..end` and has not been read yet.
    pub(crate) fn load(
        &mut self,
        source: &dyn PageSource,
        start: u64,
        end: u64,
    ) -> Result<(), PdfError> {
        let size = self.data.len() as u64;
        let end = end.min(size);
        if start >= end {
            return Ok(());
        }
        for chunk in start / CHUNK..=(end - 1) / CHUNK {
            let index = chunk as usize;
            if self.loaded_chunks[index] {
                continue;
            }
            let offset = chunk * CHUNK;
            let len = CHUNK.min(size - offset) as usize;
            let bytes = source.read_range(offset, len)?;
            if bytes.len() != len {
                return Err(PdfError::Invalid(format!(
                    "source returned {} bytes at offset {offset}, expected {len}",
                    bytes.len()
                )));
            }
            let at = offset as usize;
            self.data[at..at + len].copy_from_slice(&bytes);
            self.loaded_chunks[index] = true;
            self.ranges.insert(offset, len as u64);
        }
        Ok(())
    }

    /// The buffer, with unread regions as zeros.
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.data
    }

    /// The byte ranges that hold data read from the source.
    pub(crate) fn ranges(&self) -> &LoadedRanges {
        &self.ranges
    }

    /// The buffer as an owned vector.
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.data
    }
}

/// The geometry of one page, as read from the page tree.
pub(crate) struct PageSize {
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) rotate: i64,
}

/// What the viewer needs from a file: its version and the size of every page.
pub(crate) struct Geometry {
    pub(crate) version: (u32, u32),
    pub(crate) pages: Vec<PageSize>,
}

/// Reads the page geometry of a document.
fn geometry_of(doc: &Document<'_>) -> Result<Geometry, PdfError> {
    let count = doc.page_count()?;
    let mut pages = Vec::with_capacity(count);
    for index in 0..count {
        let info = doc.page(index)?;
        pages.push(PageSize {
            width: info.width(),
            height: info.height(),
            rotate: info.rotate,
        });
    }
    Ok(Geometry {
        version: doc.version(),
        pages,
    })
}

/// Parses `bytes` in full and reads the geometry.
pub(crate) fn read_geometry(bytes: &[u8], limits: Limits) -> Result<Geometry, PdfError> {
    geometry_of(&Document::open(bytes, limits)?)
}

/// Parses the bytes loaded so far with `parse`. Returns the result and the ranges that the parse
/// refused. The result is only final when no range was refused.
fn parse_loaded<T>(
    buffer: &ChunkedBuffer,
    limits: Limits,
    parse: impl FnOnce(&Document<'_>) -> Result<T, PdfError>,
) -> (Result<T, PdfError>, Vec<Range<u64>>) {
    match Document::open_sparse(buffer.bytes(), buffer.ranges(), limits) {
        Ok(doc) => {
            let result = parse(&doc);
            (result, doc.missing_ranges())
        }
        Err(err) => (Err(err), Vec::new()),
    }
}

/// Reads each range in `missing` from `source`.
fn load_ranges(
    source: &dyn PageSource,
    buffer: &mut ChunkedBuffer,
    missing: &[Range<u64>],
) -> Result<(), PdfError> {
    for range in missing {
        buffer.load(source, range.start, range.end)?;
    }
    Ok(())
}

/// Runs `parse` over the bytes loaded so far until a run refuses no range, then returns its result.
/// Every range a run refuses is read from `source` before the next run. Fails after
/// `MAX_LOAD_ROUNDS` runs.
pub(crate) fn settle<T>(
    source: &dyn PageSource,
    buffer: &mut ChunkedBuffer,
    limits: Limits,
    parse: impl Fn(&Document<'_>) -> Result<T, PdfError>,
) -> Result<T, PdfError> {
    for _ in 0..MAX_LOAD_ROUNDS {
        let (result, missing) = parse_loaded(buffer, limits, &parse);
        if missing.is_empty() {
            return result;
        }
        load_ranges(source, buffer, &missing)?;
    }
    Err(PdfError::Invalid(format!(
        "the file still needed unloaded ranges after {MAX_LOAD_ROUNDS} reads"
    )))
}

/// Reads the geometry of a file of `size` bytes through `source`. Returns the geometry and the
/// buffer that holds the bytes read, so a later render reads nothing twice.
///
/// Reads the header and the last 64 KiB, then parses. A parse that refused a range reads it and
/// parses again. A parse that failed without refusing anything has no cross-reference data in the
/// tail, so the suffix doubles and the parse runs again, until it succeeds or the suffix is the
/// whole file.
pub(crate) fn load_geometry(
    source: &dyn PageSource,
    size: u64,
    limits: Limits,
) -> Result<(Geometry, ChunkedBuffer), PdfError> {
    if size > limits.max_bytes as u64 {
        return Err(PdfError::Limit(format!(
            "file is {size} bytes, limit is {}",
            limits.max_bytes
        )));
    }
    if size < 8 {
        return Err(PdfError::Invalid(
            "file is shorter than a PDF header".to_owned(),
        ));
    }
    let mut buffer = ChunkedBuffer::new(size)?;
    buffer.load(source, 0, HEADER)?;
    let mut window = TAIL.min(size);
    buffer.load(source, size - window, size)?;
    for _ in 0..MAX_LOAD_ROUNDS {
        let (result, missing) = parse_loaded(&buffer, limits, geometry_of);
        if !missing.is_empty() {
            load_ranges(source, &mut buffer, &missing)?;
            continue;
        }
        match result {
            Ok(geometry) => return Ok((geometry, buffer)),
            Err(_) if window < size => {
                window = (window * 2).min(size);
                buffer.load(source, size - window, size)?;
            }
            Err(err) => return Err(err),
        }
    }
    Err(PdfError::Invalid(format!(
        "the file still needed unloaded ranges after {MAX_LOAD_ROUNDS} reads"
    )))
}
