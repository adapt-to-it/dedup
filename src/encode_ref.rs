//! Frozen reference of the v0 encoder (test only): the optimized encoder must produce the same bytes.
use ahash::AHashMap;

use crate::tokens_ref::{build_vocab, Part, Vocab};
use crate::value::{
    Date, Value, B_LEGEND_COPY, F_CRC, F_INDEX, F_SHAPES, F_TOKENS, F_VALUES, MAGIC, T_BYTES,
    T_CONST, T_DATE, T_DEC, T_FLOAT, T_LIST, T_MAP, T_NINT, T_REF, T_SHAPE, T_STR, T_TSTR,
    T_UINT, VERSION,
};
use crate::wire::{put_tag, put_varint, put_zvarint, tag_len, varint_len};

#[derive(Debug, Clone)]
pub struct EncodeOptions {
    /// Level 1: shapes.
    pub shapes: bool,
    /// Level 2: value references.
    pub value_refs: bool,
    /// Level 3: tokenized strings.
    pub tokens: bool,
    /// Root values per block; 0 = a single block.
    pub block_roots: usize,
    /// Block index + trailer.
    pub index: bool,
    /// CRC32C per block.
    pub crc: bool,
    /// Copy of the global legend every N blocks (from the second); 0 = never.
    pub legend_copy_every: usize,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        EncodeOptions { shapes: true, value_refs: true, tokens: true, block_roots: 0, index: false, crc: false, legend_copy_every: 0 }
    }
}

/// Single-pass statistics over the roots. Counts are `(occurrences, first-appearance order)`.
struct Stats<'a> {
    keys: AHashMap<&'a str, (u32, usize)>,
    shapes: AHashMap<Vec<&'a str>, (u32, usize)>,
    /// Encoded bytes of each candidate scalar → (occurrences, index in `reps`).
    scalars: AHashMap<Vec<u8>, (u32, usize)>,
    reps: Vec<&'a Value>,
}

/// State needed to write the values.
struct Enc<'a> {
    key_ids: AHashMap<&'a str, u32>,
    shape_ids: AHashMap<Vec<&'a str>, u32>,
    ref_ids: AHashMap<Vec<u8>, u32>,
    vocab: Vocab,
    tokens: bool,
}

pub fn encode(roots: &[Value], opts: &EncodeOptions) -> Vec<u8> {
    let mut st = Stats { keys: AHashMap::new(), shapes: AHashMap::new(), scalars: AHashMap::new(), reps: Vec::new() };
    for root in roots {
        scan(root, &mut st, opts.shapes);
    }
    let Stats { keys, shapes, scalars, reps } = st;

    // Keys: by descending frequency, ties broken by first appearance.
    let mut key_list: Vec<(&str, u32, usize)> = keys.into_iter().map(|(k, (c, f))| (k, c, f)).collect();
    key_list.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    let key_ids: AHashMap<&str, u32> = key_list.iter().enumerate().map(|(i, k)| (k.0, i as u32)).collect();

    // Shapes: key sequences with at least two occurrences.
    let mut shape_list: Vec<(Vec<&str>, u32, usize)> = shapes
        .into_iter()
        .filter(|(_, (c, _))| *c >= 2)
        .map(|(k, (c, f))| (k, c, f))
        .collect();
    shape_list.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    let shape_ids: AHashMap<Vec<&str>, u32> = shape_list.iter().enumerate().map(|(i, s)| (s.0.clone(), i as u32)).collect();
    let shape_defs: Vec<Vec<u32>> = shape_list
        .iter()
        .map(|s| s.0.iter().map(|k| key_ids[k]).collect())
        .collect();

    // Value references: only if the estimated cost (1-byte ref) pays off.
    let mut refs: Vec<(u32, usize, Vec<u8>)> = Vec::new();
    if opts.value_refs {
        for (bytes, &(count, rep)) in &scalars {
            let len = bytes.len() as u64;
            if u64::from(count) * len.saturating_sub(1) > len + 1 {
                refs.push((count, rep, bytes.clone()));
            }
        }
        refs.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    }
    let ref_vals: Vec<Vec<u8>> = refs.into_iter().map(|r| r.2).collect();
    let ref_ids: AHashMap<Vec<u8>, u32> = ref_vals.iter().enumerate().map(|(i, b)| (b.clone(), i as u32)).collect();

    // Tokens: on the strings that did not become references.
    let vocab = if opts.tokens {
        let mut strs: Vec<(&str, u32)> = Vec::new();
        for (bytes, &(count, rep)) in &scalars {
            if ref_ids.contains_key(bytes) {
                continue;
            }
            if let Value::Str(s) = reps[rep] {
                strs.push((s.as_str(), count));
            }
        }
        strs.sort();
        build_vocab(&strs)
    } else {
        Vocab::default()
    };

    let keys_s: Vec<&str> = key_list.iter().map(|k| k.0).collect();
    let global = legend_body(&keys_s, &shape_defs, &ref_vals, &vocab.tokens);

    let mut flags = 0u8;
    if !shape_defs.is_empty() {
        flags |= F_SHAPES;
    }
    if !ref_vals.is_empty() {
        flags |= F_VALUES;
    }
    if !vocab.tokens.is_empty() {
        flags |= F_TOKENS;
    }
    if opts.index {
        flags |= F_INDEX;
    }
    if opts.crc {
        flags |= F_CRC;
    }

    let enc = Enc { key_ids, shape_ids, ref_ids, vocab, tokens: opts.tokens };

    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC);
    out.push(VERSION);
    out.push(flags);
    put_varint(&mut out, global.len() as u64);
    out.extend_from_slice(&global);

    // Blocks: `block_roots` roots each, or all in one.
    let chunk = if opts.block_roots == 0 { roots.len().max(1) } else { opts.block_roots };
    let mut index: Vec<(usize, usize)> = Vec::new();
    for (i, group) in roots.chunks(chunk).enumerate() {
        let copy = opts.legend_copy_every > 0 && i > 0 && i % opts.legend_copy_every == 0;
        let mut block = Vec::new();
        block.push(if copy { B_LEGEND_COPY } else { 0 });
        if copy {
            put_varint(&mut block, global.len() as u64);
            block.extend_from_slice(&global);
        }
        let mut data = Vec::new();
        for root in group {
            put_value(&mut data, root, &enc);
        }
        put_varint(&mut block, group.len() as u64);
        put_varint(&mut block, data.len() as u64);
        block.extend_from_slice(&data);
        if opts.crc {
            let sum = crc32c::crc32c(&block);
            block.extend_from_slice(&sum.to_le_bytes());
        }
        index.push((out.len(), group.len()));
        out.extend_from_slice(&block);
    }

    // Index (§8) and trailer with the index offset.
    if opts.index {
        let index_at = out.len();
        put_varint(&mut out, index.len() as u64);
        for (off, n) in &index {
            put_varint(&mut out, *off as u64);
            put_varint(&mut out, *n as u64);
        }
        out.extend_from_slice(&(index_at as u64).to_le_bytes());
    }
    out
}

