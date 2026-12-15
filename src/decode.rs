//! Decoder (SPEC §4–§8).
use crate::value::{
    Date, Decimal, Error, Key, Legend, Value, B_DELTA, B_LEGEND_COPY, B_LEGEND_PACKED, F_CRC, F_ENTROPY, F_INDEX,
    F_LEGEND_PACKED, F_PLAIN, T_KMAP,
    MAGIC, T_BYTES, T_CONST, T_DATE, T_DEC, T_FLOAT, T_LIST, T_MAP, T_NINT, T_REF, T_SHAPE,
    T_STR, T_TSTR, T_UINT, VERSION,
};
use crate::limit;
use crate::wire::Reader;

/// All root values of the message, in order.
pub fn decode(bytes: &[u8]) -> Result<Vec<Value>, Error> {
    let (flags, mut global, start) = header(bytes)?;
    if flags & F_PLAIN != 0 {
        return plain(bytes, start);
    }
    let end = if flags & F_INDEX != 0 { index_offset(bytes, start)? } else { bytes.len() };
    let crc = flags & F_CRC != 0;
    let mut body = Reader { buf: &bytes[..end], pos: start };
    let mut out = Vec::new();
    while body.remaining() > 0 {
        let (vals, copy) = block(&mut body, &global, crc, flags & F_ENTROPY != 0).map_err(bad_eof)?;
        out.extend(vals);
        if let Some(legend) = copy {
            global = legend;
        }
    }
    Ok(out)
}

/// Like `decode`, for untrusted input: fails with `Error::Limit` before the decoded data would
/// take more than about `max_bytes` of memory. A few bytes of a compressed message can expand to
/// gigabytes (SPEC §14); `decode` accepts them, this function stops them. The estimate counts the
/// decoded streams, 32 bytes per value, 48 per map pair and the bytes of strings, byte strings,
/// keys and tokens; peak memory stays within a small multiple of `max_bytes`.
pub fn decode_with_limit(bytes: &[u8], max_bytes: u64) -> Result<Vec<Value>, Error> {
    limit::with(max_bytes, || decode(bytes))
}

/// `decode_block` with the memory budget of `decode_with_limit`.
pub fn decode_block_with_limit(bytes: &[u8], block_no: usize, max_bytes: u64) -> Result<Vec<Value>, Error> {
    limit::with(max_bytes, || decode_block(bytes, block_no))
}

/// Root values of a message without legend (SPEC §4.2): one stream, values up to its end.
fn plain(bytes: &[u8], start: usize) -> Result<Vec<Value>, Error> {
    let mut r = Reader { buf: bytes, pos: start };
    let mut hist = Vec::new();
    let range = crate::huffman::read_stream(&mut r, &mut hist).map_err(bad_eof)?;
    if r.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    let mut body = Reader::new(&hist[range]);
    let mut out = Vec::new();
    while body.remaining() > 0 {
        limit::charge(limit::VALUE)?;
        out.push(plain_value(&mut body, 0).map_err(bad_eof)?);
    }
    Ok(out)
}

/// A value of a message without legend: maps with the keys in full (§6.7), and no tag that
/// refers to the legend.
fn plain_value(r: &mut Reader, depth: usize) -> Result<Value, Error> {
    if depth > MAX_DEPTH {
        return Err(Error::BadBlock);
    }
    let at = r.pos;
    let (ty, low) = r.tag()?;
    match ty {
        T_LIST => {
            let n = r.param(low)?;
            limit::charge_n(n, limit::VALUE)?;
            let mut items = Vec::with_capacity(cap(n, r));
            for _ in 0..n {
                items.push(plain_value(r, depth + 1)?);
            }
            Ok(Value::List(items))
        }
        T_KMAP => {
            let n = r.param(low)?;
            limit::charge_n(n, limit::PAIR)?;
            let mut pairs = Vec::with_capacity(cap(n, r));
            for _ in 0..n {
                let len = r.varint()?;
                limit::charge(len)?;
                let key: Key = std::str::from_utf8(take64(r, len)?).map_err(|_| Error::BadUtf8)?.into();
                pairs.push((key, plain_value(r, depth + 1)?));
            }
            Ok(Value::Map(pairs))
        }
        T_MAP | T_SHAPE | T_REF | T_TSTR => Err(Error::BadIndex),
        _ => {
            // a scalar: read as in any message
            r.pos = at;
            let empty = Legend::default();
            value_at(r, &Scope { g: &empty, d: &empty }, depth)
        }
    }
}

