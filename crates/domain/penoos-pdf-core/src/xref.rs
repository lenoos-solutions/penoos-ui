//! Cross-reference loading: `startxref`, classic tables, cross-reference streams, `/Prev`
//! chains, object streams, and repair mode.
//!
//! The normal path follows `startxref` to the newest section and then each `/Prev` link. Entries
//! from newer sections win. If that path fails, repair mode scans the file for `N G obj` headers
//! and reads the trailer from the last `trailer` keyword or cross-reference stream.

use std::collections::HashSet;

use crate::document::Document;
use crate::lexer::{Lexer, Token};
use crate::object::{Dict, ObjRef, Object, Stream};
use crate::parse;
use crate::ranges::View;
use crate::PdfError;

/// Where an object number lives, as recorded by a cross-reference section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entry {
    Free,
    /// A plain object at a byte offset from the start of the file.
    Offset(usize),
    /// An object inside the object stream with this number.
    Compressed(u32),
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

fn expect_int(lex: &mut Lexer<'_>) -> Result<i64, PdfError> {
    match lex.next_token()? {
        Some(Token::Int(n)) => Ok(n),
        _ => Err(invalid("expected an integer in the cross-reference table")),
    }
}

fn int_key(dict: &Dict, key: &str) -> Option<i64> {
    dict.get(key).and_then(Object::as_int)
}

/// Reads a big-endian field of up to eight bytes. An empty field reads as zero.
fn field(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0, |acc, &b| acc << 8 | u64::from(b))
}

impl<'a> Document<'a> {
    /// Reads the cross-reference chain named by `startxref` and checks the catalog.
    pub(crate) fn load_normal(&mut self) -> Result<(), PdfError> {
        let start = self.startxref()?;
        self.trailer = self.load_chain(start)?;
        self.catalog().map(|_| ())
    }

    fn startxref(&self) -> Result<usize, PdfError> {
        let len = self.data.len();
        let tail_start = len.saturating_sub(1024);
        let view = self.view();
        let tail = view
            .slice(tail_start, len)
            .ok_or_else(|| invalid("startxref is not loaded"))?;
        let at = tail
            .windows(9)
            .rposition(|w| w == b"startxref")
            .ok_or_else(|| invalid("no startxref keyword"))?;
        let mut lex = Lexer::over(view, tail_start + at + 9);
        match lex.next_token()? {
            Some(Token::Int(n)) => usize::try_from(n)
                .ok()
                .filter(|&o| o < len)
                .ok_or_else(|| invalid("startxref offset is out of range")),
            _ => Err(invalid("startxref has no offset")),
        }
    }

    /// Reads the section at `start` and every `/Prev` section after it. Returns the newest
    /// trailer, with keys missing from it filled in from older trailers.
    fn load_chain(&mut self, start: usize) -> Result<Dict, PdfError> {
        let mut visited = HashSet::new();
        let mut trailer: Option<Dict> = None;
        let mut next = Some(start);
        while let Some(offset) = next.take() {
            if !visited.insert(offset) {
                break;
            }
            if visited.len() > self.limits.max_objects {
                return Err(PdfError::Limit(
                    "too many cross-reference sections".to_owned(),
                ));
            }
            let (section, hybrid) = self.read_section(offset)?;
            if let Some(stm) = hybrid {
                if visited.insert(stm) {
                    self.read_section(stm)?;
                }
            }
            next = int_key(&section, "Prev").and_then(|p| usize::try_from(p).ok());
            match trailer.as_mut() {
                None => trailer = Some(section),
                Some(newest) => {
                    for (key, value) in section.iter() {
                        if !newest.has_key(key) {
                            newest.insert(key.to_vec(), value.clone());
                        }
                    }
                }
            }
        }
        trailer.ok_or_else(|| invalid("no trailer found"))
    }

