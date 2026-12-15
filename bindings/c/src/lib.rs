//! C interface for deDUP (see include/dedup.h).
use std::ffi::{c_char, c_int};
use std::fmt;
use std::panic::{self, AssertUnwindSafe};
use std::ptr;
use std::slice;

use dedup::decode::MAX_DEPTH;
use dedup::{Date, Decimal, EncodeOptions, Value};
use serde::de::{DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};

const DD_OK: c_int = 0;
const DD_ERR_ARG: c_int = -1;
const DD_ERR_STATE: c_int = -2;
const DD_ERR_UTF8: c_int = -3;
const DD_ERR_DECODE: c_int = -4;
const DD_ERR_INTERNAL: c_int = -5;
const DD_ERR_LIMIT: c_int = -6;
const DD_ERR_JSON: c_int = -7;
const DD_ERR_DEPTH: c_int = -8;

// ---- Utilities ----

/// Run `f`, catching panics: in that case return `fallback`.
fn guard<T>(fallback: T, f: impl FnOnce() -> T) -> T {
    panic::catch_unwind(AssertUnwindSafe(f)).unwrap_or(fallback)
}

/// Bytes from a pointer and length; NULL is allowed only with length 0.
fn raw_bytes<'a>(p: *const u8, len: usize) -> Option<&'a [u8]> {
    if p.is_null() {
        return if len == 0 { Some(&[]) } else { None };
    }
    // SAFETY: the caller guarantees that p points to len valid bytes.
    Some(unsafe { slice::from_raw_parts(p, len) })
}

// ---- Messages ----

#[no_mangle]
pub extern "C" fn dd_error_message(code: c_int) -> *const c_char {
    let msg: &[u8] = match code {
        DD_OK => b"no error\0",
        DD_ERR_ARG => b"null pointer or invalid argument\0",
        DD_ERR_STATE => b"event out of place\0",
        DD_ERR_UTF8 => b"string or key is not UTF-8\0",
        DD_ERR_DECODE => b"invalid message\0",
        DD_ERR_INTERNAL => b"internal error\0",
        DD_ERR_LIMIT => b"decoded data over the limit\0",
        DD_ERR_JSON => b"invalid JSON\0",
        DD_ERR_DEPTH => b"nesting deeper than 512 levels\0",
        _ => b"unknown error code\0",
    };
    msg.as_ptr() as *const c_char
}

// ---- Writing ----

enum Frame {
    List(Vec<Value>),
    /// Completed pairs and the key awaiting its value.
    Map(Vec<(dedup::Key, Value)>, Option<dedup::Key>),
}

pub struct DdWriter {
    stack: Vec<Frame>,
    roots: Vec<Value>,
    /// Keys seen since the last finish: a repeated key shares one allocation, as in a decoded
    /// message (measured on the corpus: events -33%, and a lighter drop in finish).
    keys: Keys,
}

impl DdWriter {
    /// The innermost level accepts a value if it is a root, a list, or a map with a pending key.
    fn accepts(&self) -> bool {
        match self.stack.last() {
            Some(Frame::Map(_, key)) => key.is_some(),
            _ => true,
        }
    }

    /// Insert a complete value into the open container, or among the roots.
    fn place(&mut self, v: Value) -> c_int {
        if self.stack.len() > MAX_DEPTH {
            return DD_ERR_DEPTH;
        }
        match self.stack.last_mut() {
            None => self.roots.push(v),
            Some(Frame::List(items)) => items.push(v),
            Some(Frame::Map(pairs, key)) => match key.take() {
                Some(k) => pairs.push((k, v)),
                None => return DD_ERR_STATE,
            },
        }
        DD_OK
    }

    /// Open a container; refused, as a value in `place`, beyond the decoder's nesting limit
    /// (a value at depth > MAX_DEPTH, roots at depth 0), so the tree never grows deeper.
    fn open(&mut self, frame: Frame) -> c_int {
        if self.stack.len() > MAX_DEPTH {
            return DD_ERR_DEPTH;
        }
        if !self.accepts() {
            return DD_ERR_STATE;
        }
        self.stack.push(frame);
        DD_OK
    }

    /// Close a list (`list`) or a map; on error the state is unchanged.
    fn close(&mut self, list: bool) -> c_int {
        let ok = match self.stack.last() {
            Some(Frame::List(_)) => list,
            Some(Frame::Map(_, key)) => !list && key.is_none(),
            None => false,
        };
        if !ok {
            return DD_ERR_STATE;
        }
        let frame = match self.stack.pop() {
            Some(f) => f,
            None => return DD_ERR_STATE,
        };
        if !self.accepts() {
            self.stack.push(frame);
            return DD_ERR_STATE;
        }
        let v = match frame {
            Frame::List(items) => Value::List(items),
            Frame::Map(pairs, _) => Value::Map(pairs),
        };
        self.place(v)
    }
}

