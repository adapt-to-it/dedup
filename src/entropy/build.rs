//! Direct decoding of level 4: values built from the columns, without reassembling the §6 bytes.
use super::{check_consumed, open, unzigzag, Sink, UnpackSink, Walker, MAX_DEPTH, OFFSET_PLANE, TUPLE_MAX};
use crate::decode::{value_at, Scope};
use crate::limit;
use crate::value::{Date, Error, Value};
use crate::wire::{dec_float_off_value, dec_float_value, Reader};

/// Like `unpack` followed by reading §6, in a single pass.
pub(crate) fn unpack_values(packed: &[u8], roots: u64, shape_lens: &[usize], scope: &Scope) -> Result<Vec<Value>, Error> {
    let (sink, count) = open(packed)?;
    let mut w = Walker::new(sink, shape_lens);
    limit::charge_n(roots, limit::VALUE)?;
    let mut out = Vec::with_capacity(w.cap(0, roots));
    for _ in 0..roots {
        out.push(w.build(0, 0, scope, false)?);
    }
    check_consumed(&w, count)?;
    Ok(out)
}

impl Walker<'_, UnpackSink> {
    /// A value (§6) read from logical stream `stream`; `in_list` as in `value`.
    fn build(&mut self, stream: usize, depth: usize, scope: &Scope, in_list: bool) -> Result<Value, Error> {
        if depth > MAX_DEPTH {
            return Err(Error::BadBlock);
        }
        let mut tag = self.peek(stream)?;
        match self.str_kind(stream, tag)? {
            Some(derived) => return self.str_value(stream, derived),
            // the escape, if any, has been consumed
            None if tag == super::ESCAPE => tag = self.peek(stream)?,
            None => {}
        }
        let (ty, low) = (tag >> 4, tag & 0x0F);
        // numbers with a marker, and floats: the tag is consumed here, the payload comes from the planes
        match ty {
            // in packed streams the strings are always delimited
            0x4 => return Err(Error::BadTag(tag)),
            0x1 | 0x2 => return self.int_leaf(stream, depth, scope),
            0xD => {
                self.sink.get(stream)?;
                return self.marker_value(stream, tag);
            }
            0x3 if low <= 3 => {
                self.sink.get(stream)?;
                return if low >= 2 { self.dec_value(stream, tag) } else { self.float_value(stream, low) };
            }
            0x7 | 0x8 | 0x9 => {
                self.sink.get(stream)?;
                return self.container(stream, ty, low, depth, scope, in_list);
            }
            _ => {}
        }
        // the other tags sit entirely in the stream: `value_at` reads them
        self.leaf(stream, depth, scope)
    }

    /// The next byte of logical stream `stream`, without consuming it.
    fn peek(&self, stream: usize) -> Result<u8, Error> {
        let p = self.phys(stream)?;
        let s = self.sink.streams.get(p).ok_or(Error::BadBlock)?;
        if s.is_empty() {
            return Err(Error::Eof);
        }
        Ok(self.sink.hist[s.start])
    }

    /// Physical stream of logical stream `stream` (empty map = identity).
    fn phys(&self, stream: usize) -> Result<usize, Error> {
        if self.sink.map.is_empty() {
            Ok(stream)
        } else {
            self.sink.map.get(stream).copied().ok_or(Error::BadBlock)
        }
    }

    /// Capacity for `n` elements read from logical stream `stream`: each consumes at least one byte.
    fn cap(&self, stream: usize, n: u64) -> usize {
        let left = self.phys(stream).ok().and_then(|p| self.sink.streams.get(p)).map_or(0, |s| s.len());
        usize::try_from(n).map_or(left, |n| n.min(left))
    }

    /// Value whose whole encoding is in the stream: `value_at` reads from the part still unread.
    fn leaf(&mut self, stream: usize, depth: usize, scope: &Scope) -> Result<Value, Error> {
        let p = self.phys(stream)?;
        let range = self.sink.streams.get_mut(p).ok_or(Error::BadBlock)?;
        let mut r = Reader::new(&self.sink.hist[range.clone()]);
        let v = value_at(&mut r, scope, depth)?;
        range.start += range.len() - r.remaining();
        Ok(v)
    }

    /// Int left with its §6 bytes: a recent value like the others.
    #[inline(never)]
    fn int_leaf(&mut self, stream: usize, depth: usize, scope: &Scope) -> Result<Value, Error> {
        let v = self.leaf(stream, depth, scope)?;
        if let Value::Int(i) = v {
            self.recent.push_int(i as i128);
        }
        Ok(v)
    }

    /// A string of `stream`, delimited or derived, with the same updates as `unpack_str`.
    #[inline(never)]
    fn str_value(&mut self, stream: usize, derived: bool) -> Result<Value, Error> {
        let bytes = if derived {
            self.derived(stream)?;
            limit::charge(self.scratch.len() as u64)?;
            self.scratch.clone()
        } else {
            let r = self.sink.until_end(stream)?;
            limit::charge(r.len() as u64)?;
            self.recent.push_at(r.clone());
            self.sink.bytes(r).to_vec()
        };
        String::from_utf8(bytes).map(Value::Str).map_err(|_| Error::BadUtf8)
    }

    /// `D0`/`D1`: int or UTC date, with the same updates as `marker`.
    fn marker_value(&mut self, stream: usize, tag: u8) -> Result<Value, Error> {
        match tag & 0x0F {
            0 => {
                let delta = self.read_delta(stream)?;
                let prec = self.prec_int.get(stream);
                let v = prec.wrapping_add(delta);
                self.prec_int.set(stream, v);
                self.recent.push_int(v as i128);
                Ok(Value::Int(v))
            }
            1 => {
                let delta = self.read_delta(stream)?;
                let prec = self.prec_date.get(stream);
                let us = prec.wrapping_add(delta);
                self.prec_date.set(stream, us);
                Ok(Value::Date(Date::Timestamp(us)))
            }
            _ => Err(Error::BadTag(tag)),
        }
    }

    /// `30`/`31`: payload byte `k` from plane `p(stream, k)`, as in `value`.
    fn float_value(&mut self, stream: usize, low: u8) -> Result<Value, Error> {
        let mut buf = [0u8; 8];
        let n = if low == 0 { 4 } else { 8 };
        for (k, b) in buf[..n].iter_mut().enumerate() {
            let p = self.plane(stream, k);
            *b = self.sink.get(p)?;
        }
        if low == 0 {
            Ok(Value::Float(f32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as f64))
        } else {
            Ok(Value::Float(f64::from_le_bytes(buf)))
        }
    }

    /// `32`/`33`: scale from the stream, mantissa as a delta in the planes and offset of a `33`
    /// in the offset plane, as in `dec_float`.
    fn dec_value(&mut self, stream: usize, tag: u8) -> Result<Value, Error> {
        let s = self.sink.get(stream)?;
        let m = self.prec_dec.get(stream).wrapping_add(self.read_delta(stream)?);
        self.prec_dec.set(stream, m);
        let f = if tag == 0x33 {
            let p = self.plane(stream, OFFSET_PLANE);
            let (mut z, mut shift) = (0u64, 0);
            self.move_varint(p, |_, b| {
                z |= ((b & 0x7F) as u64) << shift;
                shift += 7;
            })?;
            dec_float_off_value(m, s, unzigzag(z))
        } else {
            dec_float_value(m, s)
        };
        f.map(Value::Float).ok_or(Error::BadTag(tag))
    }

    /// `7` list, `8` free map, `9` object with shape: children read as in `value`.
    fn container(&mut self, stream: usize, ty: u8, low: u8, depth: usize, scope: &Scope, in_list: bool) -> Result<Value, Error> {
        match ty {
            0x7 => {
                let n = self.param(stream, low, false)?;
                limit::charge_n(n, limit::VALUE)?;
                let mut items = Vec::with_capacity(self.cap(stream, n));
                if in_list && (2..=TUPLE_MAX).contains(&n) {
                    for i in 0..n as usize {
                        let t = self.tuple(stream, i);
                        items.push(self.build(t, depth + 1, scope, true)?);
                    }
                } else {
                    for _ in 0..n {
                        items.push(self.build(stream, depth + 1, scope, true)?);
                    }
                }
                Ok(Value::List(items))
            }
            0x8 => {
                let n = self.param(stream, low, false)?;
                limit::charge_n(n, limit::PAIR)?;
                let mut pairs = Vec::with_capacity(self.cap(stream, n));
                for _ in 0..n {
                    let k = self.varint(stream, false)?;
                    let key = scope.get_key(k)?.clone();
                    pairs.push((key, self.build(stream, depth + 1, scope, false)?));
                }
                Ok(Value::Map(pairs))
            }
            _ => {
                let s = self.param(stream, low, false)?;
                if s >= self.shape_lens.len() as u64 {
                    return Err(Error::BadIndex);
                }
                let s = s as usize;
                let shape = scope.get_shape(s as u64)?;
                limit::charge_n(self.shape_lens[s] as u64, limit::PAIR)?;
                let mut pairs = Vec::with_capacity(self.shape_lens[s]);
                for i in 0..self.shape_lens[s] {
                    let col = self.column(s, i);
                    let k = *shape.get(i).ok_or(Error::BadIndex)?;
                    let key = scope.get_key(k as u64)?.clone();
                    pairs.push((key, self.build(col, depth + 1, scope, false)?));
                }
                Ok(Value::Map(pairs))
            }
        }
    }
}
