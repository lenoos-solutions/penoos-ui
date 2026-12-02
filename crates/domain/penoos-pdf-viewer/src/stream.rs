//! Range-based loading of a PDF file through a [`PageSource`].
//!
//! The file is read in fixed 64 KiB chunks into a buffer the size of the file. Only the chunks that
//! were requested are filled; the rest stays zero and is never read from the source. The loader
//! reads the header and the last 64 KiB, then parses the buffer with `penoos_pdf_core::Document`.
//! This is not incremental xref parsing: when the parse fails, the requested suffix of the file
//! doubles and the whole parse runs again, until it succeeds or the suffix is the entire file.

use penoos_pdf_core::{Document, Limits, PdfError};

/// The size of every read from a source, except a read at the end of the file.
const CHUNK: u64 = 64 * 1024;
/// The first suffix that is read, which holds `startxref` and usually the xref and the page tree.
const TAIL: u64 = 64 * 1024;
/// The header is read from the start of the file.
const HEADER: u64 = 1024;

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

/// A file-sized buffer that holds only the chunks read so far. Unread bytes are zero.
pub(crate) struct ChunkedBuffer {
    data: Vec<u8>,
    loaded: Vec<bool>,
}

impl ChunkedBuffer {
    /// An empty buffer for a file of `size` bytes.
    pub(crate) fn new(size: u64) -> Result<Self, PdfError> {
        let len = usize::try_from(size)
            .map_err(|_| PdfError::Limit(format!("file of {size} bytes is too large")))?;
        Ok(Self {
            data: vec![0; len],
            loaded: vec![false; len.div_ceil(CHUNK as usize)],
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
            .loaded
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
            if self.loaded[index] {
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
            self.loaded[index] = true;
        }
        Ok(())
    }

    /// The buffer, with unread regions as zeros.
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.data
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
    /// True when the cross-reference data was rebuilt by scanning the bytes.
    pub(crate) repaired: bool,
}

/// Parses `bytes` and reads the media box and rotation of every page.
pub(crate) fn read_geometry(bytes: &[u8], limits: Limits) -> Result<Geometry, PdfError> {
    let doc = Document::open(bytes, limits)?;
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
        repaired: doc.was_repaired(),
    })
}

/// Reads the geometry of a file of `size` bytes through `source`, and the stats of the bytes read.
///
/// Reads the header and the last 64 KiB, then parses. Any failure doubles the suffix that has been
/// read and parses again. A repaired parse counts as a failure unless the whole file is loaded,
/// because a repair scan over a partial file can silently miss pages. The last failure is returned
/// once the whole file has been read.
pub(crate) fn load_geometry(
    source: &dyn PageSource,
    size: u64,
    limits: Limits,
) -> Result<(Geometry, RangeStats), PdfError> {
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
    loop {
        let attempt = read_geometry(buffer.bytes(), limits).and_then(|geometry| {
            if geometry.repaired && window < size {
                Err(PdfError::Invalid(
                    "partial file needed a repair scan".to_owned(),
                ))
            } else {
                Ok(geometry)
            }
        });
        match attempt {
            Ok(geometry) => return Ok((geometry, buffer.stats())),
            Err(err) if window >= size => return Err(err),
            Err(_) => {
                window = (window * 2).min(size);
                buffer.load(source, size - window, size)?;
            }
        }
    }
}