    /// Reads one section. Returns its trailer dictionary and, for a hybrid file, the offset of
    /// the cross-reference stream named by `/XRefStm`.
    fn read_section(&mut self, offset: usize) -> Result<(Dict, Option<usize>), PdfError> {
        let table_at = {
            let mut lex = Lexer::over(self.view(), offset);
            match lex.next_token()? {
                Some(Token::Keyword(k)) if k == b"xref" => Some(lex.pos()),
                _ => None,
            }
        };
        if let Some(pos) = table_at {
            return self.classic_section(pos);
        }
        let Object::Stream(stream) = self.read_at(offset, None)? else {
            return Err(invalid("cross-reference offset is not a table or stream"));
        };
        if !stream.dict.name_is("Type", "XRef") {
            return Err(invalid("cross-reference stream has the wrong /Type"));
        }
        self.xref_stream_entries(&stream)?;
        Ok((stream.dict, None))
    }

    /// Reads a classic `xref` table from `pos`, up to and including its trailer dictionary.
    fn classic_section(&mut self, pos: usize) -> Result<(Dict, Option<usize>), PdfError> {
        let (entries, trailer) = self.parse_classic_section(pos)?;
        for (num, entry) in entries {
            self.xref.entry(num).or_insert(entry);
        }
        let hybrid = int_key(&trailer, "XRefStm").and_then(|n| usize::try_from(n).ok());
        Ok((trailer, hybrid))
    }

    /// Parses the subsections and trailer of a classic table at `pos`, without changing the table.
    fn parse_classic_section(&self, pos: usize) -> Result<(Vec<(u32, Entry)>, Dict), PdfError> {
        let mut lex = Lexer::over(self.view(), pos);
        let mut entries = Vec::new();
        loop {
            match lex.next_token()? {
                Some(Token::Keyword(k)) if k == b"trailer" => break,
                Some(Token::Int(start)) => {
                    let count = expect_int(&mut lex)?;
                    if start < 0 || count < 0 {
                        return Err(invalid("negative cross-reference subsection"));
                    }
                    for i in 0..count {
                        let offset = expect_int(&mut lex)?;
                        let _generation = expect_int(&mut lex)?;
                        let num = u32::try_from(start + i)
                            .map_err(|_| invalid("object number out of range"))?;
                        let entry = match lex.next_token()? {
                            Some(Token::Keyword(k)) if k == b"n" && offset > 0 => {
                                Entry::Offset(offset as usize)
                            }
                            Some(Token::Keyword(k)) if k == b"n" || k == b"f" => Entry::Free,
                            _ => return Err(invalid("bad cross-reference entry")),
                        };
                        entries.push((num, entry));
                        if entries.len() > self.limits.max_objects {
                            return Err(PdfError::Limit(
                                "too many cross-reference entries".to_owned(),
                            ));
                        }
                    }
                }
                _ => return Err(invalid("malformed cross-reference table")),
            }
        }
        let Object::Dict(trailer) =
            parse::parse_value_at(self.view(), lex.pos(), self.limits.max_depth)?
        else {
            return Err(invalid("trailer is not a dictionary"));
        };
        Ok((entries, trailer))
    }

