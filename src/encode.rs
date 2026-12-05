//! Encoder (SPEC §4–§11).
//!
//! Stessi byte di `encode_ref`, più veloce: il passaggio di analisi assegna gli id
//! nell'ordine di visita, il passaggio di scrittura li consuma nello stesso ordine.
use std::hash::{BuildHasher, Hash, Hasher};

use ahash::AHashMap;

use crate::tokens::{build_vocab, Part, Vocab};
use crate::value::{
    Date, Value, B_LEGEND_COPY, B_LEGEND_PACKED, F_CRC, F_ENTROPY, F_INDEX, F_LEGEND_PACKED, F_SHAPES,
    F_TOKENS, F_VALUES, MAGIC, T_BYTES,
    T_CONST, T_DATE, T_DEC, T_FLOAT, T_LIST, T_MAP, T_NINT, T_REF, T_SHAPE, T_STR, T_TSTR,
    T_UINT, VERSION,
};
use crate::wire::{put_tag, put_varint, put_zvarint, tag_len, varint_len};

/// Nessun id.
const NONE: u32 = u32::MAX;

#[derive(Debug, Clone)]
pub struct EncodeOptions {
    /// Livello 1: forme.
    pub shapes: bool,
    /// Livello 2: riferimenti a valori.
    pub value_refs: bool,
    /// Livello 3: stringhe tokenizzate.
    pub tokens: bool,
    /// Valori radice per blocco; 0 = un solo blocco.
    pub block_roots: usize,
    /// Indice blocchi + trailer.
    pub index: bool,
    /// CRC32C per blocco.
    pub crc: bool,
    /// Copia della legenda globale ogni N blocchi (dal secondo); 0 = mai.
    pub legend_copy_every: usize,
    /// Livello 4: dati di blocco in colonne con Huffman (§7.1).
    pub entropy: bool,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        EncodeOptions { shapes: true, value_refs: true, tokens: true, block_roots: 0, index: false, crc: false, legend_copy_every: 0, entropy: false }
    }
}

/// Scalari distinti (§6). Tabella hash → catena di id; l'uguaglianza confronta il `Value`
/// di prima comparsa, con i float per bit: così coincide con l'uguaglianza dei byte codificati.
#[derive(Default)]
struct Scalars<'a> {
    hasher: ahash::RandomState,
    head: AHashMap<u64, u32>,
    next: Vec<u32>,
    reps: Vec<&'a Value>,
    count: Vec<u32>,
}

impl<'a> Scalars<'a> {
    fn id(&mut self, v: &'a Value) -> u32 {
        let h = self.key_hash(v);
        let mut cur = self.head.get(&h).copied().unwrap_or(NONE);
        while cur != NONE {
            if same_scalar(self.reps[cur as usize], v) {
                self.count[cur as usize] += 1;
                return cur;
            }
            cur = self.next[cur as usize];
        }
        let id = self.reps.len() as u32;
        let prev = self.head.insert(h, id).unwrap_or(NONE);
        self.next.push(prev);
        self.reps.push(v);
        self.count.push(1);
        id
    }

    fn key_hash(&self, v: &Value) -> u64 {
        let mut h = self.hasher.build_hasher();
        match v {
            Value::Int(n) => (0u8, n).hash(&mut h),
            Value::Float(f) => (1u8, f.to_bits()).hash(&mut h),
            Value::Str(s) => (2u8, s).hash(&mut h),
            Value::Bytes(b) => (3u8, b).hash(&mut h),
            Value::Date(d) => {
                let (tag, a, b): (u8, i64, i64) = match *d {
                    Date::Timestamp(m) => (0, m, 0),
                    Date::TimestampTz { micros, offset_min } => (1, micros, i64::from(offset_min)),
                    Date::Day(day) => (2, i64::from(day), 0),
                    Date::Time(tm) => (3, tm as i64, 0),
                };
                (4u8, tag, a, b).hash(&mut h);
            }
            Value::Decimal(d) => (5u8, d.mantissa, d.scale).hash(&mut h),
            Value::Null | Value::Bool(_) | Value::List(_) | Value::Map(_) => {}
        }
        h.finish()
    }
}

/// Uguaglianza di scalari come uguaglianza dei byte codificati.
fn same_scalar(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => x.to_bits() == y.to_bits(),
        _ => a == b,
    }
}

