//! Level 4 (SPEC §7.1): block data in columns, each column encoded with `huffman`.
//! Numbers (int, UTC dates, float) follow the delta and byte-plane rules.
use crate::huffman::{put_stream, read_stream, total_len};
use crate::value::{Error, PARAM_EXT};
use crate::wire::{put_tag, put_varint, put_zvarint, Reader};

mod build;
mod recent;
pub(crate) use build::unpack_values;
use recent::{Gate, Recent, MIN_LEN};
use std::ops::Range;

/// Maximum nesting depth of values.
const MAX_DEPTH: usize = 512;

/// Marker for the delta of an int (tag `D0`) and of a UTC date (tag `D1`), only in packed data.
const MARK_INT: u8 = 0xD0;
const MARK_DATE: u8 = 0xD1;

/// Strings in packed streams (§7.1): marker of a delimited string, marker of a derived string,
/// escape before a value that follows a string, terminator of the string bytes.
const MARK_STR: u8 = 0xD2;
const MARK_DERIVED: u8 = 0xFD;
const ESCAPE: u8 = 0xFE;
const STR_END: u8 = 0xFF;

/// Source of the bytes walked by the grammar. When packing, `get` reads from `data` and
/// `put` writes to the given stream; when unpacking, `get` reads from the given stream and
/// `put` writes to the output (the given stream is ignored by the output writer).
trait Sink {
    /// `true` when packing: numbers are read from `data` and written as deltas.
    const PACKING: bool;
    fn get(&mut self, stream: usize) -> Result<u8, Error>;
    fn put(&mut self, stream: usize, b: u8);
    /// `n` bytes from stream `stream` to the output (or to the stream), in bulk.
    fn copy(&mut self, stream: usize, n: usize) -> Result<(), Error>;
    /// The next byte that `get` would return, without consuming it.
    fn peek(&mut self, stream: usize) -> Result<u8, Error>;
    /// Consumes `n` bytes as `get` would and returns their range in the source.
    fn take(&mut self, stream: usize, n: usize) -> Result<Range<usize>, Error>;
    /// Unpacking: consumes the bytes of `stream` up to and including the next `STR_END` and
    /// returns the range of those before it.
    fn until_end(&mut self, stream: usize) -> Result<Range<usize>, Error>;
    /// Source bytes of a range returned by `take` or `until_end`.
    fn bytes(&self, r: Range<usize>) -> &[u8];
    /// The whole buffer the ranges of `take` and `until_end` point into.
    fn base(&self) -> &[u8];
    /// Writes the source bytes of `r` as `put` would, in bulk.
    fn copy_range(&mut self, stream: usize, r: Range<usize>);
}

struct PackSink<'a> {
    data: &'a [u8],
    pos: usize,
    streams: Vec<Vec<u8>>,
    /// order of writes to streams still below `MERGE_BELOW`: (stream, byte), consecutive runs
    /// merged. Enough to rebuild the common stream without walking the data again; at most `MERGE_BELOW`
    /// bytes recorded per stream.
    log: Vec<(u32, u32)>,
}

impl PackSink<'_> {
    /// Stream `stream` ready to receive `n` bytes, with the write logged if it is still small.
    #[inline]
    fn target(&mut self, stream: usize, n: usize) -> &mut Vec<u8> {
        // stream ids grow one at a time
        while self.streams.len() <= stream {
            self.streams.push(Vec::new());
        }
        if self.streams[stream].len() < MERGE_BELOW {
            match self.log.last_mut() {
                Some((s, len)) if *s as usize == stream => *len += n as u32,
                _ => self.log.push((stream as u32, n as u32)),
            }
        }
        &mut self.streams[stream]
    }
}

impl Sink for PackSink<'_> {
    const PACKING: bool = true;

    fn get(&mut self, _stream: usize) -> Result<u8, Error> {
        // the data comes from our own encoder: if it ends early, it is malformed
        let b = *self.data.get(self.pos).expect("entropy::pack: truncated data");
        self.pos += 1;
        Ok(b)
    }

    fn put(&mut self, stream: usize, b: u8) {
        self.target(stream, 1).push(b);
    }
    fn copy(&mut self, stream: usize, n: usize) -> Result<(), Error> {
        let src = self.data.get(self.pos..self.pos + n).expect("truncated data");
        self.target(stream, n).extend_from_slice(src);
        self.pos += n;
        Ok(())
    }

    fn peek(&mut self, _stream: usize) -> Result<u8, Error> {
        Ok(*self.data.get(self.pos).expect("entropy::pack: truncated data"))
    }

    fn take(&mut self, _stream: usize, n: usize) -> Result<Range<usize>, Error> {
        let r = self.pos..self.pos + n;
        assert!(r.end <= self.data.len(), "entropy::pack: truncated data");
        self.pos = r.end;
        Ok(r)
    }

    fn until_end(&mut self, _stream: usize) -> Result<Range<usize>, Error> {
        unreachable!("entropy::pack: the data carries string lengths")
    }

    fn bytes(&self, r: Range<usize>) -> &[u8] {
        &self.data[r]
    }

    fn base(&self) -> &[u8] {
        self.data
    }

    fn copy_range(&mut self, stream: usize, r: Range<usize>) {
        let data = self.data;
        self.target(stream, r.len()).extend_from_slice(&data[r]);
    }
}

struct UnpackSink {
    /// block history: all decoded physical streams, one after the other
    hist: Vec<u8>,
    /// part of each physical stream within `hist` still to be read
    streams: Vec<std::ops::Range<usize>>,
    /// logical → physical stream; empty = identity
    map: Vec<usize>,
    out: Vec<u8>,
}

impl UnpackSink {
    /// Part still to be read of logical stream `stream`.
    fn unread(&mut self, stream: usize) -> Result<&mut Range<usize>, Error> {
        let stream = if self.map.is_empty() { stream } else { *self.map.get(stream).ok_or(Error::BadBlock)? };
        self.streams.get_mut(stream).ok_or(Error::BadBlock)
    }
}

impl Sink for UnpackSink {
    const PACKING: bool = false;

    fn get(&mut self, stream: usize) -> Result<u8, Error> {
        let stream = if self.map.is_empty() { stream } else { *self.map.get(stream).ok_or(Error::BadBlock)? };
        let s = self.streams.get_mut(stream).ok_or(Error::BadBlock)?;
        let i = s.next().ok_or(Error::Eof)?;
        Ok(self.hist[i])
    }

    fn put(&mut self, _stream: usize, b: u8) {
        self.out.push(b);
    }