/// First pass: counts keys, shapes and scalars that are reference candidates.
fn scan<'a>(v: &'a Value, st: &mut Stats<'a>, with_shapes: bool) {
    match v {
        Value::Null | Value::Bool(_) => {}
        Value::List(items) => {
            for item in items {
                scan(item, st, with_shapes);
            }
        }
        Value::Map(pairs) => {
            for (k, val) in pairs {
                let next = st.keys.len();
                st.keys.entry(k.as_str()).or_insert((0, next)).0 += 1;
                scan(val, st, with_shapes);
            }
            if with_shapes {
                let ks: Vec<&'a str> = pairs.iter().map(|(k, _)| k.as_str()).collect();
                let next = st.shapes.len();
                st.shapes.entry(ks).or_insert((0, next)).0 += 1;
            }
        }
        _ => {
            let bytes = scalar_bytes(v);
            match st.scalars.get_mut(&bytes) {
                Some(e) => e.0 += 1,
                None => {
                    let next = st.reps.len();
                    st.reps.push(v);
                    st.scalars.insert(bytes, (1, next));
                }
            }
        }
    }
}

/// Legend (§5) as bytes; empty if it contains nothing, e in that case the length is 0.
fn legend_body(keys: &[&str], shapes: &[Vec<u32>], values: &[Vec<u8>], tokens: &[String]) -> Vec<u8> {
    if keys.is_empty() && shapes.is_empty() && values.is_empty() && tokens.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    put_varint(&mut out, keys.len() as u64);
    for k in keys {
        put_varint(&mut out, k.len() as u64);
        out.extend_from_slice(k.as_bytes());
    }
    put_varint(&mut out, shapes.len() as u64);
    for s in shapes {
        put_varint(&mut out, s.len() as u64);
        for &k in s {
            put_varint(&mut out, u64::from(k));
        }
    }
    put_varint(&mut out, values.len() as u64);
    for v in values {
        out.extend_from_slice(v);
    }
    put_varint(&mut out, tokens.len() as u64);
    for t in tokens {
        put_varint(&mut out, t.len() as u64);
        out.extend_from_slice(t.as_bytes());
    }
    out
}

/// A value (§6), using shapes, references and tokens if enabled.
fn put_value(out: &mut Vec<u8>, v: &Value, e: &Enc<'_>) {
    match v {
        Value::List(items) => {
            put_tag(out, T_LIST, items.len() as u64);
            for item in items {
                put_value(out, item, e);
            }
        }
        Value::Map(pairs) => {
            let keys: Vec<&str> = pairs.iter().map(|(k, _)| k.as_str()).collect();
            if let Some(&id) = e.shape_ids.get(&keys) {
                put_tag(out, T_SHAPE, u64::from(id));
                for (_, val) in pairs {
                    put_value(out, val, e);
                }
            } else {
                put_tag(out, T_MAP, pairs.len() as u64);
                for (k, val) in pairs {
                    put_varint(out, u64::from(e.key_ids[k.as_str()]));
                    put_value(out, val, e);
                }
            }
        }
        Value::Null | Value::Bool(_) => put_scalar(out, v),
        _ => {
            let bytes = scalar_bytes(v);
            if let Some(&id) = e.ref_ids.get(&bytes) {
                put_tag(out, T_REF, u64::from(id));
                return;
            }
            match v {
                Value::Str(s) if e.tokens => put_str(out, s, &e.vocab),
                _ => out.extend_from_slice(&bytes),
            }
        }
    }
}