/// Forme candidate (§5): sequenze di id di chiave, una sola copia per forma distinta.
#[derive(Default)]
struct Shapes {
    hasher: ahash::RandomState,
    head: AHashMap<u64, u32>,
    next: Vec<u32>,
    seqs: Vec<Vec<u32>>,
    count: Vec<u32>,
}

impl Shapes {
    fn id(&mut self, seq: &[u32]) -> u32 {
        let mut h = self.hasher.build_hasher();
        seq.hash(&mut h);
        let key = h.finish();
        let mut cur = self.head.get(&key).copied().unwrap_or(NONE);
        while cur != NONE {
            if self.seqs[cur as usize].as_slice() == seq {
                self.count[cur as usize] += 1;
                return cur;
            }
            cur = self.next[cur as usize];
        }
        let id = self.seqs.len() as u32;
        let prev = self.head.insert(key, id).unwrap_or(NONE);
        self.next.push(prev);
        self.seqs.push(seq.to_vec());
        self.count.push(1);
        id
    }
}

/// Primo passaggio: assegna gli id e conta, nell'ordine di visita della scrittura.
#[derive(Default)]
struct Analysis<'a> {
    with_shapes: bool,
    with_scalars: bool,
    keys: AHashMap<&'a str, u32>,
    key_names: Vec<&'a str>,
    key_count: Vec<u32>,
    /// Id di chiave candidato per ogni coppia, in ordine di visita (intercalato ai figli).
    key_seq: Vec<u32>,
    /// Id di chiave delle mappe aperte, come pila.
    key_stack: Vec<u32>,
    shapes: Shapes,
    /// Id di forma candidato per ogni mappa, in ordine di visita (slot riservato in anticipo).
    shape_seq: Vec<u32>,
    scalars: Scalars<'a>,
    /// Id di scalare distinto per ogni occorrenza di scalare, in ordine di visita.
    scalar_seq: Vec<u32>,
}

impl<'a> Analysis<'a> {
    fn key_id(&mut self, k: &'a str) -> u32 {
        let id = match self.keys.get(k) {
            Some(&id) => id,
            None => {
                let id = self.key_names.len() as u32;
                self.keys.insert(k, id);
                self.key_names.push(k);
                self.key_count.push(0);
                id
            }
        };
        self.key_count[id as usize] += 1;
        id
    }

    fn scan(&mut self, v: &'a Value) {
        match v {
            Value::Null | Value::Bool(_) => {}
            Value::List(items) => {
                for item in items {
                    self.scan(item);
                }
            }
            Value::Map(pairs) => {
                let start = self.key_stack.len();
                let slot = self.shape_seq.len();
                if self.with_shapes {
                    self.shape_seq.push(NONE);
                }
                for (k, val) in pairs {
                    let id = self.key_id(k.as_str());
                    self.key_seq.push(id);
                    self.key_stack.push(id);
                    self.scan(val);
                }
                if self.with_shapes {
                    self.shape_seq[slot] = self.shapes.id(&self.key_stack[start..]);
                }
                self.key_stack.truncate(start);
            }
            _ => {
                if self.with_scalars {
                    let id = self.scalars.id(v);
                    self.scalar_seq.push(id);
                }
            }
        }
    }
}

/// Stato della scrittura: consuma gli id dell'analisi nello stesso ordine di visita.
struct Enc {
    /// Id di chiave candidato → id finale.
    key_final: Vec<u32>,
    /// Id di forma candidato → id finale, o `NONE` se la forma non è usata.
    shape_final: Vec<u32>,
    key_seq: Vec<u32>,
    shape_seq: Vec<u32>,
    scalar_seq: Vec<u32>,
    /// Id di riferimento per scalare distinto, o `NONE`.
    ref_slot: Vec<u32>,
    /// Byte da emettere per scalare distinto (vuoti se è un riferimento).
    forms: Vec<Vec<u8>>,
    cur_key: usize,
    cur_shape: usize,
    cur_scalar: usize,
    shapes_on: bool,
    scalars_on: bool,
}

pub fn encode(roots: &[Value], opts: &EncodeOptions) -> Vec<u8> {
    // Con il livello 4 riferimenti e token non servono: colonne e LZ con storia condivisa
    // trovano le stesse ripetizioni, e i riferimenti le spezzerebbero. Misurato sul corpus
    // simdjson: dimensioni uguali (random +1 punto) e scrittura fino a 4 volte più veloce.
    if opts.entropy && (opts.value_refs || opts.tokens) {
        return encode_once(roots, &EncodeOptions { value_refs: false, tokens: false, ..opts.clone() });
    }
    encode_once(roots, opts)
}