    fn copy(&mut self, stream: usize, n: usize) -> Result<(), Error> {
        let stream = if self.map.is_empty() { stream } else { *self.map.get(stream).ok_or(Error::BadBlock)? };
        let s = self.streams.get_mut(stream).ok_or(Error::BadBlock)?;
        if s.len() < n {
            return Err(Error::Eof);
        }
        self.out.extend_from_slice(&self.hist[s.start..s.start + n]);
        s.start += n;
        Ok(())
    }

    fn peek(&mut self, stream: usize) -> Result<u8, Error> {
        let s = self.unread(stream)?;
        let (i, end) = (s.start, s.end);
        if i < end { Ok(self.hist[i]) } else { Err(Error::Eof) }
    }

    fn take(&mut self, stream: usize, n: usize) -> Result<Range<usize>, Error> {
        let s = self.unread(stream)?;
        if s.len() < n {
            return Err(Error::Eof);
        }
        let r = s.start..s.start + n;
        s.start = r.end;
        Ok(r)
    }

    fn until_end(&mut self, stream: usize) -> Result<Range<usize>, Error> {
        let stream = if self.map.is_empty() { stream } else { *self.map.get(stream).ok_or(Error::BadBlock)? };
        let s = self.streams.get_mut(stream).ok_or(Error::BadBlock)?;
        let n = memchr::memchr(STR_END, &self.hist[s.clone()]).ok_or(Error::Eof)?;
        let r = s.start..s.start + n;
        s.start = r.end + 1;
        Ok(r)
    }

    fn bytes(&self, r: Range<usize>) -> &[u8] {
        &self.hist[r]
    }

    fn base(&self) -> &[u8] {
        &self.hist
    }

    fn copy_range(&mut self, _stream: usize, r: Range<usize>) {
        self.out.extend_from_slice(&self.hist[r]);
    }
}

/// Like `put_zvarint`, but on a stack buffer: (bytes, length).
fn zvarint_stack(v: i64) -> ([u8; 10], usize) {
    let mut z = ((v << 1) ^ (v >> 63)) as u64;
    let (mut buf, mut n) = ([0u8; 10], 0);
    while z >= 0x80 {
        buf[n] = z as u8 | 0x80;
        n += 1;
        z >>= 7;
    }
    buf[n] = z as u8;
    (buf, n + 1)
}

/// Longest list, element of a list, whose elements go to tuple streams (§7.1).
const TUPLE_MAX: u64 = 8;

/// Slot of `Walker::planes` for the offsets of the decimal floats `33` (§7.1).
const OFFSET_PLANE: usize = 10;

/// Slot of `Walker::planes` for the source index of the derived strings (§7.1).
const DERIVED_PLANE: usize = 11;

/// Inverse of the zigzag used by `put_zvarint`.
fn unzigzag(z: u64) -> i64 {
    ((z >> 1) as i64) ^ -((z & 1) as i64)
}

/// Last value of each stream, indexed by stream id (dense); absent = `0`.
#[derive(Default)]
struct Prec(Vec<i64>);

impl Prec {
    #[inline]
    fn get(&self, s: usize) -> i64 {
        self.0.get(s).copied().unwrap_or(0)
    }

    #[inline]
    fn set(&mut self, s: usize, v: i64) {
        if s >= self.0.len() {
            self.0.resize(s + 1, 0);
        }
        self.0[s] = v;
    }
}

/// Stream id in `table[s][k]`, taking the next free id `next` at its first appearance.
fn assign<const N: usize>(table: &mut Vec<[u32; N]>, next: &mut usize, s: usize, k: usize) -> usize {
    if s >= table.len() {
        table.resize(s + 1, [u32::MAX; N]);
    }
    let e = table[s][k];
    if e != u32::MAX {
        return e as usize;
    }
    let id = *next;
    table[s][k] = id as u32;
    *next += 1;
    id
}

/// Walks the §6 grammar for `roots` root values, assigning the §7.1 columns.
/// It is the only logic of pack and unpack: every byte goes through `Sink`.
struct Walker<'a, S> {
    sink: S,
    shape_lens: &'a [usize],
    /// column of each (shape, field) pair: `cols[s][i]`, `u32::MAX` = not yet assigned
    cols: Vec<Vec<u32>>,
    /// plane stream of each (stream, byte position) pair
    /// indexed by stream; `u32::MAX` = plane not yet assigned. k < 10 (zvarint) or < 8 (float);
    /// `OFFSET_PLANE` holds the offsets of the decimal floats `33`, `DERIVED_PLANE` the source
    /// index of the derived strings
    planes: Vec<[u32; DERIVED_PLANE + 1]>,
    /// tuple stream of each (stream, element position) pair, `u32::MAX` = not yet assigned
    tuples: Vec<[u32; TUPLE_MAX as usize]>,
    /// last int of each stream (§7.1), `0` at the start of the block
    prec_int: Prec,
    /// last UTC date of each stream (§7.1), `0` at the start of the block
    prec_date: Prec,
    /// last decimal-float mantissa of each stream (§7.1), `0` at the start of the block
    prec_dec: Prec,
    /// whether the last value of each stream is a string (§7.1); absent = no
    strs: Vec<bool>,
    /// streams whose last value is a string: `0` lets the other values skip the lookup
    str_live: usize,
    /// recent values of the walk, sources of the derived strings (§7.1)
    recent: Recent,
    /// packing: streams that keep trying derived strings
    gate: Gate,
    /// unpacking: bytes of the derived string being rebuilt
    scratch: Vec<u8>,
    /// first free id: stream 0 always exists
    next: usize,
}

impl<'a, S: Sink> Walker<'a, S> {
    fn new(sink: S, shape_lens: &'a [usize]) -> Self {
        Walker {
            sink,
            shape_lens,
            cols: Vec::new(),
            planes: Vec::new(),
            tuples: Vec::new(),
            prec_int: Prec::default(),
            prec_date: Prec::default(),
            prec_dec: Prec::default(),
            strs: Vec::new(),
            str_live: 0,
            recent: Recent::default(),
            gate: Gate::default(),
            scratch: Vec::new(),
            next: 1,
        }
    }

    fn roots(&mut self, roots: u64) -> Result<(), Error> {
        for _ in 0..roots {
            self.value(0, 0, false)?;
        }
        Ok(())
    }

    /// Column of field `i` of shape `s`: assigned at its first appearance in the walk.
    fn column(&mut self, s: usize, i: usize) -> usize {
        if s >= self.cols.len() {
            self.cols.resize_with(s + 1, Vec::new);
        }
        let row = &mut self.cols[s];
        if row.is_empty() {
            row.resize(self.shape_lens[s], u32::MAX);
        }
        let e = row[i];
        if e != u32::MAX {
            return e as usize;
        }
        let id = self.next;
        row[i] = id as u32;
        self.next += 1;
        id
    }