/// Run `f` on the writer, with NULL and panic checks.
fn with_writer(w: *mut DdWriter, f: impl FnOnce(&mut DdWriter) -> c_int) -> c_int {
    guard(DD_ERR_INTERNAL, || {
        if w.is_null() {
            return DD_ERR_ARG;
        }
        // SAFETY: w comes from dd_writer_new and has not been freed.
        f(unsafe { &mut *w })
    })
}

#[no_mangle]
pub extern "C" fn dd_writer_new() -> *mut DdWriter {
    guard(ptr::null_mut(), || {
        Box::into_raw(Box::new(DdWriter { stack: Vec::new(), roots: Vec::new(), keys: Default::default() }))
    })
}

#[no_mangle]
pub extern "C" fn dd_writer_free(w: *mut DdWriter) {
    guard((), || {
        if !w.is_null() {
            // SAFETY: w comes from dd_writer_new and has not yet been freed.
            drop(unsafe { Box::from_raw(w) });
        }
    })
}

#[no_mangle]
pub extern "C" fn dd_null(w: *mut DdWriter) -> c_int {
    with_writer(w, |wr| wr.place(Value::Null))
}

#[no_mangle]
pub extern "C" fn dd_bool(w: *mut DdWriter, value: c_int) -> c_int {
    with_writer(w, |wr| wr.place(Value::Bool(value != 0)))
}

#[no_mangle]
pub extern "C" fn dd_int(w: *mut DdWriter, value: i64) -> c_int {
    with_writer(w, |wr| wr.place(Value::Int(value)))
}

#[no_mangle]
pub extern "C" fn dd_float(w: *mut DdWriter, value: f64) -> c_int {
    with_writer(w, |wr| wr.place(Value::Float(value)))
}

#[no_mangle]
pub extern "C" fn dd_str(w: *mut DdWriter, s: *const c_char, len: usize) -> c_int {
    with_writer(w, |wr| {
        let bytes = match raw_bytes(s as *const u8, len) {
            Some(b) => b,
            None => return DD_ERR_ARG,
        };
        let text = match std::str::from_utf8(bytes) {
            Ok(t) => t.to_owned(),
            Err(_) => return DD_ERR_UTF8,
        };
        wr.place(Value::Str(text))
    })
}

#[no_mangle]
pub extern "C" fn dd_bytes(w: *mut DdWriter, data: *const u8, len: usize) -> c_int {
    with_writer(w, |wr| {
        let bytes = match raw_bytes(data, len) {
            Some(b) => b.to_vec(),
            None => return DD_ERR_ARG,
        };
        wr.place(Value::Bytes(bytes))
    })
}

#[no_mangle]
pub extern "C" fn dd_timestamp(w: *mut DdWriter, micros: i64) -> c_int {
    with_writer(w, |wr| wr.place(Value::Date(Date::Timestamp(micros))))
}

#[no_mangle]
pub extern "C" fn dd_timestamp_tz(w: *mut DdWriter, micros: i64, offset_min: i32) -> c_int {
    with_writer(w, |wr| {
        wr.place(Value::Date(Date::TimestampTz { micros, offset_min }))
    })
}

#[no_mangle]
pub extern "C" fn dd_day(w: *mut DdWriter, days: i32) -> c_int {
    with_writer(w, |wr| wr.place(Value::Date(Date::Day(days))))
}

#[no_mangle]
pub extern "C" fn dd_time(w: *mut DdWriter, micros: u64) -> c_int {
    with_writer(w, |wr| wr.place(Value::Date(Date::Time(micros))))
}

#[no_mangle]
pub extern "C" fn dd_decimal(w: *mut DdWriter, hi: i64, lo: u64, scale: u32) -> c_int {
    with_writer(w, |wr| {
        let mantissa = ((hi as i128) << 64) | (lo as i128);
        wr.place(Value::Decimal(Decimal { mantissa, scale }))
    })
}

#[no_mangle]
pub extern "C" fn dd_list_begin(w: *mut DdWriter) -> c_int {
    with_writer(w, |wr| wr.open(Frame::List(Vec::new())))
}

#[no_mangle]
pub extern "C" fn dd_list_end(w: *mut DdWriter) -> c_int {
    with_writer(w, |wr| wr.close(true))
}