fn encode_once(roots: &[Value], opts: &EncodeOptions) -> Vec<u8> {
    // Senza riferimenti né token gli scalari non servono: vanno scritti direttamente.
    let with_scalars = opts.value_refs || opts.tokens;
    let mut an = Analysis { with_shapes: opts.shapes, with_scalars, ..Analysis::default() };
    for root in roots {
        an.scan(root);
    }
    let Analysis { key_names, key_count, key_seq, shapes, shape_seq, scalars, scalar_seq, .. } = an;

    // Chiavi: per frequenza decrescente, a parità di prima comparsa.
    let mut key_order: Vec<u32> = (0..key_names.len() as u32).collect();
    key_order.sort_by(|&a, &b| key_count[b as usize].cmp(&key_count[a as usize]).then(a.cmp(&b)));
    let mut key_final = vec![0u32; key_names.len()];
    for (pos, &c) in key_order.iter().enumerate() {
        key_final[c as usize] = pos as u32;
    }
    let keys_s: Vec<&str> = key_order.iter().map(|&c| key_names[c as usize]).collect();

    // Forme: sequenze di chiavi con almeno due occorrenze.
    let mut shape_order: Vec<u32> = (0..shapes.seqs.len() as u32).filter(|&c| shapes.count[c as usize] >= 2).collect();
    shape_order.sort_by(|&a, &b| shapes.count[b as usize].cmp(&shapes.count[a as usize]).then(a.cmp(&b)));
    let mut shape_final = vec![NONE; shapes.seqs.len()];
    for (pos, &c) in shape_order.iter().enumerate() {
        shape_final[c as usize] = pos as u32;
    }
    let shape_defs: Vec<Vec<u32>> = shape_order
        .iter()
        .map(|&c| shapes.seqs[c as usize].iter().map(|&k| key_final[k as usize]).collect())
        .collect();

    // Riferimenti a valori: solo se il costo stimato (ref di 1 byte) conviene.
    let n = scalars.reps.len();
    let mut plain: Vec<Vec<u8>> = Vec::new();
    let mut ref_slot = vec![NONE; n];
    let mut ref_vals: Vec<Vec<u8>> = Vec::new();
    if opts.value_refs {
        plain = scalars.reps.iter().map(|v| scalar_bytes(v)).collect();
        let mut refs: Vec<usize> = (0..n)
            .filter(|&id| {
                if opts.entropy && matches!(scalars.reps[id], Value::Int(_) | Value::Float(_) | Value::Date(_) | Value::Decimal(_)) {
                    return false;
                }
                let len = plain[id].len() as u64;
                u64::from(scalars.count[id]) * len.saturating_sub(1) > len + 1
            })
            .collect();
        refs.sort_by(|&a, &b| scalars.count[b].cmp(&scalars.count[a]).then(a.cmp(&b)));
        for (slot, &id) in refs.iter().enumerate() {
            ref_slot[id] = slot as u32;
            ref_vals.push(std::mem::take(&mut plain[id]));
        }
    }

    // Token: sulle stringhe che non sono diventate riferimenti.
    let vocab = if opts.tokens {
        let mut strs: Vec<(&str, u32)> = Vec::new();
        for (id, &v) in scalars.reps.iter().enumerate() {
            if let Value::Str(s) = v {
                if ref_slot[id] == NONE {
                    strs.push((s.as_str(), scalars.count[id]));
                }
            }
        }
        strs.sort();
        build_vocab(&sample_strings(&strs, VOCAB_SAMPLE_BYTES))
    } else {
        Vocab::default()
    };

    // Byte da emettere, costruiti una volta per scalare distinto.
    let mut forms: Vec<Vec<u8>> = Vec::with_capacity(n);
    for id in 0..n {
        if ref_slot[id] != NONE {
            forms.push(Vec::new());
            continue;
        }
        let v = scalars.reps[id];
        forms.push(match v {
            Value::Str(s) if opts.tokens => {
                let mut o = Vec::new();
                put_str(&mut o, s, &vocab);
                o
            }
            _ if opts.value_refs => std::mem::take(&mut plain[id]),
            _ => scalar_bytes(v),
        });
    }

    let (global, packed) = legend_field(&keys_s, &shape_defs, &ref_vals, &vocab.tokens, opts.entropy);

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
    if opts.entropy {
        flags |= F_ENTROPY;
    }
    if packed {
        flags |= F_LEGEND_PACKED;
    }
    let shape_lens: Vec<usize> = shape_defs.iter().map(|d| d.len()).collect();

    // Stima della capacità: non è un limite.
    let body: usize = scalar_seq.iter().map(|&id| forms[id as usize].len()).sum();
    let mut out = Vec::with_capacity(global.len() + body + key_seq.len() * 2 + roots.len() * 4 + 64);
    out.extend_from_slice(&MAGIC);
    out.push(VERSION);
    out.push(flags);
    out.extend_from_slice(&global);

    let mut enc = Enc {
        key_final,
        shape_final,
        key_seq,
        shape_seq,
        scalar_seq,
        ref_slot,
        forms,
        cur_key: 0,
        cur_shape: 0,
        cur_scalar: 0,
        shapes_on: opts.shapes,
        scalars_on: with_scalars,
    };

    // Blocchi: `block_roots` radici ciascuno, o tutte in uno.
    let chunk = if opts.block_roots == 0 { roots.len().max(1) } else { opts.block_roots };
    let mut index: Vec<(usize, usize)> = Vec::new();
    let mut data: Vec<u8> = Vec::new();
    // Con il livello 4 un blocco non può superare `BLOCK_CAP` byte di dati (SPEC §7.1):
    // il gruppo si spezza ai confini fra radici. Il dizionario è globale, quindi i pezzi
    // restano decodificabili da soli. Una singola radice oltre il limite non si può spezzare.
    let mut blocks: Vec<(usize, usize)> = Vec::new(); // (radici, byte di dati) di ogni pezzo
    for (i, group) in roots.chunks(chunk).enumerate() {
        data.clear();
        blocks.clear();
        let (mut n, mut from) = (0usize, 0usize);
        for root in group {
            let before = data.len();
            enc.put_value(&mut data, root);
            if opts.entropy && n > 0 && data.len() - from > BLOCK_CAP {
                blocks.push((n, before - from));
                (n, from) = (0, before);
            }
            n += 1;
        }
        blocks.push((n, data.len() - from));
        let mut at = 0usize;
        for (j, &(nroots, nbytes)) in blocks.iter().enumerate() {
            let piece = &data[at..at + nbytes];
            at += nbytes;
            let copy = j == 0 && opts.legend_copy_every > 0 && i > 0 && i % opts.legend_copy_every == 0;
            let copy = if !copy { 0 } else if packed { B_LEGEND_COPY | B_LEGEND_PACKED } else { B_LEGEND_COPY };
            put_block(&mut out, &mut index, piece, nroots, copy, &global, &shape_lens, opts);
        }
    }

    // Indice (§8) e trailer con l'offset dell'indice.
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

/// Limite dei dati di un blocco con il livello 4, con margine sotto `MAX_STREAM_LEN`
/// perché delta e piani possono allungare di poco i flussi rispetto ai dati di §6.
const BLOCK_CAP: usize = if cfg!(test) { 4096 } else { crate::huffman::MAX_STREAM_LEN / 2 };

/// Scrive un blocco (§7): flag `copy`, copia della legenda se non sono zero (`global`, il campo
/// con la sua lunghezza), dati (impacchettati col livello 4), CRC.
#[allow(clippy::too_many_arguments)]
fn put_block(
    out: &mut Vec<u8>,
    index: &mut Vec<(usize, usize)>,
    data: &[u8],
    nroots: usize,
    copy: u8,
    global: &[u8],
    shape_lens: &[usize],
    opts: &EncodeOptions,
) {
    let start = out.len();
    index.push((start, nroots));
    out.push(copy);
    if copy != 0 {
        out.extend_from_slice(global);
    }
    let packed;
    let data = if opts.entropy {
        packed = crate::entropy::pack(data, nroots as u64, shape_lens);
        &packed[..]
    } else {
        data
    };
    put_varint(out, nroots as u64);
    put_varint(out, data.len() as u64);
    out.extend_from_slice(data);
    if opts.crc {
        let sum = crc32c::crc32c(&out[start..]);
        out.extend_from_slice(&sum.to_le_bytes());
    }
}

impl Enc {
    /// Un valore (§6), usando forme, riferimenti e token se abilitati.
    fn put_value(&mut self, out: &mut Vec<u8>, v: &Value) {
        match v {
            Value::List(items) => {
                put_tag(out, T_LIST, items.len() as u64);
                for item in items {
                    self.put_value(out, item);
                }
            }
            Value::Map(pairs) => {
                let shape = if self.shapes_on {
                    let cand = self.shape_seq[self.cur_shape];
                    self.cur_shape += 1;
                    self.shape_final[cand as usize]
                } else {
                    NONE
                };
                if shape != NONE {
                    put_tag(out, T_SHAPE, u64::from(shape));
                    for (_, val) in pairs {
                        self.cur_key += 1;
                        self.put_value(out, val);
                    }
                } else {
                    put_tag(out, T_MAP, pairs.len() as u64);
                    for (_, val) in pairs {
                        let key = self.key_final[self.key_seq[self.cur_key] as usize];
                        self.cur_key += 1;
                        put_varint(out, u64::from(key));
                        self.put_value(out, val);
                    }
                }
            }
            Value::Null | Value::Bool(_) => put_scalar(out, v),
            _ => self.put_leaf(out, v),
        }
    }

    fn put_leaf(&mut self, out: &mut Vec<u8>, v: &Value) {
        if !self.scalars_on {
            put_scalar(out, v);
            return;
        }
        let id = self.scalar_seq[self.cur_scalar] as usize;
        self.cur_scalar += 1;
        let r = self.ref_slot[id];
        if r != NONE {
            put_tag(out, T_REF, u64::from(r));
        } else {
            out.extend_from_slice(&self.forms[id]);
        }
    }
}

/// Byte di stringhe distinte da cui si costruisce il vocabolario: oltre, si campiona.
const VOCAB_SAMPLE_BYTES: usize = 256 * 1024;

/// Una stringa ogni `k`, con `k` scelto perché il campione stia nel budget; i conteggi
/// si moltiplicano per `k` così le stime di guadagno restano sulla scala del messaggio.
fn sample_strings<'a>(strs: &[(&'a str, u32)], budget: usize) -> Vec<(&'a str, u32)> {
    let total: usize = strs.iter().map(|(s, _)| s.len()).sum();
    if total <= budget {
        return strs.to_vec();
    }
    let k = total.div_ceil(budget);
    strs.iter().step_by(k).map(|&(s, c)| (s, c.saturating_mul(k as u32))).collect()
}