    /// Tuple stream of element `i` of the short lists of stream `s`: assigned at first appearance.
    fn tuple(&mut self, s: usize, i: usize) -> usize {
        assign(&mut self.tuples, &mut self.next, s, i)
    }

    /// Plane stream of byte `k` of stream `s`: assigned at first appearance, like the columns.
    fn plane(&mut self, s: usize, k: usize) -> usize {
        assign(&mut self.planes, &mut self.next, s, k)
    }

    /// LEB128 varint read from the stream; with `copy` every byte also goes to the output.
    fn varint(&mut self, stream: usize, copy: bool) -> Result<u64, Error> {
        let mut v: u64 = 0;
        for i in 0..10 {
            let b = self.sink.get(stream)?;
            if copy {
                self.sink.put(stream, b);
            }
            v |= ((b & 0x7F) as u64) << (7 * i);
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(Error::BadVarint)
    }

    /// Tag parameter: direct if < 15, otherwise a varint.
    fn param(&mut self, stream: usize, low: u8, copy: bool) -> Result<u64, Error> {
        if low < PARAM_EXT { Ok(low as u64) } else { self.varint(stream, copy) }
    }

    /// `n` payload bytes (strings, bytes, mantissa), copied into the stream.
    fn payload(&mut self, stream: usize, n: u64) -> Result<(), Error> {
        let n = usize::try_from(n).map_err(|_| Error::BadBlock)?;
        self.sink.copy(stream, n)
    }

    /// Writes the minimal §6 tag to the output (unpacking) or to the stream (packing).
    fn emit_tag(&mut self, stream: usize, ty: u8, n: u64) {
        let mut buf = Vec::new();
        put_tag(&mut buf, ty, n);
        self.put_all(stream, &buf);
    }

    fn put_all(&mut self, stream: usize, buf: &[u8]) {
        for &b in buf {
            self.sink.put(stream, b);
        }
    }

    /// Packing: writes the marker followed by the delta as a zvarint, whose bytes go to the planes.
    fn put_delta(&mut self, stream: usize, marker: u8, delta: i64) {
        self.sink.put(stream, marker);
        let (buf, nb) = zvarint_stack(delta);
        for (k, &b) in buf[..nb].iter().enumerate() {
            let p = self.plane(stream, k);
            self.sink.put(p, b);
        }
    }

    /// Unpacking: reads the delta from the stream's planes, byte `k` from plane `p(stream, k)`.
    fn read_delta(&mut self, stream: usize) -> Result<i64, Error> {
        let mut z: u64 = 0;
        for k in 0..10 {
            let p = self.plane(stream, k);
            let b = self.sink.get(p)?;
            z |= ((b & 0x7F) as u64) << (7 * k);
            if b & 0x80 == 0 {
                return Ok(unzigzag(z));
            }
        }
        Err(Error::BadVarint)
    }

    /// Packing: int (tag `1x`/`2x`). If the value fits in i64 it goes as a delta,
    /// otherwise it keeps the original encoding. Unpacking: raw int.
    fn int(&mut self, stream: usize, ty: u8, low: u8) -> Result<(), Error> {
        let n = self.param(stream, low, false)?;
        self.recent.push_int(if ty == 1 { n as i128 } else { -(n as i128) - 1 });
        if !S::PACKING {
            self.emit_tag(stream, ty, n);
            return Ok(());
        }
        match (ty, i64::try_from(n)) {
            (1, Ok(v)) => self.int_delta(stream, v),
            (2, Ok(x)) => self.int_delta(stream, !x),
            _ => self.emit_tag(stream, ty, n),
        }
        Ok(())
    }

    /// Packing: int as a delta from the stream's last int.
    fn int_delta(&mut self, stream: usize, v: i64) {
        let prec = self.prec_int.get(stream);
        self.prec_int.set(stream, v);
        self.put_delta(stream, MARK_INT, v.wrapping_sub(prec));
    }

    /// Packing: UTC instant date (`B0`) as a delta in microseconds.
    fn date_utc(&mut self, stream: usize) -> Result<(), Error> {
        let us = unzigzag(self.varint(stream, false)?);
        let prec = self.prec_date.get(stream);
        self.prec_date.set(stream, us);
        self.put_delta(stream, MARK_DATE, us.wrapping_sub(prec));
        Ok(())
    }

    /// Unpacking: rebuilds int (`D0`) or UTC date (`D1`) and rewrites them as minimal §6.
    fn marker(&mut self, stream: usize, tag: u8) -> Result<(), Error> {
        match tag & 0x0F {
            0 => {
                let delta = self.read_delta(stream)?;
                let prec = self.prec_int.get(stream);
                let v = prec.wrapping_add(delta);
                self.prec_int.set(stream, v);
                self.recent.push_int(v as i128);
                if v >= 0 {
                    self.emit_tag(stream, 1, v as u64);
                } else {
                    self.emit_tag(stream, 2, (!v) as u64);
                }
            }
            1 => {
                let delta = self.read_delta(stream)?;
                let prec = self.prec_date.get(stream);
                let us = prec.wrapping_add(delta);
                self.prec_date.set(stream, us);
                self.sink.put(stream, 0xB0);
                let mut buf = Vec::new();
                put_zvarint(&mut buf, us);
                self.put_all(stream, &buf);
            }
            _ => return Err(Error::BadTag(tag)),
        }
        Ok(())
    }

    /// Decimal float (`32`/`33`): tag and scale in the stream, mantissa as a delta in the planes,
    /// offset of a `33` in the offset plane.
    fn dec_float(&mut self, stream: usize, tag: u8) -> Result<(), Error> {
        self.sink.put(stream, tag);
        if S::PACKING {
            let m = unzigzag(self.varint(stream, false)?);
            let s = self.sink.get(stream)?;
            self.sink.put(stream, s);
            let (buf, nb) = zvarint_stack(m.wrapping_sub(self.prec_dec.get(stream)));
            self.prec_dec.set(stream, m);
            for (k, &b) in buf[..nb].iter().enumerate() {
                let p = self.plane(stream, k);
                self.sink.put(p, b);
            }
            if tag == 0x33 {
                let p = self.plane(stream, OFFSET_PLANE);
                self.move_varint(stream, |w, b| w.sink.put(p, b))?;
            }
        } else {
            let s = self.sink.get(stream)?;
            let m = self.prec_dec.get(stream).wrapping_add(self.read_delta(stream)?);
            self.prec_dec.set(stream, m);
            let mut buf = Vec::new();
            put_zvarint(&mut buf, m);
            buf.push(s);
            if tag == 0x33 {
                let p = self.plane(stream, OFFSET_PLANE);
                self.move_varint(p, |_, b| buf.push(b))?;
            }
            self.put_all(stream, &buf);
        }
        Ok(())
    }

    /// Reads the bytes of one varint from stream `from` and hands them to `to`.
    fn move_varint(&mut self, from: usize, mut to: impl FnMut(&mut Self, u8)) -> Result<(), Error> {
        for _ in 0..10 {
            let b = self.sink.get(from)?;
            to(self, b);
            if b & 0x80 == 0 {
                return Ok(());
            }
        }
        Err(Error::BadVarint)
    }

    /// Records whether the last value of `stream` is a string and returns the previous state.
    #[inline]
    fn set_str(&mut self, stream: usize, is: bool) -> bool {
        if stream >= self.strs.len() {
            if !is {
                return false;
            }
            self.strs.resize(stream + 1, false);
        }
        let was = std::mem::replace(&mut self.strs[stream], is);
        self.str_live = self.str_live + is as usize - was as usize;
        was
    }

    /// Unpacking: consumes what precedes the next value of `stream` (string marker or escape)
    /// and says whether it is a string: `Some(derived)`, or `None` for any other value.
    fn next_str(&mut self, stream: usize) -> Result<Option<bool>, Error> {
        let b = self.sink.peek(stream)?;
        self.str_kind(stream, b)
    }

    /// As `next_str`, with the next byte `b` of `stream` already peeked. Streams without
    /// strings leave at once.
    #[inline(always)]
    fn str_kind(&mut self, stream: usize, b: u8) -> Result<Option<bool>, Error> {
        if self.str_live == 0 && b < MARK_STR {
            return Ok(None);
        }
        self.str_marker(stream, b)
    }

    /// `str_kind` when the stream may hold strings: kept out of the path of the other values.
    #[inline(never)]
    fn str_marker(&mut self, stream: usize, b: u8) -> Result<Option<bool>, Error> {
        let was = self.strs.get(stream).copied().unwrap_or(false);
        if !was && b != MARK_STR && b != MARK_DERIVED {
            return Ok(None);
        }
        let kind = match (was, b) {
            (_, MARK_DERIVED) => {
                self.sink.get(stream)?;
                Some(true)
            }
            (false, _) => {
                self.sink.get(stream)?;
                Some(false)
            }
            (true, ESCAPE) => {
                self.sink.get(stream)?;
                // a string after the escape would have two encodings
                let tag = self.sink.peek(stream)?;
                if tag == MARK_STR || tag == MARK_DERIVED {
                    return Err(Error::BadTag(tag));
                }
                None
            }
            // after a string, a string has no marker
            (true, _) => Some(false),
        };
        self.set_str(stream, kind.is_some());
        Ok(kind)
    }

    /// Packing: a literal string of `stream` (tag `4x` already read) as delimited or derived.
    /// `was` says whether the previous value of the stream was a string.
    fn pack_str(&mut self, stream: usize, low: u8, was: bool) -> Result<(), Error> {
        let n = usize::try_from(self.param(stream, low, false)?).map_err(|_| Error::BadBlock)?;
        let r = self.sink.take(stream, n)?;
        debug_assert!(!self.sink.bytes(r.clone()).contains(&STR_END), "entropy::pack: string is not UTF-8");
        let mut source = None;
        if n >= MIN_LEN && self.gate.searching(stream) {
            let found = self.recent.find(self.sink.bytes(r.clone()), self.sink.base());
            if self.gate.record(stream, found.is_some()) {
                source = found;
            }
        }
        match source {
            Some((i, at, len)) => {
                self.sink.put(stream, MARK_DERIVED);
                let p = self.plane(stream, DERIVED_PLANE);
                self.sink.put(p, i as u8);
                self.sink.copy_range(stream, r.start..r.start + at);
                self.sink.put(stream, STR_END);
                self.sink.copy_range(stream, r.start + at + len..r.end);
            }
            None => {
                if !was {
                    self.sink.put(stream, MARK_STR);
                }
                self.sink.copy_range(stream, r.clone());
            }
        }
        self.sink.put(stream, STR_END);
        self.recent.push_at(r);
        Ok(())
    }

    /// Unpacking: a string of `stream`, delimited or derived, rewritten as the tag `4x` of §6.
    fn unpack_str(&mut self, stream: usize, derived: bool) -> Result<(), Error> {
        if derived {
            self.derived(stream)?;
            let bytes = std::mem::take(&mut self.scratch);
            self.emit_tag(stream, 4, bytes.len() as u64);
            self.put_all(stream, &bytes);
            self.scratch = bytes;
        } else {
            let r = self.sink.until_end(stream)?;
            self.emit_tag(stream, 4, r.len() as u64);
            self.sink.copy_range(stream, r.clone());
            self.recent.push_at(r);
        }
        Ok(())
    }

    /// Unpacking: rebuilds in `scratch` the derived string of `stream` whose marker has been
    /// read (prefix, source, suffix) and records it among the recent values.
    fn derived(&mut self, stream: usize) -> Result<(), Error> {
        let p = self.plane(stream, DERIVED_PLANE);
        let i = self.sink.get(p)? as usize;
        let prefix = self.sink.until_end(stream)?;
        let suffix = self.sink.until_end(stream)?;
        self.scratch.clear();
        self.scratch.extend_from_slice(self.sink.bytes(prefix));
        self.scratch.extend_from_slice(self.recent.get(i, self.sink.base()).ok_or(Error::BadIndex)?);
        self.scratch.extend_from_slice(self.sink.bytes(suffix));
        self.recent.push(&self.scratch);
        Ok(())
    }

    /// A value (§6). `stream` is the current stream, `depth` the nesting level.
    /// `in_list` says whether the value is an element of a list.
    fn value(&mut self, stream: usize, depth: usize, in_list: bool) -> Result<(), Error> {
        if depth > MAX_DEPTH {
            return Err(Error::BadBlock);
        }
        if !S::PACKING {
            if let Some(derived) = self.next_str(stream)? {
                return self.unpack_str(stream, derived);
            }
        }
        let tag = self.sink.get(stream)?;
        let (ty, low) = (tag >> 4, tag & 0x0F);
        if S::PACKING {
            let was = self.set_str(stream, ty == 0x4);
            if ty == 0x4 {
                return self.pack_str(stream, low, was);
            }
            if was {
                self.sink.put(stream, ESCAPE);
            }
        } else if ty == 0x4 {
            // in packed streams the strings are always delimited
            return Err(Error::BadTag(tag));
        }
        // numbers: the tag written depends on the direction, handled by the branch
        match ty {
            0x1 | 0x2 => return self.int(stream, ty, low),
            0xB if low == 0 && S::PACKING => return self.date_utc(stream),
            0xD if !S::PACKING => return self.marker(stream, tag),
            0x3 if low == 2 || low == 3 => return self.dec_float(stream, tag),
            _ => {}
        }
        // the other tags go into the stream as they are
        self.sink.put(stream, tag);
        match ty {
            // constants: null, false, true
            0x0 if low <= 2 => {}
            // float: the payload goes to the planes, byte k in plane p(S, k)
            0x3 if low <= 1 => {
                let n = if low == 0 { 4 } else { 8 };
                for k in 0..n {
                    let p = self.plane(stream, k);
                    let b = self.sink.get(p)?;
                    self.sink.put(p, b);
                }
            }
            // bytes (literal strings are handled above)
            0x6 => {
                let n = self.param(stream, low, true)?;
                self.payload(stream, n)?;
            }
            // tokenized string: token parts (even) or literal (odd)
            0x5 => {
                let parts = self.param(stream, low, true)?;
                for _ in 0..parts {
                    let p = self.varint(stream, true)?;
                    if p & 1 == 1 {
                        self.payload(stream, (p - 1) / 2)?;
                    }
                }
            }
            // list
            0x7 => {
                let n = self.param(stream, low, true)?;
                // short list inside a list: each position goes into its own tuple stream
                if in_list && (2..=TUPLE_MAX).contains(&n) {
                    for i in 0..n as usize {
                        let t = self.tuple(stream, i);
                        self.value(t, depth + 1, true)?;
                    }
                } else {
                    for _ in 0..n {
                        self.value(stream, depth + 1, true)?;
                    }
                }
            }
            // free map: key index and value
            0x8 => {
                let n = self.param(stream, low, true)?;
                for _ in 0..n {
                    self.varint(stream, true)?;
                    self.value(stream, depth + 1, false)?;
                }
            }
            // object with shape: each field goes into its own column
            0x9 => {
                let s = self.param(stream, low, true)?;
                if s >= self.shape_lens.len() as u64 {
                    return Err(Error::BadIndex);
                }
                let s = s as usize;
                for i in 0..self.shape_lens[s] {
                    let col = self.column(s, i);
                    self.value(col, depth + 1, false)?;
                }
            }
            // value reference
            0xA => {
                self.param(stream, low, true)?;
            }
            // date: zvarint/varint, with 1 or 2 numbers depending on the subtype
            0xB => {
                let n = match low {
                    0 | 2 | 3 => 1,
                    1 => 2,
                    _ => return Err(Error::BadTag(tag)),
                };
                for _ in 0..n {
                    self.varint(stream, true)?;
                }
            }
            // decimal: mantissa (zvarint or bytes) and scale
            0xC => match low {
                0 => {
                    self.varint(stream, true)?;
                    self.varint(stream, true)?;
                }
                1 => {
                    let n = self.varint(stream, true)?;
                    self.payload(stream, n)?;
                    self.varint(stream, true)?;
                }
                _ => return Err(Error::BadTag(tag)),
            },
            _ => return Err(Error::BadTag(tag)),
        }
        Ok(())
    }
}

/// Logical streams shorter than this go into the common stream (§7.1, non-normative).
const MERGE_BELOW: usize = 8192;

/// Walks the data and distributes it into streams; empty `map` = logical streams.
/// Returns the logical streams, their count and the write log (see `PackSink::log`).
fn route(data: &[u8], roots: u64, shape_lens: &[usize]) -> (Vec<Vec<u8>>, usize, Vec<(u32, u32)>) {
    let sink = PackSink { data, pos: 0, streams: vec![Vec::new()], log: Vec::new() };
    let mut w = Walker::new(sink, shape_lens);
    w.roots(roots).expect("entropy::pack: malformed data");
    assert_eq!(w.sink.pos, data.len(), "entropy::pack: leftover bytes");
    (w.sink.streams, w.next, w.sink.log)
}

/// Packs the data of a block (§6) containing `roots` root values.
/// `shape_lens[s]` = number of fields of shape `s` in the combined index space (global + Δ).
pub fn pack(data: &[u8], roots: u64, shape_lens: &[usize], optimal: bool) -> Vec<u8> {
    let (mut logical, count, log) = route(data, roots, shape_lens);
    logical.resize(count, Vec::new());
    let merged: Vec<bool> = logical.iter().map(|s| s.len() < MERGE_BELOW).collect();
    let k = merged.iter().filter(|&&m| m).count();
    let mut out = Vec::new();
    let streams = if k >= 2 {
        put_varint(&mut out, (count as u64) << 1 | 1);
        let mut bits = vec![0u8; count.div_ceil(8)];
        let common = count - k;
        for (i, &m) in merged.iter().enumerate() {
            if m {
                bits[i / 8] |= 1 << (i % 8);
            }
        }
        out.extend_from_slice(&bits);
        // common stream: the bytes of the merged streams in the order they were written
        let mut shared = Vec::with_capacity(merged.iter().zip(&logical).filter(|(m, _)| **m).map(|(_, s)| s.len()).sum());
        let mut cursor = vec![0usize; count];
        for &(s, n) in &log {
            let (s, n) = (s as usize, n as usize);
            if merged[s] {
                shared.extend_from_slice(&logical[s][cursor[s]..cursor[s] + n]);
                cursor[s] += n;
            }
        }
        let mut phys: Vec<Vec<u8>> = logical.into_iter().zip(&merged).filter(|(_, m)| !**m).map(|(s, _)| s).collect();
        debug_assert_eq!(phys.len(), common);
        phys.push(shared);
        phys
    } else {
        put_varint(&mut out, (count as u64) << 1);
        logical
    };
    let mut lz = crate::lz::LzEncoder::with_size_opt(streams.iter().map(Vec::len).sum(), optimal);
    for s in &streams {
        put_stream(&mut out, s, &mut lz);
    }
    out
}

/// Inverse of `pack`: returns exactly the original bytes of the data.
pub fn unpack(packed: &[u8], roots: u64, shape_lens: &[usize]) -> Result<Vec<u8>, Error> {
    let (mut sink, count) = open(packed)?;
    sink.out.reserve(packed.len() * 3);
    let mut w = Walker::new(sink, shape_lens);
    w.roots(roots)?;
    check_consumed(&w, count)?;
    Ok(w.sink.out)
}

/// Every stream fully consumed, and as many logical streams as the grammar uses.
fn check_consumed(w: &Walker<'_, UnpackSink>, count: usize) -> Result<(), Error> {
    if w.next != count || w.sink.streams.iter().any(|s| !s.is_empty()) {
        return Err(Error::BadBlock);
    }
    Ok(())
}

/// Reads the header, map and physical streams: returns the ready source and the number of logical streams.
fn open(packed: &[u8]) -> Result<(UnpackSink, usize), Error> {
    let mut r = Reader::new(packed);
    let head = r.varint()?;
    let count = usize::try_from(head >> 1).map_err(|_| Error::BadBlock)?;
    let mut map = Vec::new();
    let physical = if head & 1 == 1 {
        let bits = r.take(count.checked_add(7).ok_or(Error::BadBlock)? / 8)?;
        let mut next = 0;
        for i in 0..count {
            if bits[i / 8] >> (i % 8) & 1 == 0 {
                map.push(next);
                next += 1;
            } else {
                map.push(usize::MAX);
            }
        }
        let k = count - next;
        let padding = if count % 8 == 0 { 0 } else { bits[count / 8] >> (count % 8) };
        if k == 0 || padding != 0 {
            return Err(Error::BadBlock);
        }
        for m in map.iter_mut().filter(|m| **m == usize::MAX) {
            *m = next;
        }
        next + 1
    } else {
        count
    };
    let rest = &packed[packed.len() - r.remaining()..];
    let mut streams = Vec::with_capacity(physical.min(rest.len()));
    let total = total_len(rest, physical).unwrap_or(0);
    // each stream is charged as it is read; the reservation must not run ahead of the budget
    crate::limit::check(total as u64)?;
    let mut hist = Vec::with_capacity(total + crate::lz::SLACK);
    for _ in 0..physical {
        streams.push(read_stream(&mut r, &mut hist)?);
    }
    if r.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    Ok((UnpackSink { hist, streams, map, out: Vec::new() }, count))
}

#[cfg(test)]
mod tests {