#[no_mangle]
pub extern "C" fn dd_map_begin(w: *mut DdWriter) -> c_int {
    with_writer(w, |wr| wr.open(Frame::Map(Vec::new(), None)))
}

#[no_mangle]
pub extern "C" fn dd_key(w: *mut DdWriter, k: *const c_char, len: usize) -> c_int {
    with_writer(w, |wr| {
        let bytes = match raw_bytes(k as *const u8, len) {
            Some(b) => b,
            None => return DD_ERR_ARG,
        };
        let text = match std::str::from_utf8(bytes) {
            Ok(t) => t,
            Err(_) => return DD_ERR_UTF8,
        };
        match wr.stack.last_mut() {
            Some(Frame::Map(_, key)) if key.is_none() => {
                *key = Some(intern(&mut wr.keys, text));
                DD_OK
            }
            _ => DD_ERR_STATE,
        }
    })
}

#[no_mangle]
pub extern "C" fn dd_map_end(w: *mut DdWriter) -> c_int {
    with_writer(w, |wr| wr.close(false))
}

#[no_mangle]
pub extern "C" fn dd_writer_finish(
    w: *mut DdWriter,
    level4: c_int,
    out: *mut *mut u8,
    out_len: *mut usize,
) -> c_int {
    guard(DD_ERR_INTERNAL, || {
        if w.is_null() || out.is_null() || out_len.is_null() {
            return DD_ERR_ARG;
        }
        // SAFETY: out and out_len are non-NULL and owned by the caller.
        unsafe {
            *out = ptr::null_mut();
            *out_len = 0;
        }
        // SAFETY: w comes from dd_writer_new and has not been freed.
        let wr = unsafe { &mut *w };
        if !wr.stack.is_empty() {
            return DD_ERR_STATE;
        }
        // SAFETY: see above.
        let rc = unsafe { encode_into(&wr.roots, level4, out, out_len) };
        wr.roots.clear();
        wr.keys.clear();
        rc
    })
}

/// Encode `roots` and hand the buffer over through `out` and `out_len` (freed with dd_buf_free).
/// DD_ERR_DEPTH, and no buffer, beyond the nesting limit.
///
/// # Safety
/// `out` and `out_len` must be non-NULL and writable.
unsafe fn encode_into(roots: &[Value], level4: c_int, out: *mut *mut u8, out_len: *mut usize) -> c_int {
    let opts = EncodeOptions { entropy: level4 != 0, optimal: level4 >= 2, ..Default::default() };
    let buf = match dedup::encode(roots, &opts) {
        Ok(buf) => buf.into_boxed_slice(),
        Err(_) => return DD_ERR_DEPTH,
    };
    *out_len = buf.len();
    *out = Box::into_raw(buf) as *mut u8;
    DD_OK
}

#[no_mangle]
pub extern "C" fn dd_buf_free(buf: *mut u8, len: usize) {
    guard((), || {
        if buf.is_null() {
            return;
        }
        // SAFETY: buf and len come from dd_writer_finish.
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(buf, len)) });
    })
}

// ---- JSON ----

/// A JSON document as a deDUP value: integers that fit an i64 become Int, the other numbers
/// Float, objects keep their key order. A repeated key shares one allocation, as in dd_key.
struct Json<'k>(&'k mut Keys);

type Keys = std::collections::HashSet<dedup::Key>;

fn intern(keys: &mut Keys, s: &str) -> dedup::Key {
    match keys.get(s) {
        Some(k) => k.clone(),
        None => {
            let k: dedup::Key = s.into();
            keys.insert(k.clone());
            k
        }
    }
}

impl<'de> DeserializeSeed<'de> for Json<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

/// A map key, interned.
struct JsonKey<'k>(&'k mut Keys);

impl<'de> DeserializeSeed<'de> for JsonKey<'_> {
    type Value = dedup::Key;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<dedup::Key, D::Error> {
        d.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for JsonKey<'_> {
    type Value = dedup::Key;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a JSON object key")
    }
    fn visit_str<E>(self, s: &str) -> Result<dedup::Key, E> {
        Ok(intern(self.0, s))
    }
}