/// Root values of block `block` only (0-based), via the index and trailer.
/// `Err(Error::BadBlock)` if the message has no index or `block` is out of range.
pub fn decode_block(bytes: &[u8], block_no: usize) -> Result<Vec<Value>, Error> {
    let (flags, global, start) = header(bytes)?;
    if flags & F_INDEX == 0 {
        return Err(Error::BadBlock);
    }
    let index_at = index_offset(bytes, start)?;
    let offset = match index_entry(bytes, index_at, block_no as u64).map_err(bad_eof)? {
        Some(off) => usize::try_from(off).map_err(|_| Error::BadBlock)?,
        None => return Err(Error::BadBlock),
    };
    if offset < start || offset >= index_at {
        return Err(Error::BadBlock);
    }
    let crc = flags & F_CRC != 0;
    let mut body = Reader { buf: &bytes[..index_at], pos: offset };
    block(&mut body, &global, crc, flags & F_ENTROPY != 0).map(|(vals, _)| vals).map_err(bad_eof)
}

/// Random access to the blocks of an indexed message: header, global legend and index are
/// parsed once, so each `block` call pays only for its own block.
pub struct BlockReader<'a> {
    bytes: &'a [u8],
    flags: u8,
    global: Legend,
    start: usize,
    index_at: usize,
    offsets: Vec<usize>,
    /// Budget of each `block` call, as in `decode_with_limit`.
    max_bytes: Option<u64>,
}

impl<'a> BlockReader<'a> {
    /// `Err(Error::BadBlock)` if the message has no index.
    pub fn new(bytes: &'a [u8]) -> Result<Self, Error> {
        Self::open(bytes, None)
    }

    /// Like `new`, for untrusted input: reading the global legend, and then each `block` call,
    /// has the memory budget `max_bytes` of `decode_with_limit`.
    pub fn with_limit(bytes: &'a [u8], max_bytes: u64) -> Result<Self, Error> {
        limit::with(max_bytes, || Self::open(bytes, Some(max_bytes)))
    }

    fn open(bytes: &'a [u8], max_bytes: Option<u64>) -> Result<Self, Error> {
        let (flags, global, start) = header(bytes)?;
        if flags & F_INDEX == 0 {
            return Err(Error::BadBlock);
        }
        let index_at = index_offset(bytes, start)?;
        let mut ir = Reader { buf: &bytes[..bytes.len() - 8], pos: index_at };
        let count = ir.varint().map_err(bad_eof)?;
        let mut offsets = Vec::with_capacity(cap(count, &ir));
        for _ in 0..count {
            let off = ir.varint().map_err(bad_eof)?;
            ir.varint().map_err(bad_eof)?;
            offsets.push(usize::try_from(off).map_err(|_| Error::BadBlock)?);
        }
        Ok(BlockReader { bytes, flags, global, start, index_at, offsets, max_bytes })
    }

    /// Number of blocks in the index.
    pub fn len(&self) -> usize {
        self.offsets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.offsets.is_empty()
    }

    /// Root values of block `block_no` (0-based), as `decode_block`.
    pub fn block(&self, block_no: usize) -> Result<Vec<Value>, Error> {
        match self.max_bytes {
            Some(max) => limit::with(max, || self.read_block(block_no)),
            None => self.read_block(block_no),
        }
    }

    fn read_block(&self, block_no: usize) -> Result<Vec<Value>, Error> {
        let offset = *self.offsets.get(block_no).ok_or(Error::BadBlock)?;
        if offset < self.start || offset >= self.index_at {
            return Err(Error::BadBlock);
        }
        let (crc, ent) = (self.flags & F_CRC != 0, self.flags & F_ENTROPY != 0);
        let mut body = Reader { buf: &self.bytes[..self.index_at], pos: offset };
        block(&mut body, &self.global, crc, ent).map(|(vals, _)| vals).map_err(bad_eof)
    }
}