    #[test]
    fn zvarint_stack_matches_put_zvarint() {
        for v in [0i64, 1, -1, 63, -64, 64, 1 << 40, -(1 << 40), i64::MAX, i64::MIN] {
            let mut want = Vec::new();
            put_zvarint(&mut want, v);
            let (buf, n) = zvarint_stack(v);
            assert_eq!(&buf[..n], &want[..]);
        }
    }
    use super::*;
    use crate::huffman::put_stream;
    use crate::wire::{put_tag, put_varint, put_zvarint, Reader};

    /// String as a token literal (§6.3): odd p, length (p-1)/2.
    fn lit(d: &mut Vec<u8>, s: &str) {
        put_varint(d, 2 * s.len() as u64 + 1);
        d.extend_from_slice(s.as_bytes());
    }

    fn roundtrip(data: &[u8], roots: u64, shape_lens: &[usize]) -> Vec<u8> {
        let packed = pack(data, roots, shape_lens, false);
        assert_eq!(unpack(&packed, roots, shape_lens).unwrap(), data);
        packed
    }

    fn stream_count(packed: &[u8]) -> u64 {
        Reader::new(packed).varint().unwrap() >> 1
    }

    /// Shapes 0 (3 fields) and 1 (2 fields); shape 1 is nested in field 2 of shape 0.
    const SHAPES: &[usize] = &[3, 2];