impl<'de> Visitor<'de> for Json<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a JSON value")
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_bool<E>(self, b: bool) -> Result<Value, E> {
        Ok(Value::Bool(b))
    }
    fn visit_i64<E>(self, i: i64) -> Result<Value, E> {
        Ok(Value::Int(i))
    }
    fn visit_u64<E>(self, u: u64) -> Result<Value, E> {
        Ok(i64::try_from(u).map_or(Value::Float(u as f64), Value::Int))
    }
    fn visit_f64<E>(self, f: f64) -> Result<Value, E> {
        Ok(Value::Float(f))
    }
    fn visit_str<E>(self, s: &str) -> Result<Value, E> {
        Ok(Value::Str(s.to_owned()))
    }
    fn visit_string<E>(self, s: String) -> Result<Value, E> {
        Ok(Value::Str(s))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(v) = seq.next_element_seed(Json(&mut *self.0))? {
            items.push(v);
        }
        Ok(Value::List(items))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut pairs = Vec::new();
        while let Some(k) = map.next_key_seed(JsonKey(&mut *self.0))? {
            pairs.push((k, map.next_value_seed(Json(&mut *self.0))?));
        }
        Ok(Value::Map(pairs))
    }
}

#[no_mangle]
pub extern "C" fn dd_encode_json(
    json: *const c_char,
    len: usize,
    level4: c_int,
    out: *mut *mut u8,
    out_len: *mut usize,
) -> c_int {
    guard(DD_ERR_INTERNAL, || {
        if out.is_null() || out_len.is_null() {
            return DD_ERR_ARG;
        }
        // SAFETY: out and out_len are non-NULL and owned by the caller.
        unsafe {
            *out = ptr::null_mut();
            *out_len = 0;
        }
        let bytes = match raw_bytes(json as *const u8, len) {
            Some(b) => b,
            None => return DD_ERR_ARG,
        };
        let mut keys = Keys::default();
        let mut de = serde_json::Deserializer::from_slice(bytes);
        let root = match Json(&mut keys).deserialize(&mut de).and_then(|v| de.end().map(|()| v)) {
            Ok(v) => v,
            Err(_) => return DD_ERR_JSON,
        };
        // SAFETY: see above.
        unsafe { encode_into(&[root], level4, out, out_len) }
    })
}

// ---- Reading ----

#[repr(C)]
#[derive(Clone, Copy)]
pub enum DdEventType {
    Null = 1,
    Bool,
    Int,
    Float,
    Str,
    Bytes,
    ListBegin,
    ListEnd,
    MapBegin,
    Key,
    MapEnd,
    Timestamp,
    TimestampTz,
    Day,
    Time,
    Decimal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DdEvent {
    pub ty: DdEventType,
    pub i: i64,
    pub u: u64,
    pub f: f64,
    pub n: i32,
    pub data: *const u8,
    pub len: usize,
}

/// Event with no payload.
fn plain(ty: DdEventType) -> DdEvent {
    DdEvent { ty, i: 0, u: 0, f: 0.0, n: 0, data: ptr::null(), len: 0 }
}

/// Event with bytes owned by the reader's values, which stay put until dd_reader_free.
fn bytes_event(ty: DdEventType, b: &[u8]) -> DdEvent {
    DdEvent { data: b.as_ptr(), len: b.len(), ..plain(ty) }
}

fn date_event(d: Date) -> DdEvent {
    match d {
        Date::Timestamp(micros) => DdEvent { i: micros, ..plain(DdEventType::Timestamp) },
        Date::TimestampTz { micros, offset_min } => DdEvent {
            i: micros,
            n: offset_min,
            ..plain(DdEventType::TimestampTz)
        },
        Date::Day(days) => DdEvent { i: days as i64, ..plain(DdEventType::Day) },
        Date::Time(micros) => DdEvent { i: micros as i64, ..plain(DdEventType::Time) },
    }
}

/// An open container of the reader and the index of its next item. The pointers are into the
/// reader's `roots`, which nothing modifies while the reader lives.
enum Open {
    List { items: *const Value, len: usize, next: usize },
    /// `value_due`: the key of pair `next` has been returned, its value comes next.
    Map { pairs: *const (dedup::Key, Value), len: usize, next: usize, value_due: bool },
}

/// Walks the decoded values in pre-order, one event per call: no copy of the values.
pub struct DdReader {
    roots: Vec<Value>,
    next_root: usize,
    open: Vec<Open>,
}

impl DdReader {
    /// The event that starts `v`; a list or a map is opened.
    fn enter(&mut self, v: &Value) -> DdEvent {
        match v {
            Value::Null => plain(DdEventType::Null),
            Value::Bool(b) => DdEvent { i: *b as i64, ..plain(DdEventType::Bool) },
            Value::Int(i) => DdEvent { i: *i, ..plain(DdEventType::Int) },
            Value::Float(f) => DdEvent { f: *f, ..plain(DdEventType::Float) },
            Value::Str(s) => bytes_event(DdEventType::Str, s.as_bytes()),
            Value::Bytes(b) => bytes_event(DdEventType::Bytes, b),
            Value::List(items) => {
                self.open.push(Open::List { items: items.as_ptr(), len: items.len(), next: 0 });
                DdEvent { len: items.len(), ..plain(DdEventType::ListBegin) }
            }
            Value::Map(pairs) => {
                self.open.push(Open::Map { pairs: pairs.as_ptr(), len: pairs.len(), next: 0, value_due: false });
                DdEvent { len: pairs.len(), ..plain(DdEventType::MapBegin) }
            }
            Value::Date(d) => date_event(*d),
            Value::Decimal(d) => DdEvent {
                i: (d.mantissa >> 64) as i64,
                u: d.mantissa as u64,
                n: d.scale as i32,
                ..plain(DdEventType::Decimal)
            },
        }
    }