/// Header (§4.1) and global legend. Returns flags, legend and the position after the header.
fn header(bytes: &[u8]) -> Result<(u8, Legend, usize), Error> {
    let mut r = Reader::new(bytes);
    if r.take(4)? != &MAGIC[..] {
        return Err(Error::BadMagic);
    }
    let version = r.u8()?;
    if version != VERSION {
        return Err(Error::UnsupportedVersion(version));
    }
    let flags = r.u8()?;
    if flags & F_PLAIN != 0 {
        // no legend field, and no other flag (§4.2)
        return if flags == F_PLAIN { Ok((flags, Legend::default(), r.pos)) } else { Err(Error::ReservedFlag) };
    }
    let global = legend_field(&mut r, flags & F_LEGEND_PACKED != 0)?;
    Ok((flags, global, r.pos))
}

/// Index offset read from the trailer (§8); must fall between `body_start` and the trailer.
fn index_offset(bytes: &[u8], body_start: usize) -> Result<usize, Error> {
    let n = bytes.len();
    if n < 8 {
        return Err(Error::Eof);
    }
    let mut t = [0u8; 8];
    t.copy_from_slice(&bytes[n - 8..]);
    let off = usize::try_from(u64::from_le_bytes(t)).map_err(|_| Error::BadBlock)?;
    if off < body_start || off > n - 8 {
        return Err(Error::BadBlock);
    }
    Ok(off)
}

/// Offset of block `block` read from the index (§8); `None` if out of range.
fn index_entry(bytes: &[u8], at: usize, block: u64) -> Result<Option<u64>, Error> {
    let mut ir = Reader { buf: &bytes[..bytes.len() - 8], pos: at };
    let count = ir.varint()?;
    if block >= count {
        return Ok(None);
    }
    let mut found = 0;
    for i in 0..=block {
        let off = ir.varint()?;
        ir.varint()?;
        if i == block {
            found = off;
        }
    }
    Ok(Some(found))
}

/// A block (§7): optional Δlegend, root values, optional CRC. Also returns the block's copy of
/// the global legend, if any: it replaces `global` from this block onward.
fn block(r: &mut Reader, global: &Legend, crc: bool, ent: bool) -> Result<(Vec<Value>, Option<Legend>), Error> {
    let start = r.pos;
    let flags = r.u8()?;
    let packed = flags & B_LEGEND_PACKED != 0;
    let copy = if flags & B_LEGEND_COPY != 0 {
        Some(legend_field(r, packed)?)
    } else {
        None
    };
    let delta = if flags & B_DELTA != 0 {
        Some(legend_field(r, packed)?)
    } else {
        None
    };
    let count = r.varint()?;
    let n = r.varint()?;
    let data = take64(r, n)?;
    if crc {
        let end = r.pos;
        let mut sum = [0u8; 4];
        sum.copy_from_slice(r.take(4)?);
        if u32::from_le_bytes(sum) != crc32c::crc32c(&r.buf[start..end]) {
            return Err(Error::Crc);
        }
    }
    let empty = Legend::default();
    let scope = Scope { g: copy.as_ref().unwrap_or(global), d: delta.as_ref().unwrap_or(&empty) };
    // Level 4 (§7.1): values are built directly from the columns.
    if ent {
        let lens: Vec<usize> = scope.g.shapes.iter().chain(scope.d.shapes.iter()).map(|s| s.len()).collect();
        let vals = crate::entropy::unpack_values(data, count, &lens, &scope)?;
        return Ok((vals, copy));
    }
    let mut dr = Reader::new(data);
    limit::charge_n(count, limit::VALUE)?;
    let mut out = Vec::with_capacity(cap(count, &dr));
    for _ in 0..count {
        out.push(value(&mut dr, &scope)?);
    }
    if dr.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    Ok((out, copy))
}

/// Index space (§5.5): the global legend, then the block's Δlegend.
pub(crate) struct Scope<'a> {
    g: &'a Legend,
    d: &'a Legend,
}