    fn shapes_sample() -> Vec<u8> {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 2);
        // first object
        put_tag(&mut d, 9, 0);
        put_tag(&mut d, 1, 1);
        put_tag(&mut d, 4, 5);
        d.extend_from_slice(b"Mario");
        put_tag(&mut d, 9, 1);
        put_tag(&mut d, 1, 7);
        put_tag(&mut d, 5, 2);
        put_varint(&mut d, 0);
        lit(&mut d, "ità");
        // second object
        put_tag(&mut d, 9, 0);
        put_tag(&mut d, 1, 2);
        put_tag(&mut d, 4, 4);
        d.extend_from_slice(b"Luca");
        put_tag(&mut d, 9, 1);
        put_tag(&mut d, 1, 8);
        put_tag(&mut d, 5, 2);
        put_varint(&mut d, 14);
        lit(&mut d, "ità");
        d
    }

    /// Int, UTC dates, float and decimal in a list of 4 values.
    fn numeric_sample() -> Vec<u8> {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 4);
        put_tag(&mut d, 1, 1000);
        put_tag(&mut d, 2, 5);
        put_tag(&mut d, 0xB, 0);
        put_zvarint(&mut d, 1_700_000_000_000_000);
        put_tag(&mut d, 3, 1);
        d.extend_from_slice(&0x7FF8_0000_0000_1234u64.to_le_bytes());
        d
    }

    #[test]
    fn empty() {
        let packed = roundtrip(&[], 0, &[]);
        assert_eq!(packed, vec![2, 0, 0]);
    }

    #[test]
    fn scalars_all_tags() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 15); // list with extended parameter (15 elements)
        put_tag(&mut d, 0, 0);
        put_tag(&mut d, 0, 1);
        put_tag(&mut d, 0, 2);
        put_tag(&mut d, 1, 3);
        put_tag(&mut d, 1, 300);
        put_tag(&mut d, 2, 0);
        put_tag(&mut d, 2, 999);
        put_tag(&mut d, 3, 0);
        d.extend_from_slice(&[1, 2, 3, 4]);
        put_tag(&mut d, 3, 1);
        d.extend_from_slice(&[9; 8]);
        put_tag(&mut d, 4, 2);
        d.extend_from_slice(b"ab");
        put_tag(&mut d, 4, 200);
        d.extend_from_slice(&[b'x'; 200]);
        put_tag(&mut d, 6, 3);
        d.extend_from_slice(&[1, 2, 3]);
        put_tag(&mut d, 6, 0);
        put_tag(&mut d, 0xA, 0);
        put_tag(&mut d, 0xA, 40);
        let packed = roundtrip(&d, 1, &[]);
        // stream 0, then planes (0,0)…(0,7) for the int deltas and the float payloads
        assert_eq!(stream_count(&packed), 9);
    }

    #[test]
    fn shapes_nested_columns() {
        let d = shapes_sample();
        let packed = roundtrip(&d, 1, SHAPES);
        // stream 0, columns (0,0) (0,1) (0,2) (1,0) (1,1), delta planes of (0,0) and (1,0)
        assert_eq!(stream_count(&packed), 8);
    }

    #[test]
    fn shape_index_above_15() {
        let mut shapes = vec![0usize; 15];
        shapes.push(1);
        let mut d = Vec::new();
        put_tag(&mut d, 9, 15);
        put_tag(&mut d, 1, 3);
        let packed = roundtrip(&d, 1, &shapes);
        // stream 0, field column, delta plane
        assert_eq!(stream_count(&packed), 3);
    }

    #[test]
    fn shape_list_and_map() {
        let mut d = Vec::new();
        put_tag(&mut d, 8, 2);
        put_varint(&mut d, 0);
        put_tag(&mut d, 7, 2);
        for _ in 0..2 {
            put_tag(&mut d, 9, 0);
            put_tag(&mut d, 1, 1);
            put_tag(&mut d, 0xA, 0);
        }
        put_varint(&mut d, 1);
        put_tag(&mut d, 9, 0);
        put_tag(&mut d, 0, 0);
        put_tag(&mut d, 4, 1);
        d.push(b'x');
        let packed = roundtrip(&d, 1, &[2]);
        // stream 0, two columns, delta plane of the first column
        assert_eq!(stream_count(&packed), 4);
    }

    #[test]
    fn tokenized_strings() {
        let mut d = Vec::new();
        put_tag(&mut d, 5, 4);
        put_varint(&mut d, 14); // token 7
        lit(&mut d, "ità");
        put_varint(&mut d, 1); // empty literal
        put_varint(&mut d, 0); // token 0
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn dates_and_decimals() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 7);
        put_tag(&mut d, 0xB, 0);
        put_zvarint(&mut d, -5);
        put_tag(&mut d, 0xB, 1);
        put_zvarint(&mut d, 1_700_000_000_000_000);
        put_zvarint(&mut d, 60);
        put_tag(&mut d, 0xB, 2);
        put_zvarint(&mut d, -20000);
        put_tag(&mut d, 0xB, 3);
        put_varint(&mut d, 3_600_000_000);
        put_tag(&mut d, 0xC, 0);
        put_zvarint(&mut d, 12345);
        put_varint(&mut d, 2);
        put_tag(&mut d, 0xC, 0);
        put_zvarint(&mut d, -7);
        put_varint(&mut d, 0);
        put_tag(&mut d, 0xC, 1);
        put_varint(&mut d, 3);
        d.extend_from_slice(&[0xFF, 0x01, 0x02]);
        put_varint(&mut d, 2);
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn utc_dates_roundtrip() {
        let mut d = Vec::new();
        for us in [0i64, 1_700_000_000_000_000, -5, 1_700_000_000_000_001, i64::MIN, i64::MAX] {
            put_tag(&mut d, 0xB, 0);
            put_zvarint(&mut d, us);
        }
        roundtrip(&d, 6, &[]);
    }

    #[test]
    fn int_extremes_roundtrip() {
        let mut d = Vec::new();
        put_tag(&mut d, 1, i64::MAX as u64);
        put_tag(&mut d, 2, i64::MAX as u64); // i64::MIN
        put_tag(&mut d, 1, u64::MAX); // outside i64: original bytes
        put_tag(&mut d, 2, u64::MAX); // -2^64: outside i64
        put_tag(&mut d, 1, 0);
        put_tag(&mut d, 2, 0);
        roundtrip(&d, 6, &[]);
    }

    /// A list of `n` pairs of decimal floats, the second with an offset (`33`).
    fn pairs_sample(n: i64) -> Vec<u8> {
        let mut d = Vec::new();
        put_tag(&mut d, 7, n as u64);
        for i in 0..n {
            put_tag(&mut d, 7, 2);
            put_tag(&mut d, 3, 2);
            put_zvarint(&mut d, -65_000_000 - i * 37);
            d.push(6);
            put_tag(&mut d, 3, 3);
            put_zvarint(&mut d, 43_000_000 + i * 11);
            d.push(6);
            put_zvarint(&mut d, i % 5 - 2);
        }
        d
    }

    #[test]
    fn tuple_streams_and_offsets() {
        let d = pairs_sample(300);
        let packed = roundtrip(&d, 1, &[]);
        // stream 0 with the list tags, then per position: tags and scales, one mantissa plane per
        // delta byte (2: the first delta takes 4, the others 1), and the offsets of the second
        assert_eq!(stream_count(&packed), 1 + (1 + 4) + (1 + 4 + 1));
        assert!(packed.len() < 600, "{} bytes", packed.len());

        // a pair that is not an element of a list stays in its stream: 1 + 4 planes + offsets
        let mut flat = Vec::new();
        put_tag(&mut flat, 8, 1);
        flat.push(0);
        let first = pairs_sample(1);
        flat.extend_from_slice(&first[1..]);
        let packed = roundtrip(&flat, 1, &[]);
        assert_eq!(stream_count(&packed), 1 + 4 + 1);

        // lists longer than TUPLE_MAX, or of one element, are not split
        for n in [1, TUPLE_MAX + 1] {
            let mut d = Vec::new();
            put_tag(&mut d, 7, 3);
            for _ in 0..3 {
                put_tag(&mut d, 7, n);
                for i in 0..n {
                    put_tag(&mut d, 4, 1);
                    d.push(b'a' + i as u8);
                }
            }
            assert_eq!(stream_count(&roundtrip(&d, 1, &[])), 1, "{n}");
        }
        // TUPLE_MAX strings: one stream per position, plus stream 0
        let mut d = Vec::new();
        put_tag(&mut d, 7, 3);
        for _ in 0..3 {
            put_tag(&mut d, 7, TUPLE_MAX);
            for i in 0..TUPLE_MAX {
                put_tag(&mut d, 4, 1);
                d.push(b'a' + i as u8);
            }
        }
        assert_eq!(stream_count(&roundtrip(&d, 1, &[])), 1 + TUPLE_MAX);
    }

    #[test]
    fn dec_float_column_roundtrip() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 5);
        for (m, s) in [(-6561i64, 2u8), (-6560, 2), (123_456_789, 6), (0, 0), (-(1i64 << 53), 22)] {
            put_tag(&mut d, 3, 2);
            put_zvarint(&mut d, m);
            d.push(s);
        }
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn float_column_roundtrip_nan_bits() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 4);
        put_tag(&mut d, 3, 0);
        d.extend_from_slice(&f32::NAN.to_bits().to_le_bytes());
        put_tag(&mut d, 3, 1);
        d.extend_from_slice(&0x7FF8_0000_0000_1234u64.to_le_bytes());
        put_tag(&mut d, 3, 1);
        d.extend_from_slice(&f64::NEG_INFINITY.to_bits().to_le_bytes());
        put_tag(&mut d, 3, 0);
        d.extend_from_slice(&1.5f32.to_bits().to_le_bytes());
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn increasing_ids_pack_small() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 1000);
        for i in 1..=1000u64 {
            put_tag(&mut d, 9, 0);
            put_tag(&mut d, 1, i);
        }
        let packed = roundtrip(&d, 1, &[1]);
        assert!(packed.len() < 1000 * 2);
    }

    #[test]
    fn several_roots() {
        let mut d = Vec::new();
        put_tag(&mut d, 1, 1);
        put_tag(&mut d, 4, 3);
        d.extend_from_slice(b"abc");
        put_tag(&mut d, 0, 0);
        roundtrip(&d, 3, &[]);
    }

    #[test]
    fn deep_nesting_within_limit() {
        let mut d = vec![0x71; 500];
        d.push(0x00);
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn deep_nesting_over_limit_is_rejected() {
        let mut d = vec![0x71; 600];
        d.push(0x00);
        let mut packed = Vec::new();
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &d, &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn shape_index_out_of_range_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &[0x90], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadIndex)));
    }

    #[test]
    fn stream_count_mismatch_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 4);
        put_stream(&mut packed, &[0x01], &mut crate::lz::LzEncoder::new());
        put_stream(&mut packed, &[], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn unconsumed_stream_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &[0x01, 0x02], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn reserved_marker_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &[0xD3], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadTag(0xD3))));
    }

    /// Packed data made of the given logical streams, none merged.
    fn packed_of(streams: &[&[u8]]) -> Vec<u8> {
        let mut packed = Vec::new();
        put_varint(&mut packed, (streams.len() as u64) << 1);
        let mut lz = crate::lz::LzEncoder::new();
        for s in streams {
            put_stream(&mut packed, s, &mut lz);
        }
        packed
    }

    fn str_item(d: &mut Vec<u8>, s: &str) {
        put_tag(d, 4, s.len() as u64);
        d.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn strings_are_delimited() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 5);
        str_item(&mut d, "ab");
        str_item(&mut d, "");
        put_tag(&mut d, 0, 0);
        str_item(&mut d, "cd");
        put_tag(&mut d, 6, 1);
        d.push(0xFF);
        let (streams, count, _) = route(&d, 1, &[]);
        assert_eq!(count, 1);
        // marker only on the first string of a run, escape before a value that follows a string
        assert_eq!(streams[0], [&[0x75, 0xD2][..], b"ab", &[0xFF, 0xFF, 0xFE, 0x00, 0xD2], b"cd", &[0xFF, 0xFE, 0x61, 0xFF]].concat());
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn strings_are_derived_from_recent_values() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 4);
        str_item(&mut d, "name-1");
        str_item(&mut d, "http://x/name-1/");
        put_tag(&mut d, 1, 123456);
        str_item(&mut d, "123456");
        let (streams, count, _) = route(&d, 1, &[]);
        // stream 0, source index of the derived strings, then the three delta planes of the int
        assert_eq!(count, 5);
        assert_eq!(streams[0], [&[0x74, 0xD2][..], b"name-1", &[0xFF, 0xFD], b"http://x/", &[0xFF], b"/", &[0xFF, 0xFE, 0xD0, 0xFD, 0xFF, 0xFF]].concat());
        assert_eq!(streams[1], [0, 0]);
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn malformed_strings_are_rejected() {
        // a tag 4x left in a packed stream
        assert!(matches!(unpack(&packed_of(&[&[0x41, b'a']]), 1, &[]), Err(Error::BadTag(0x41))));
        // no terminator
        assert!(matches!(unpack(&packed_of(&[&[0xD2, b'a']]), 1, &[]), Err(Error::Eof)));
        // a string marker after the escape
        let s = [0x72, 0xD2, b'a', 0xFF, 0xFE, 0xD2, b'b', 0xFF];
        assert!(matches!(unpack(&packed_of(&[&s]), 1, &[]), Err(Error::BadTag(0xD2))));
        // an escape that follows no string
        assert!(matches!(unpack(&packed_of(&[&[0xFE, 0x00]]), 1, &[]), Err(Error::BadTag(0xFE))));
        // a derived string whose source is not among the recent values
        assert!(matches!(unpack(&packed_of(&[&[0xFD, 0xFF, 0xFF], &[0]]), 1, &[]), Err(Error::BadIndex)));
        assert!(matches!(unpack(&packed_of(&[&[0x72, 0xD2, b'a', b'b', b'c', b'd', 0xFF, 0xFD, 0xFF, 0xFF], &[1]]), 1, &[]), Err(Error::BadIndex)));
    }

    #[test]
    fn trailing_bytes_are_rejected() {
        let mut packed = pack(&[0x01], 1, &[], false);
        packed.push(0);
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn truncations_and_flips_never_panic() {
        let d = shapes_sample();
        let packed = pack(&d, 1, SHAPES, false);
        for n in 0..packed.len() {
            let _ = unpack(&packed[..n], 1, SHAPES);
        }
        for i in 0..packed.len() {
            for x in [0x01u8, 0x80, 0xFF] {
                let mut p = packed.clone();
                p[i] ^= x;
                let _ = unpack(&p, 1, SHAPES);
            }
        }
    }

    #[test]
    fn numeric_truncations_and_flips_never_panic() {
        let d = numeric_sample();
        let packed = roundtrip(&d, 1, &[]);
        for n in 0..packed.len() {
            let _ = unpack(&packed[..n], 1, &[]);
        }
        for i in 0..packed.len() {
            for x in [0x01u8, 0x80, 0xFF] {
                let mut p = packed.clone();
                p[i] ^= x;
                let _ = unpack(&p, 1, &[]);
            }
        }
    }

    #[test]
    fn merged_streams_roundtrip_and_bad_maps() {
        // 40 shapes with one integer field: 40 small columns, almost all merged into the common stream
        let shapes = vec![1usize; 40];
        let mut d = Vec::new();
        crate::wire::put_tag(&mut d, 0, 0); // placeholder overwritten below
        d.clear();
        crate::wire::put_tag(&mut d, 0x7, 40); // list of 40
        for s in 0..40u64 {
            crate::wire::put_tag(&mut d, 0x9, s);
            crate::wire::put_tag(&mut d, 0x1, s * 3);
        }
        let packed = pack(&d, 1, &shapes, false);
        assert_eq!(Reader::new(&packed).varint().unwrap() & 1, 1, "merge expected");
        assert_eq!(unpack(&packed, 1, &shapes).unwrap(), d);
        // map with no bits set, or with padding bits set: rejected
        let mut bad = Vec::new();
        put_varint(&mut bad, 1 << 1 | 1);
        bad.push(0);
        put_stream(&mut bad, &[0x01], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&bad, 1, &[]), Err(Error::BadBlock)));
        let mut bad = Vec::new();
        put_varint(&mut bad, 1 << 1 | 1);
        bad.push(0b11);
        put_stream(&mut bad, &[0x01], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&bad, 1, &[]), Err(Error::BadBlock)));
        // huge header: error, no allocation
        let mut bad = Vec::new();
        put_varint(&mut bad, u64::MAX);
        assert!(unpack(&bad, 1, &[]).is_err());
    }
}