    /// The next event, `None` after the last root.
    fn next_event(&mut self) -> Option<DdEvent> {
        let v: *const Value = match self.open.last_mut() {
            None => {
                let v = self.roots.get(self.next_root)?;
                self.next_root += 1;
                v
            }
            Some(Open::List { items, len, next }) => {
                if *next == *len {
                    self.open.pop();
                    return Some(plain(DdEventType::ListEnd));
                }
                *next += 1;
                // SAFETY: next - 1 < len, the length of the list `items` points to.
                unsafe { items.add(*next - 1) }
            }
            Some(Open::Map { pairs, len, next, value_due }) => {
                if *value_due {
                    *value_due = false;
                    *next += 1;
                    // SAFETY: next - 1 < len, the length of the map `pairs` points to.
                    unsafe { &(*pairs.add(*next - 1)).1 }
                } else if *next == *len {
                    self.open.pop();
                    return Some(plain(DdEventType::MapEnd));
                } else {
                    *value_due = true;
                    // SAFETY: next < len.
                    let key = unsafe { &(*pairs.add(*next)).0 };
                    return Some(bytes_event(DdEventType::Key, key.as_bytes()));
                }
            }
        };
        // SAFETY: v points into self.roots, which stay unchanged while the reader lives.
        Some(self.enter(unsafe { &*v }))
    }
}

#[no_mangle]
pub extern "C" fn dd_reader_new(data: *const u8, len: usize, out: *mut *mut DdReader) -> c_int {
    reader_new(data, len, None, out)
}

#[no_mangle]
pub extern "C" fn dd_reader_new_limit(data: *const u8, len: usize, max_bytes: u64, out: *mut *mut DdReader) -> c_int {
    reader_new(data, len, Some(max_bytes), out)
}

fn reader_new(data: *const u8, len: usize, limit: Option<u64>, out: *mut *mut DdReader) -> c_int {
    guard(DD_ERR_INTERNAL, || {
        if out.is_null() {
            return DD_ERR_ARG;
        }
        // SAFETY: out is not NULL.
        unsafe { *out = ptr::null_mut() };
        let bytes = match raw_bytes(data, len) {
            Some(b) => b,
            None => return DD_ERR_ARG,
        };
        let roots = match limit {
            Some(max) => dedup::decode_with_limit(bytes, max),
            None => dedup::decode(bytes),
        };
        let roots = match roots {
            Ok(r) => r,
            Err(dedup::Error::Limit) => return DD_ERR_LIMIT,
            Err(_) => return DD_ERR_DECODE,
        };
        let rd = DdReader { roots, next_root: 0, open: Vec::new() };
        // SAFETY: out is not NULL.
        unsafe { *out = Box::into_raw(Box::new(rd)) };
        DD_OK
    })
}

#[no_mangle]
pub extern "C" fn dd_reader_free(r: *mut DdReader) {
    guard((), || {
        if !r.is_null() {
            // SAFETY: r comes from dd_reader_new and has not yet been freed.
            drop(unsafe { Box::from_raw(r) });
        }
    })
}

#[no_mangle]
pub extern "C" fn dd_next(r: *mut DdReader, ev: *mut DdEvent) -> c_int {
    guard(DD_ERR_INTERNAL, || {
        if r.is_null() || ev.is_null() {
            return DD_ERR_ARG;
        }
        // SAFETY: r comes from dd_reader_new and has not been freed.
        let rd = unsafe { &mut *r };
        match rd.next_event() {
            Some(e) => {
                // SAFETY: ev is not NULL.
                unsafe { *ev = e };
                1
            }
            None => 0,
        }
    })
}