    /// Adds the entries of a cross-reference stream. Field widths come from `/W`, subsections
    /// from `/Index`, and the data is decoded with the stream's filters and predictor.
    fn xref_stream_entries(&mut self, stream: &Stream) -> Result<(), PdfError> {
        let widths_obj = stream
            .dict
            .get("W")
            .and_then(Object::as_array)
            .ok_or_else(|| invalid("cross-reference stream has no /W"))?;
        if widths_obj.len() != 3 {
            return Err(invalid("cross-reference /W must have three entries"));
        }
        let mut widths = [0usize; 3];
        for (slot, item) in widths.iter_mut().zip(widths_obj) {
            *slot = item
                .as_int()
                .and_then(|w| usize::try_from(w).ok())
                .filter(|&w| w <= 8)
                .ok_or_else(|| invalid("bad cross-reference field width"))?;
        }
        let row: usize = widths.iter().sum();
        if row == 0 {
            return Err(invalid("cross-reference stream has empty rows"));
        }
        let size = int_key(&stream.dict, "Size").unwrap_or(0);
        let subsections: Vec<(i64, i64)> = match stream.dict.get("Index").and_then(Object::as_array)
        {
            Some(items) => {
                if items.len() % 2 != 0 {
                    return Err(invalid("cross-reference /Index has an odd length"));
                }
                items
                    .chunks(2)
                    .map(|pair| match (pair[0].as_int(), pair[1].as_int()) {
                        (Some(start), Some(count)) if start >= 0 && count >= 0 => {
                            Ok((start, count))
                        }
                        _ => Err(invalid("bad cross-reference /Index")),
                    })
                    .collect::<Result<_, _>>()?
            }
            None => vec![(0, size.max(0))],
        };

        let data = self.stream_data(stream)?;
        let mut pos = 0usize;
        let mut total = 0usize;
        for (start, count) in subsections {
            for i in 0..count {
                let rec = data
                    .get(pos..pos + row)
                    .ok_or_else(|| invalid("cross-reference stream is truncated"))?;
                pos += row;
                let (w0, w1) = (widths[0], widths[1]);
                let kind = if w0 == 0 { 1 } else { field(&rec[..w0]) };
                let second = field(&rec[w0..w0 + w1]);
                let num =
                    u32::try_from(start + i).map_err(|_| invalid("object number out of range"))?;
                let entry = match kind {
                    0 => Some(Entry::Free),
                    1 => usize::try_from(second).ok().map(Entry::Offset),
                    2 => u32::try_from(second).ok().map(Entry::Compressed),
                    _ => None,
                };
                if let Some(entry) = entry {
                    self.xref.entry(num).or_insert(entry);
                }
                total += 1;
                if total > self.limits.max_objects {
                    return Err(PdfError::Limit(
                        "too many cross-reference entries".to_owned(),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Parses an object stream once and caches every object it holds.
    pub(crate) fn load_objstm(&self, stm: u32) -> Result<(), PdfError> {
        if !self.objstm_done.borrow_mut().insert(stm) {
            return Ok(());
        }
        let before = self.refusal_events();
        let loaded = self.parse_objstm(stm);
        // A stream that needed an unloaded range must be read again, not skipped, or its objects
        // would later read as missing.
        if loaded.is_err() && self.refusal_events() != before {
            self.objstm_done.borrow_mut().remove(&stm);
        }
        loaded
    }

    fn parse_objstm(&self, stm: u32) -> Result<(), PdfError> {
        let obj = self.object(ObjRef { num: stm, gen: 0 })?;
        let Object::Stream(stream) = &*obj else {
            return Err(invalid("object stream is not a stream"));
        };
        let count = int_key(&stream.dict, "N")
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| invalid("object stream has no /N"))?;
        let first = int_key(&stream.dict, "First")
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| invalid("object stream has no /First"))?;
        if count > self.limits.max_objects {
            return Err(PdfError::Limit(
                "object stream holds too many objects".to_owned(),
            ));
        }
        let decoded = self.stream_data(stream)?;
        let mut lex = Lexer::new(&decoded, 0);
        let mut header = Vec::with_capacity(count);
        for _ in 0..count {
            let num = expect_int(&mut lex)?;
            let offset = expect_int(&mut lex)?;
            let num = u32::try_from(num).map_err(|_| invalid("object number out of range"))?;
            let offset =
                usize::try_from(offset).map_err(|_| invalid("bad object stream offset"))?;
            header.push((num, offset));
        }
        for (num, offset) in header {
            let value =
                parse::parse_value_at(View::full(&decoded), first + offset, self.limits.max_depth)?;
            self.count_object()?;
            self.cache_if_absent(num, value);
        }
        Ok(())
    }

    /// Repair mode: rebuilds the cross-reference table from a scan of the whole file.
    pub(crate) fn repair(&mut self) -> Result<(), PdfError> {
        let max = self.limits.max_objects;
        let max_depth = self.limits.max_depth;
        let data = self.full_file()?;
        let found = scan_objects(data, max)?;
        for &(offset, num) in &found {
            self.xref.insert(num, Entry::Offset(offset));
        }

        let mut best: Option<(usize, Dict)> = None;
        for pos in find_all(data, b"trailer") {
            if let Ok(Object::Dict(d)) = parse::parse_value_at(View::full(data), pos + 7, max_depth)
            {
                if d.get("Root").is_some() {
                    keep_newer(&mut best, pos, d);
                }
            }
        }

        let mut object_streams = Vec::new();
        let mut catalog = None;
        for &(offset, num) in &found {
            let Ok(ind) = parse::parse_indirect(View::full(data), offset, max_depth) else {
                continue;
            };
            let Object::Dict(dict) = ind.value else {
                continue;
            };
            if ind.id.num != num {
                continue;
            }
            let kind = dict
                .get("Type")
                .and_then(Object::as_name)
                .unwrap_or_default()
                .to_vec();
            match kind.as_slice() {
                b"ObjStm" => object_streams.push(num),
                b"XRef" if dict.get("Root").is_some() => {
                    keep_newer(&mut best, offset, dict.clone())
                }
                b"Catalog" => catalog = Some(num),
                _ => {}
            }
        }

        let mut trailer = best.map(|(_, d)| d).unwrap_or_default();
        if trailer.get("Root").is_none() {
            let num = catalog.ok_or_else(|| invalid("no catalog found in repair scan"))?;
            trailer.insert(b"Root".to_vec(), Object::Ref(ObjRef { num, gen: 0 }));
        }
        self.trailer = trailer;
        if self.catalog().is_err() {
            let num = catalog.ok_or_else(|| invalid("no usable catalog found in repair scan"))?;
            self.trailer
                .insert(b"Root".to_vec(), Object::Ref(ObjRef { num, gen: 0 }));
            self.catalog()?;
        }
        for num in object_streams {
            if let Err(e @ PdfError::Limit(_)) = self.load_objstm(num) {
                return Err(e);
            }
        }
        Ok(())
    }

    /// Offsets of every `N G obj` header in the file, built once on first use. Used when a
    /// cross-reference offset is wrong.
    pub(crate) fn scan_map(&self) -> &std::collections::HashMap<u32, usize> {
        self.scan.get_or_init(|| {
            self.full_file()
                .and_then(|data| scan_objects(data, self.limits.max_objects))
                .map(|found| found.into_iter().map(|(off, num)| (num, off)).collect())
                .unwrap_or_default()
        })
    }
}

/// Keeps the trailer at the greater file position.
fn keep_newer(best: &mut Option<(usize, Dict)>, pos: usize, dict: Dict) {
    if best.as_ref().is_none_or(|(p, _)| pos > *p) {
        *best = Some((pos, dict));
    }
}

/// Finds every `N G obj` header, in file order. Returns the header offset and object number.
pub(crate) fn scan_objects(data: &[u8], max: usize) -> Result<Vec<(usize, u32)>, PdfError> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(at) = find(data, pos, b"obj") {
        pos = at + 3;
        if data
            .get(at + 3)
            .is_some_and(|&b| crate::lexer::is_regular(b))
        {
            continue;
        }
        let Some(gen_end) = skip_back_ws(data, at) else {
            continue;
        };
        let gen_start = skip_back_digits(data, gen_end);
        if gen_start == gen_end || gen_end - gen_start > 5 {
            continue;
        }
        let Some(num_end) = skip_back_ws(data, gen_start) else {
            continue;
        };
        let num_start = skip_back_digits(data, num_end);
        if num_start == num_end || num_end - num_start > 10 {
            continue;
        }
        if num_start > 0 && crate::lexer::is_regular(data[num_start - 1]) {
            continue;
        }
        let Some(num) = std::str::from_utf8(&data[num_start..num_end])
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        out.push((num_start, num));
        if out.len() > max {
            return Err(PdfError::Limit(format!("more than {max} objects found")));
        }
    }
    Ok(out)
}

/// Moves back over whitespace before `end`. Returns the new end, or `None` if there was none.
fn skip_back_ws(data: &[u8], end: usize) -> Option<usize> {
    let mut i = end;
    while i > 0 && crate::lexer::is_ws(data[i - 1]) {
        i -= 1;
    }
    (i < end).then_some(i)
}

/// Moves back over ASCII digits before `end`.
fn skip_back_digits(data: &[u8], end: usize) -> usize {
    let mut i = end;
    while i > 0 && data[i - 1].is_ascii_digit() {
        i -= 1;
    }
    i
}

fn find(hay: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    hay.get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| p + from)
}

fn find_all(hay: &[u8], needle: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(at) = find(hay, pos, needle) {
        out.push(at);
        pos = at + needle.len();
    }
    out
}