/// String as TSTR if the tokenized form is shorter, otherwise STR.
fn put_str(out: &mut Vec<u8>, s: &str, vocab: &Vocab) {
    let parts = vocab.tokenize(s);
    let tstr_len = tag_len(parts.len() as u64)
        + parts
            .iter()
            .map(|p| match p {
                Part::Token(id) => varint_len(2 * u64::from(*id)),
                Part::Lit(r) => varint_len(2 * r.len() as u64 + 1) + r.len(),
            })
            .sum::<usize>();
    let str_len = tag_len(s.len() as u64) + s.len();
    if tstr_len < str_len {
        put_tag(out, T_TSTR, parts.len() as u64);
        for p in &parts {
            match p {
                Part::Token(id) => put_varint(out, 2 * u64::from(*id)),
                Part::Lit(r) => {
                    put_varint(out, 2 * r.len() as u64 + 1);
                    out.extend_from_slice(&s.as_bytes()[r.clone()]);
                }
            }
        }
    } else {
        put_tag(out, T_STR, s.len() as u64);
        out.extend_from_slice(s.as_bytes());
    }
}

fn scalar_bytes(v: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    put_scalar(&mut out, v);
    out
}

/// Values without legend references (§6), also for the values section (§5.3).
fn put_scalar(out: &mut Vec<u8>, v: &Value) {
    match v {
        Value::Null => put_tag(out, T_CONST, 0),
        Value::Bool(false) => put_tag(out, T_CONST, 1),
        Value::Bool(true) => put_tag(out, T_CONST, 2),
        Value::Int(n) if *n >= 0 => put_tag(out, T_UINT, *n as u64),
        Value::Int(n) => put_tag(out, T_NINT, (!*n) as u64),
        Value::Float(f) => {
            // decimal (§6.6) if shorter; then f32 when the value does not change, otherwise f64.
            let narrow = *f as f32;
            let bin_len = if f64::from(narrow) == *f { 5 } else { 9 };
            let dec = crate::wire::dec_float(*f).filter(|&(m, _)| {
                2 + crate::wire::varint_len(((m << 1) ^ (m >> 63)) as u64) < bin_len
            });
            if let Some((m, s)) = dec {
                put_tag(out, T_FLOAT, 2);
                crate::wire::put_zvarint(out, m);
                out.push(s);
            } else if f64::from(narrow) == *f {
                put_tag(out, T_FLOAT, 0);
                out.extend_from_slice(&narrow.to_le_bytes());
            } else {
                put_tag(out, T_FLOAT, 1);
                out.extend_from_slice(&f.to_le_bytes());
            }
        }
        Value::Str(s) => {
            put_tag(out, T_STR, s.len() as u64);
            out.extend_from_slice(s.as_bytes());
        }
        Value::Bytes(b) => {
            put_tag(out, T_BYTES, b.len() as u64);
            out.extend_from_slice(b);
        }
        Value::Date(d) => match d {
            Date::Timestamp(m) => {
                put_tag(out, T_DATE, 0);
                put_zvarint(out, *m);
            }
            Date::TimestampTz { micros, offset_min } => {
                put_tag(out, T_DATE, 1);
                put_zvarint(out, *micros);
                put_zvarint(out, i64::from(*offset_min));
            }
            Date::Day(day) => {
                put_tag(out, T_DATE, 2);
                put_zvarint(out, i64::from(*day));
            }
            Date::Time(t) => {
                put_tag(out, T_DATE, 3);
                put_varint(out, *t);
            }
        },
        Value::Decimal(d) => match i64::try_from(d.mantissa) {
            Ok(m) => {
                put_tag(out, T_DEC, 0);
                put_zvarint(out, m);
                put_varint(out, u64::from(d.scale));
            }
            Err(_) => {
                // Big-endian two's complement, minimum number of bytes (1..=16).
                let b = d.mantissa.to_be_bytes();
                let mut i = 0;
                while i < 15 && ((b[i] == 0x00 && b[i + 1] & 0x80 == 0) || (b[i] == 0xFF && b[i + 1] & 0x80 != 0)) {
                    i += 1;
                }
                put_tag(out, T_DEC, 1);
                put_varint(out, (16 - i) as u64);
                out.extend_from_slice(&b[i..]);
                put_varint(out, u64::from(d.scale));
            }
        },
        Value::List(_) | Value::Map(_) => {}
    }
}