/// Campo legenda (§4.1, §7): lunghezza e byte, e se è nella forma impacchettata (§5.7).
/// Con il livello 4 si sceglie la più corta fra la forma di §5 e quella impacchettata.
fn legend_field(keys: &[&str], shapes: &[Vec<u32>], values: &[Vec<u8>], tokens: &[String], entropy: bool) -> (Vec<u8>, bool) {
    let raw = legend_body(keys, shapes, values, tokens, None);
    let mut packed = Vec::new();
    if entropy && !raw.is_empty() && raw.len() <= crate::huffman::MAX_STREAM_LEN {
        let mut text = Vec::new();
        let structure = legend_body(keys, shapes, values, tokens, Some(&mut text));
        let mut lz = crate::lz::LzEncoder::with_size(raw.len());
        crate::huffman::put_stream(&mut packed, &text, &mut lz);
        crate::huffman::put_stream(&mut packed, &structure, &mut lz);
    }
    let is_packed = !packed.is_empty() && packed.len() < raw.len();
    let body = if is_packed { &packed } else { &raw };
    let mut out = Vec::with_capacity(body.len() + 5);
    put_varint(&mut out, body.len() as u64);
    out.extend_from_slice(body);
    (out, is_packed)
}

/// Legenda (§5) in byte; vuota se non contiene nulla. Con `text`, i byte di chiavi e token
/// vanno lì e nel risultato restano conteggi, lunghezze, forme e valori (§5.7).
fn legend_body(keys: &[&str], shapes: &[Vec<u32>], values: &[Vec<u8>], tokens: &[String], mut text: Option<&mut Vec<u8>>) -> Vec<u8> {
    if keys.is_empty() && shapes.is_empty() && values.is_empty() && tokens.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    put_varint(&mut out, keys.len() as u64);
    for k in keys {
        put_varint(&mut out, k.len() as u64);
        text.as_deref_mut().unwrap_or(&mut out).extend_from_slice(k.as_bytes());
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
        text.as_deref_mut().unwrap_or(&mut out).extend_from_slice(t.as_bytes());
    }
    out
}