impl Scope<'_> {
    /// Key `i` of the legend: cloning it shares the text.
    pub(crate) fn get_key(&self, i: u64) -> Result<&Key, Error> {
        pick(self.g.keys.as_slice(), self.d.keys.as_slice(), i).ok_or(Error::BadIndex)
    }
    pub(crate) fn get_shape(&self, i: u64) -> Result<&[u32], Error> {
        pick(self.g.shapes.as_slice(), self.d.shapes.as_slice(), i)
            .map(Vec::as_slice)
            .ok_or(Error::BadIndex)
    }
    fn get_value(&self, i: u64) -> Result<&Value, Error> {
        pick(self.g.values.as_slice(), self.d.values.as_slice(), i).ok_or(Error::BadIndex)
    }
    fn get_token(&self, i: u64) -> Result<&[u8], Error> {
        pick(self.g.tokens.as_slice(), self.d.tokens.as_slice(), i)
            .map(Vec::as_slice)
            .ok_or(Error::BadIndex)
    }
}

fn pick<'b, T>(g: &'b [T], d: &'b [T], i: u64) -> Option<&'b T> {
    let n = g.len() as u64;
    if i < n {
        g.get(i as usize)
    } else {
        usize::try_from(i - n).ok().and_then(|j| d.get(j))
    }
}

/// A body value (§6).
/// Maximum accepted nesting (SPEC §7.1, decoder limits).
pub const MAX_DEPTH: usize = 512;

fn value(r: &mut Reader, s: &Scope) -> Result<Value, Error> {
    value_at(r, s, 0)
}

pub(crate) fn value_at(r: &mut Reader, s: &Scope, depth: usize) -> Result<Value, Error> {
    if depth > MAX_DEPTH {
        return Err(Error::BadBlock);
    }
    let (ty, low) = r.tag()?;
    match ty {
        T_LIST => {
            let n = r.param(low)?;
            limit::charge_n(n, limit::VALUE)?;
            let mut items = Vec::with_capacity(cap(n, r));
            for _ in 0..n {
                items.push(value_at(r, s, depth + 1)?);
            }
            Ok(Value::List(items))
        }
        T_MAP => {
            let n = r.param(low)?;
            limit::charge_n(n, limit::PAIR)?;
            let mut pairs = Vec::with_capacity(cap(n, r));
            for _ in 0..n {
                let k = r.varint()?;
                let key = s.get_key(k)?.clone();
                pairs.push((key, value_at(r, s, depth + 1)?));
            }
            Ok(Value::Map(pairs))
        }
        T_SHAPE => {
            let i = r.param(low)?;
            let shape = s.get_shape(i)?;
            limit::charge_n(shape.len() as u64, limit::PAIR)?;
            let mut pairs = Vec::with_capacity(shape.len());
            for &k in shape {
                let key = s.get_key(k as u64)?.clone();
                pairs.push((key, value_at(r, s, depth + 1)?));
            }
            Ok(Value::Map(pairs))
        }
        T_REF => {
            let i = r.param(low)?;
            let v = s.get_value(i)?;
            limit::charge_clone(v)?;
            Ok(v.clone())
        }
        T_TSTR => {
            let n = r.param(low)?;
            let mut buf = Vec::new();
            for _ in 0..n {
                let p = r.varint()?;
                let part = if p % 2 == 0 { s.get_token(p / 2)? } else { take64(r, (p - 1) / 2)? };
                limit::charge(part.len() as u64)?;
                buf.extend_from_slice(part);
            }
            String::from_utf8(buf).map(Value::Str).map_err(|_| Error::BadUtf8)
        }
        T_CONST | T_UINT | T_NINT | T_FLOAT | T_STR | T_BYTES | T_DATE | T_DEC => {
            scalar(r, ty, low)
        }
        _ => Err(Error::BadTag(ty << 4 | low)),
    }
}

/// Values without legend references: also used in the values section (§5.3).
fn scalar(r: &mut Reader, ty: u8, low: u8) -> Result<Value, Error> {
    let tag = ty << 4 | low;
    match ty {
        T_CONST => match low {
            0 => Ok(Value::Null),
            1 => Ok(Value::Bool(false)),
            2 => Ok(Value::Bool(true)),
            _ => Err(Error::BadTag(tag)),
        },
        T_UINT => {
            let n = r.param(low)?;
            if n > i64::MAX as u64 {
                return Err(Error::BadVarint);
            }
            Ok(Value::Int(n as i64))
        }
        T_NINT => {
            let n = r.param(low)?;
            if n > i64::MAX as u64 {
                return Err(Error::BadVarint);
            }
            Ok(Value::Int(-1 - n as i64))
        }
        T_FLOAT => match low {
            0 => {
                let mut a = [0u8; 4];
                a.copy_from_slice(r.take(4)?);
                Ok(Value::Float(f32::from_le_bytes(a) as f64))
            }
            1 => {
                let mut a = [0u8; 8];
                a.copy_from_slice(r.take(8)?);
                Ok(Value::Float(f64::from_le_bytes(a)))
            }
            2 => {
                let m = r.zvarint()?;
                let s = r.u8()?;
                crate::wire::dec_float_value(m, s).map(Value::Float).ok_or(Error::BadTag(tag))
            }
            3 => {
                let m = r.zvarint()?;
                let s = r.u8()?;
                let k = r.zvarint()?;
                crate::wire::dec_float_off_value(m, s, k).map(Value::Float).ok_or(Error::BadTag(tag))
            }
            _ => Err(Error::BadTag(tag)),
        },
        T_STR => {
            let n = r.param(low)?;
            let b = take64(r, n)?;
            limit::charge(n)?;
            String::from_utf8(b.to_vec()).map(Value::Str).map_err(|_| Error::BadUtf8)
        }
        T_BYTES => {
            let n = r.param(low)?;
            let b = take64(r, n)?;
            limit::charge(n)?;
            Ok(Value::Bytes(b.to_vec()))
        }
        T_DATE => {
            let sub = r.param(low)?;
            match sub {
                0 => Ok(Value::Date(Date::Timestamp(r.zvarint()?))),
                1 => {
                    let micros = r.zvarint()?;
                    let offset_min = i32::try_from(r.zvarint()?).map_err(|_| Error::BadVarint)?;
                    Ok(Value::Date(Date::TimestampTz { micros, offset_min }))
                }
                2 => {
                    let day = i32::try_from(r.zvarint()?).map_err(|_| Error::BadVarint)?;
                    Ok(Value::Date(Date::Day(day)))
                }
                3 => Ok(Value::Date(Date::Time(r.varint()?))),
                _ => Err(Error::BadTag(tag)),
            }
        }
        T_DEC => {
            let sub = r.param(low)?;
            match sub {
                0 => {
                    let mantissa = r.zvarint()? as i128;
                    let scale = read_scale(r)?;
                    Ok(Value::Decimal(Decimal { mantissa, scale }))
                }
                1 => {
                    let n = r.varint()?;
                    if n > 16 {
                        return Err(Error::BadTag(tag));
                    }
                    let b = r.take(n as usize)?;
                    // Two's complement: start from the sign of the first byte and scan big-endian.
                    let mut mantissa: i128 = if b.first().map_or(false, |x| x & 0x80 != 0) { -1 } else { 0 };
                    for &x in b {
                        mantissa = (mantissa << 8) | x as i128;
                    }
                    let scale = read_scale(r)?;
                    Ok(Value::Decimal(Decimal { mantissa, scale }))
                }
                _ => Err(Error::BadTag(tag)),
            }
        }
        _ => Err(Error::BadTag(tag)),
    }
}

fn read_scale(r: &mut Reader) -> Result<u32, Error> {
    u32::try_from(r.varint()?).map_err(|_| Error::BadVarint)
}

/// Legend field (§4.1, §7): length and bytes. `packed` = packed form (§5.7):
/// two streams, the text of keys and tokens and the rest of the legend.
fn legend_field(r: &mut Reader, packed: bool) -> Result<Legend, Error> {
    let n = r.varint()?;
    let body = take64(r, n)?;
    if !packed {
        return legend_bytes(body);
    }
    let mut pr = Reader::new(body);
    let mut hist = Vec::new();
    let text = crate::huffman::read_stream(&mut pr, &mut hist)?;
    let structure = crate::huffman::read_stream(&mut pr, &mut hist)?;
    let (mut tr, mut sr) = (Reader::new(&hist[text]), Reader::new(&hist[structure]));
    let legend = read_legend(&mut sr, Some(&mut tr))?;
    if pr.remaining() + tr.remaining() + sr.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    Ok(legend)
}