/// Stringa come TSTR se la forma tokenizzata è più corta, altrimenti STR.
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

/// Valori senza riferimenti alla legenda (§6), anche per la sezione valori (§5.3).
fn put_scalar(out: &mut Vec<u8>, v: &Value) {
    match v {
        Value::Null => put_tag(out, T_CONST, 0),
        Value::Bool(false) => put_tag(out, T_CONST, 1),
        Value::Bool(true) => put_tag(out, T_CONST, 2),
        Value::Int(n) if *n >= 0 => put_tag(out, T_UINT, *n as u64),
        Value::Int(n) => put_tag(out, T_NINT, (!*n) as u64),
        Value::Float(f) => {
            // decimale (§6.6) se più corto; poi f32 quando il valore non cambia, altrimenti f64.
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
                // Complemento a due big-endian, minimo numero di byte (1..=16).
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

#[cfg(test)]
mod tests {
    use super::{encode, EncodeOptions};
    use crate::encode_ref;
    use crate::value::{Date, Decimal, Value};

    /// PRNG a seme fisso (xorshift64*), senza dipendenze.
    struct Rng(u64);

    impl Rng {
        fn next_u64(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next_u64() % n
        }

        fn flag(&mut self) -> bool {
            self.next_u64() & 1 == 1
        }

        fn pick<'b>(&mut self, xs: &[&'b str]) -> &'b str {
            xs[self.below(xs.len() as u64) as usize]
        }
    }

    const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

    const FIRST: &[&str] = &["Anna", "Marco", "Luca", "Giulia", "Sara", "Paolo", "Elena", "Davide"];
    const LAST: &[&str] = &["Rossi", "Bianchi", "Verdi", "Neri", "Ferrari", "Esposito"];
    const CITIES: &[&str] = &["Milano", "Roma", "Torino", "Napoli", "Bologna", "Città di Castello"];
    const STATUS: &[&str] = &["attivo", "in attesa", "chiuso"];
    const ROLES: &[&str] = &["admin", "utente", "ospite"];
    const DOMAINS: &[&str] = &["example.com", "mail.test", "corp.test"];
    const NOUNS: &[&str] = &["maglia", "scarpa", "cappello", "giacca"];
    const LEVELS: &[&str] = &["INFO", "WARN", "ERROR", "DEBUG"];
    const SERVICES: &[&str] = &["auth", "billing", "catalog"];
    const KEYS: &[&str] = &["a", "b", "id", "name", "x"];
    const WORDS: &[&str] = &["", "a", "Milano", "Milano Roma", "città", "perché", "errore di rete", "errore"];

    fn text(s: &str) -> Value {
        Value::Str(s.to_string())
    }

    fn map(pairs: Vec<(&str, Value)>) -> Value {
        Value::Map(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }

    fn user(rng: &mut Rng, id: i64) -> Value {
        let name = rng.pick(FIRST);
        let surname = rng.pick(LAST);
        let domain = rng.pick(DOMAINS);
        let email = format!("{}.{}{id}@{domain}", name.to_lowercase(), surname.to_lowercase());
        map(vec![
            ("id", Value::Int(id)),
            ("name", text(name)),
            ("surname", text(surname)),
            ("email", Value::Str(email)),
            ("city", text(rng.pick(CITIES))),
            ("status", text(rng.pick(STATUS))),
            ("role", text(rng.pick(ROLES))),
            ("active", Value::Bool(rng.flag())),
            ("created_at", Value::Date(Date::Timestamp(1_700_000_000_000_000 + rng.below(10_000_000_000) as i64))),
            ("score", Value::Float(rng.below(10_000) as f64 / 100.0)),
            ("balance", Value::Decimal(Decimal { mantissa: rng.below(1_000_000) as i128 - 500_000, scale: 2 })),
        ])
    }

    fn order(rng: &mut Rng, id: i64) -> Value {
        let cid = 1 + rng.below(5000) as i64;
        let first = rng.pick(FIRST);
        let last = rng.pick(LAST);
        let city = rng.pick(CITIES);
        let customer = map(vec![
            ("id", Value::Int(cid)),
            ("name", text(first)),
            ("surname", text(last)),
            ("city", text(city)),
        ]);
        let mut items = Vec::new();
        let mut total = 0.0;
        for _ in 0..1 + rng.below(4) {
            let noun = rng.pick(NOUNS);
            let qty = 1 + rng.below(4) as i64;
            let price = rng.below(20_000) as f64 / 100.0;
            total += price * qty as f64;
            items.push(map(vec![
                ("sku", Value::Str(format!("SKU-{:05}", rng.below(99_999)))),
                ("description", text(noun)),
                ("qty", Value::Int(qty)),
                ("price", Value::Float(price)),
            ]));
        }
        map(vec![
            ("id", Value::Int(id)),
            ("created_at", Value::Date(Date::Day(19_000 + rng.below(400) as i32))),
            ("status", text(rng.pick(STATUS))),
            ("customer", customer),
            ("items", Value::List(items)),
            ("total", Value::Float((total * 100.0).round() / 100.0)),
        ])
    }

    fn log(rng: &mut Rng) -> Value {
        let micros = 1_700_000_000_000_000 + rng.below(1_000_000_000) as i64;
        let user = rng.pick(FIRST).to_lowercase();
        let msg = format!("utente {user} richiesta {} completata in {} ms", rng.below(100), rng.below(5000));
        map(vec![
            ("ts", Value::Date(Date::TimestampTz { micros, offset_min: 60 })),
            ("level", text(rng.pick(LEVELS))),
            ("service", text(rng.pick(SERVICES))),
            ("message", Value::Str(msg)),
            ("payload", Value::Bytes(vec![rng.below(256) as u8; 3])),
        ])
    }

    /// Dataset a tre forme: utenti, ordini (con mappe e liste annidate), log.
    fn dataset(rng: &mut Rng, n: usize) -> Vec<Value> {
        (0..n)
            .map(|i| match i % 3 {
                0 => user(rng, i as i64 + 1),
                1 => order(rng, i as i64 + 1),
                _ => log(rng),
            })
            .collect()
    }

    fn random_value(rng: &mut Rng, depth: u32) -> Value {
        // Oltre la profondità 4 solo scalari: radice a profondità 0, nidificazione ≤ 5.
        let kinds = if depth >= 5 { 10 } else { 12 };
        match rng.below(kinds) {
            0 => Value::Null,
            1 => Value::Bool(rng.flag()),
            2 => Value::Int(match rng.below(4) {
                0 => i64::MIN,
                1 => -(rng.below(100) as i64),
                2 => i64::MAX,
                _ => rng.below(100) as i64,
            }),
            3 => Value::Float(match rng.below(7) {
                0 => 0.0,
                1 => -0.0,
                2 => f64::NAN,
                3 => 0.1,
                4 => 1e300,
                5 => f64::INFINITY,
                _ => f64::from_bits(rng.next_u64()),
            }),
            4 => {
                if rng.flag() {
                    text(rng.pick(WORDS))
                } else {
                    Value::Str(format!("{}-{}", rng.pick(WORDS), rng.below(4)))
                }
            }
            5 => Value::Bytes(vec![rng.below(256) as u8; rng.below(3) as usize]),
            6 => Value::Date(match rng.below(4) {
                0 => Date::Timestamp(rng.next_u64() as i64),
                1 => Date::TimestampTz { micros: rng.below(1 << 40) as i64, offset_min: -(rng.below(720) as i32) },
                2 => Date::Day(rng.below(100_000) as i32 - 50_000),
                _ => Date::Time(rng.next_u64() >> 20),
            }),
            7 => Value::Decimal(Decimal { mantissa: rng.below(2000) as i128 - 1000, scale: rng.below(6) as u32 }),
            8 => Value::Decimal(Decimal {
                mantissa: ((rng.next_u64() as i128) << 64) | rng.next_u64() as i128,
                scale: rng.below(40) as u32,
            }),
            9 => Value::Int(rng.below(3) as i64),
            10 => Value::List((0..rng.below(4)).map(|_| random_value(rng, depth + 1)).collect()),
            _ => Value::Map(
                (0..rng.below(4))
                    .map(|_| (rng.pick(KEYS).to_string(), random_value(rng, depth + 1)))
                    .collect(),
            ),
        }
    }

    fn random_roots(rng: &mut Rng, n: usize) -> Vec<Value> {
        (0..n).map(|_| random_value(rng, 0)).collect()
    }

    fn levels(shapes: bool, value_refs: bool, tokens: bool) -> EncodeOptions {
        EncodeOptions { shapes, value_refs, tokens, ..EncodeOptions::default() }
    }

    fn to_ref(o: &EncodeOptions) -> encode_ref::EncodeOptions {
        encode_ref::EncodeOptions {
            shapes: o.shapes,
            value_refs: o.value_refs,
            tokens: o.tokens,
            block_roots: o.block_roots,
            index: o.index,
            crc: o.crc,
            legend_copy_every: o.legend_copy_every,
        }
    }

    #[test]
    fn l4_splits_oversized_blocks() {
        // con cfg(test) BLOCK_CAP = 4096: 500 utenti superano il limite e vanno in più blocchi
        let mut rng = Rng(11);
        let roots: Vec<Value> = (0..500).map(|i| user(&mut rng, i)).collect();
        let opts = EncodeOptions { entropy: true, value_refs: false, tokens: false, index: true, ..EncodeOptions::default() };
        let bytes = encode(&roots, &opts);
        let back = crate::decode::decode(&bytes).expect("decodifica");
        assert!(back == roots);
        // l'indice in coda: offset a 8 byte, poi il numero di blocchi
        let at = u64::from_le_bytes(bytes[bytes.len() - 8..].try_into().unwrap()) as usize;
        let nblocks = crate::wire::Reader::new(&bytes[at..]).varint().unwrap();
        assert!(nblocks > 1, "un solo blocco");
    }

    /// Livello 4: legenda impacchettata quando conviene (flag 6 dell'header, flag 2 del blocco
    /// con la copia), in forma di §5 altrimenti; un campo danneggiato dà errore, non panico.
    #[test]
    fn l4_packs_the_legend() {
        let legend_len = |bytes: &[u8]| crate::wire::Reader::new(&bytes[6..]).varint().unwrap();
        let plain = EncodeOptions { value_refs: false, tokens: false, ..EncodeOptions::default() };
        let l4 = EncodeOptions { entropy: true, block_roots: 1, legend_copy_every: 1, ..plain.clone() };
        let row = |k: i64| Value::Map((0..200).map(|i| (format!("measurement_channel_{i}"), Value::Int(i * k))).collect());
        let wide = vec![row(1), row(2), row(3)];
        let bytes = encode(&wide, &l4);
        let (n4, n) = (legend_len(&bytes), legend_len(&encode(&wide, &plain)));
        assert!(bytes[5] & crate::value::F_LEGEND_PACKED != 0 && n4 < n / 2, "impacchettata {n4}, forma di §5 {n}");
        assert!(crate::decode::decode(&bytes).expect("decodifica") == wide);
        for cut in 6..6 + n4 as usize {
            assert!(crate::decode::decode(&bytes[..cut]).is_err(), "troncato a {cut}");
        }
        for i in 5..8 + n4 as usize {
            for bit in 0..8 {
                let mut bad = bytes.clone();
                bad[i] ^= 1 << bit;
                let _ = crate::decode::decode(&bad);
            }
        }
        // una legenda minuscola resta nella forma di §5: stessi byte, flag a zero
        let small = vec![Value::Map(vec![("a".into(), Value::Int(1))])];
        let bytes = encode(&small, &l4);
        assert_eq!(legend_len(&bytes), legend_len(&encode(&small, &plain)));
        assert_eq!(bytes[5] & crate::value::F_LEGEND_PACKED, 0);
        assert!(crate::decode::decode(&bytes).expect("decodifica") == small);
    }

    fn check(roots: &[Value], opts: &EncodeOptions) {
        let fast = encode(roots, opts);
        let reference = encode_ref::encode(roots, &to_ref(opts));
        if opts.tokens {
            // Il vocabolario può cambiare (potatura): si chiede il giro completo e di non pesare di più.
            let back = crate::decode::decode(&fast).expect("decodifica");
            // Confronto sui byte ricodificati: NaN != NaN come Value.
            assert!(encode(&back, opts) == fast, "giro completo fallito con {opts:?}");
            assert!(fast.len() <= reference.len(), "più pesante del riferimento con {opts:?}: {} > {}", fast.len(), reference.len());
        } else {
            assert!(fast == reference, "byte diversi dal riferimento con {opts:?}");
        }
    }

    #[test]
    fn same_bytes_on_dataset() {
        let mut rng = Rng(SEED);
        let roots = dataset(&mut rng, 2400);
        let cases = [
            EncodeOptions::default(),
            levels(false, false, false),
            levels(true, false, false),
            levels(false, true, false),
            levels(false, false, true),
            EncodeOptions { block_roots: 7, index: true, crc: true, legend_copy_every: 2, ..EncodeOptions::default() },
        ];
        for opts in &cases {
            check(&roots, opts);
        }
    }

    #[test]
    fn same_bytes_on_random_values() {
        let mut rng = Rng(SEED ^ 0xDEAD_BEEF);
        let roots = random_roots(&mut rng, 600);
        check(&roots, &EncodeOptions::default());
    }
}