/// Legend (§5): four sections in order. Length 0 = empty legend.
fn legend_bytes(s: &[u8]) -> Result<Legend, Error> {
    if s.is_empty() {
        return Ok(Legend::default());
    }
    read_legend(&mut Reader::new(s), None)
}

/// With `text`, the key and token bytes are read from there instead of from `r`.
fn read_legend<'a>(r: &mut Reader<'a>, mut text: Option<&mut Reader<'a>>) -> Result<Legend, Error> {
    let nk = r.varint()?;
    let mut keys = Vec::with_capacity(cap(nk, r));
    for _ in 0..nk {
        let n = r.varint()?;
        let b = take64(text.as_deref_mut().unwrap_or(r), n)?;
        limit::charge(n)?;
        keys.push(Key::from(std::str::from_utf8(b).map_err(|_| Error::BadUtf8)?));
    }
    let ns = r.varint()?;
    let mut shapes = Vec::with_capacity(cap(ns, r));
    for _ in 0..ns {
        let nsk = r.varint()?;
        let mut shape = Vec::with_capacity(cap(nsk, r));
        for _ in 0..nsk {
            let i = r.varint()?;
            shape.push(u32::try_from(i).map_err(|_| Error::BadIndex)?);
        }
        shapes.push(shape);
    }
    let nv = r.varint()?;
    let mut values = Vec::with_capacity(cap(nv, r));
    for _ in 0..nv {
        let (ty, low) = r.tag()?;
        match ty {
            T_CONST | T_UINT | T_NINT | T_FLOAT | T_STR | T_BYTES | T_DATE | T_DEC => {
                values.push(scalar(r, ty, low)?)
            }
            _ => return Err(Error::BadTag(ty << 4 | low)),
        }
    }
    let nt = r.varint()?;
    let mut tokens = Vec::with_capacity(cap(nt, r));
    for _ in 0..nt {
        let n = r.varint()?;
        let b = take64(text.as_deref_mut().unwrap_or(r), n)?;
        limit::charge(n)?;
        tokens.push(b.to_vec());
    }
    Ok(Legend { keys, shapes, values, tokens })
}

/// End-of-data error inside a block: the block is truncated or overruns its data.
fn bad_eof(e: Error) -> Error {
    if e == Error::Eof { Error::BadBlock } else { e }
}

/// Preallocation capacity: never more than the remaining bytes (corrupt input).
fn cap(n: u64, r: &Reader) -> usize {
    n.min(r.remaining() as u64) as usize
}

fn take64<'a>(r: &mut Reader<'a>, n: u64) -> Result<&'a [u8], Error> {
    let n = usize::try_from(n).map_err(|_| Error::Eof)?;
    r.take(n)
}

#[cfg(test)]
mod limits {
    #[test]
    fn excessive_nesting_rejected() {
        use super::MAX_DEPTH;
        use crate::encode::encode_checked;
        use crate::{encode, EncodeOptions, Error, Value};
        let nest = |n: usize, inner: Value| (0..n).fold(inner, |v, _| Value::List(vec![v]));
        for opts in [EncodeOptions::default(), EncodeOptions { entropy: true, ..Default::default() }] {
            // The decoder rejects a value at depth > MAX_DEPTH (roots at depth 0) ...
            let deep = nest(MAX_DEPTH + 1, Value::Null);
            assert!(super::decode(&encode_checked(&[deep.clone()], &opts)).is_err());
            // ... and encode refuses to write one, so whatever it writes can be read.
            assert_eq!(encode(&[deep], &opts), Err(Error::Depth));
            assert_eq!(encode(&[Value::Int(1), nest(600, Value::Null)], &opts), Err(Error::Depth));
            let map = Value::Map(vec![("k".into(), nest(MAX_DEPTH, Value::Null))]);
            assert_eq!(encode(&[map], &opts), Err(Error::Depth));
            // At the limit: a scalar at depth MAX_DEPTH, an empty container at depth MAX_DEPTH.
            for ok in [nest(MAX_DEPTH, Value::Null), nest(MAX_DEPTH, Value::List(vec![]))] {
                let bytes = encode(&[ok.clone()], &opts).unwrap();
                assert_eq!(super::decode(&bytes).unwrap(), vec![ok]);
            }
        }
    }
}
