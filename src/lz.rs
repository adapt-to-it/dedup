//! Modo LZ di un flusso (SPEC §7.1, modo 3): match finder con storia condivisa del blocco.
use crate::huffman::{put_basic, read_basic_max};
#[cfg(test)]
use crate::huffman::read_basic;
use crate::value::Error;
use crate::wire::{put_varint, varint_len, Reader};

/// Lunghezza minima di un match, in byte.
pub const MIN_MATCH: usize = 4;
/// Distanze ripetute all'inizio di ogni flusso in modo LZ.
/// Lunghezza oltre la quale un match è abbastanza buono: si smette di cercare.
const NICE: usize = 64;
/// Posizioni senza match prima di iniziare ad accelerare il passo (come LZ4).
const SKIP_SHIFT: u32 = 5;

pub const REP_INIT: [usize; 3] = [1, 4, 8];

/// Bit dell'indice di riga, minimo e massimo: si sceglie in base ai byte del blocco.
const MIN_ROW_BITS: u32 = 10;
const MAX_ROW_BITS: u32 = 18;
/// Byte di blocco sotto cui la tabella è densa (vedi `LzEncoder::with_size`).
const DENSE_BELOW: usize = 4 << 20;
/// Posizioni per riga (potenza di 2): le più recenti con lo stesso hash di riga.
const ROW_LEN: usize = 16;
/// Candidati con tag giusto controllati per posizione, al massimo.
const MAX_CHAIN: usize = 8;
/// Byte usati dall'hash delle catene: più lunghi = catene più corte e pertinenti.
const HASH_LEN: usize = 6;
/// Distanza massima di un match, in byte.
const MAX_DIST: usize = 1 << 24;
/// Posizioni indicizzate dentro un match, al massimo.
const MAX_INSERT: usize = 64;

/// Match candidato: lunghezza, codice C e punteggio (lunghezza − lunghezza del varint di C).
#[derive(Clone, Copy)]
struct Cand {
    len: usize,
    code: u64,
    score: isize,
}

/// Match finder di un blocco: indicizza i byte di tutti i flussi già ricevuti,
/// che fanno da storia per i flussi successivi.
pub struct LzEncoder {
    /// Tutti i byte grezzi ricevuti nel blocco: storia ++ flusso corrente.
    buf: Vec<u8>,
    /// Righe di `ROW_LEN` posizioni (pos + 1, 0 = vuoto), contigue in memoria come in zstd.
    rows: Vec<[u32; ROW_LEN]>,
    /// Tag di 8 bit dell'hash per ogni casella: scarta i candidati senza leggere `buf`.
    tags: Vec<[u8; ROW_LEN]>,
    /// Prossima casella da scrivere in ogni riga (buffer circolare).
    next: Vec<u8>,
    /// Bit dell'indice di riga di questo encoder.
    row_bits: u32,
}

impl LzEncoder {
    pub fn new() -> Self {
        Self::with_size(0)
    }

    /// Encoder per un blocco di circa `total` byte. Sotto `DENSE_BELOW` una casella ogni 2 byte;
    /// oltre, una ogni 8: tabelle più piccole restano in cache, e sui blocchi grandi la perdita è nulla.
    pub fn with_size(total: usize) -> Self {
        let per_slot = if total < DENSE_BELOW { 2 } else { 8 };
        let want = (total / (per_slot * ROW_LEN)).max(1).next_power_of_two().trailing_zeros();
        let row_bits = want.clamp(MIN_ROW_BITS, MAX_ROW_BITS);
        LzEncoder {
            buf: Vec::with_capacity(total),
            rows: vec![[0u32; ROW_LEN]; 1 << row_bits],
            tags: vec![[0u8; ROW_LEN]; 1 << row_bits],
            next: vec![0u8; 1 << row_bits],
            row_bits,
        }
    }

    /// Corpo del modo 3 per `raw` (senza lunghezza né byte di modo), che può copiare dalla storia,
    /// oppure `None` se non trova match utili. In ogni caso aggiunge `raw` alla storia.
    pub fn put_body(&mut self, raw: &[u8]) -> Option<Vec<u8>> {
        let (nseq, [lits, lit_lens, match_lens, codes], extra) = self.parse(raw)?;
        let mut out = Vec::new();
        put_varint(&mut out, nseq);
        put_basic(&mut out, &lits);
        put_basic(&mut out, &lit_lens);
        put_basic(&mut out, &match_lens);
        put_basic(&mut out, &codes);
        put_varint(&mut out, extra.len() as u64);
        out.extend_from_slice(&extra);
        Some(out)
    }

    /// Scrive in `out` il flusso intero in modo 3 (lunghezza, byte di modo, corpo) se occupa meno
    /// di `limit` byte e restituisce `true`; altrimenti non scrive nulla. In ogni caso `raw` entra nella storia.
    pub fn put_body_within(&mut self, out: &mut Vec<u8>, raw: &[u8], limit: usize) -> bool {
        let Some((nseq, subs, extra)) = self.parse(raw) else { return false };
        let plans = [0, 1, 2, 3].map(|i| crate::huffman::plan_basic(&subs[i]));
        let size = varint_len(raw.len() as u64) + 1 + varint_len(nseq) + plans.iter().map(|p| p.total).sum::<usize>()
            + varint_len(extra.len() as u64) + extra.len();
        if size >= limit {
            return false;
        }
        put_varint(out, raw.len() as u64);
        out.push(3);
        put_varint(out, nseq);
        for i in 0..4 {
            crate::huffman::write_basic(out, &subs[i], &plans[i]);
        }
        put_varint(out, extra.len() as u64);
        out.extend_from_slice(&extra);
        true
    }

    /// Parsing di `raw` in sequenze: (numero di sequenze, i 4 sotto-flussi, bit extra).
    fn parse(&mut self, raw: &[u8]) -> Option<(u64, [Vec<u8>; 4], Vec<u8>)> {
        let start = self.buf.len();
        self.buf.extend_from_slice(raw);
        let end = self.buf.len();
        if raw.len() < 8 {
            for p in start..end {
                self.index(p);
            }
            return None;
        }

        let mut rep = REP_INIT;
        let mut lits = Vec::new();
        let mut lit_lens = Vec::new();
        let mut match_lens = Vec::new();
        let mut codes = Vec::new();
        let mut nseq: u64 = 0;
        let mut extra = BitWriter::default();
        let mut pos = start;
        let mut lit_start = start;
        let mut misses: usize = 0;
        let rb = self.row_bits;
        // match già calcolato per `pos` dal passo lazy precedente
        let mut next: Option<(usize, Option<Cand>)> = None;
        while pos < end {
            let h = (pos + HASH_LEN <= end).then(|| hash(&self.buf, pos, rb));
            let cur = match next.take() {
                Some((p, c)) if p == pos => c,
                _ => self.best(pos, end, &rep, h),
            };
            if let Some((row, tag)) = h {
                self.insert(pos, row, tag);
            }
            let Some(cur) = cur else {
                // dati senza ripetizioni: il passo cresce, come in LZ4
                misses += 1;
                pos = (pos + 1 + (misses >> SKIP_SHIFT)).min(end);
                continue;
            };
            misses = 0;
            // lazy di un passo: il letterale in `pos` se in `pos + 1` il match rende almeno 2 punti in più
            if cur.len < NICE {
                let h1 = (pos + 1 + HASH_LEN <= end).then(|| hash(&self.buf, pos + 1, rb));
                let n = self.best(pos + 1, end, &rep, h1);
                if n.map_or(false, |n| n.score >= cur.score + 2) {
                    next = Some((pos + 1, n));
                    pos += 1;
                    continue;
                }
            }
            let stop = (pos + cur.len).min(pos + 1 + MAX_INSERT).min(end.saturating_sub(HASH_LEN - 1));
            for p in pos + 1..stop {
                let (row, tag) = hash(&self.buf, p, rb);
                self.insert(p, row, tag);
            }
            lits.extend_from_slice(&self.buf[lit_start..pos]);
            put_code(&mut lit_lens, &mut extra, (pos - lit_start) as u64);
            put_code(&mut match_lens, &mut extra, (cur.len - MIN_MATCH) as u64);
            put_code(&mut codes, &mut extra, cur.code);
            rep_update(&mut rep, cur.code);
            nseq += 1;
            pos += cur.len;
            lit_start = pos;
        }
        if nseq == 0 {
            return None;
        }
        lits.extend_from_slice(&self.buf[lit_start..end]);
        Some((nseq, [lits, lit_lens, match_lens, codes], extra.finish()))
    }

    /// Miglior match che inizia in `pos` e finisce entro `end`: prima le distanze ripetute, poi la catena.
    #[inline(always)]
    fn best(&self, pos: usize, end: usize, rep: &[usize; 3], h: Option<(usize, u8)>) -> Option<Cand> {
        if end - pos < MIN_MATCH {
            return None;
        }
        let mut best: Option<Cand> = None;
        for (k, &d) in rep.iter().enumerate() {
            if d > pos || !same4(&self.buf, pos - d, pos) {
                continue;
            }
            let len = match_len(&self.buf, pos - d, pos, end);
            offer(&mut best, len, k as u64);
        }
        let Some((row, tag)) = h else {
            return best;
        };
        let rowp = &self.rows[row];
        let head = self.next[row] as usize;
        let mut tried = 0;
        // i 16 tag della riga confrontati in un colpo solo; poi dalla casella più recente alla più vecchia
        let mut hits = tag_mask(&self.tags[row], tag).reverse_bits().rotate_right(((ROW_LEN - head) % ROW_LEN) as u32);
        while hits != 0 {
            let i = hits.trailing_zeros() as usize;
            hits &= hits - 1;
            let cur = rowp[(head + ROW_LEN - 1 - i) % ROW_LEN];
            if cur == 0 {
                break;
            }
            let c = (cur - 1) as usize;
            if c >= pos {
                continue;
            }
            let d = pos - c;
            if d > MAX_DIST {
                break;
            }
            tried += 1;
            if tried > MAX_CHAIN {
                break;
            }
            let skip = match best {
                Some(b) if b.len >= NICE => break,
                // un candidato migliore deve coincidere anche sul byte oltre il match attuale
                Some(b) => pos + b.len >= end || self.buf[c + b.len] != self.buf[pos + b.len],
                None => !same4(&self.buf, c, pos),
            };
            if skip {
                continue;
            }
            let len = match_len(&self.buf, c, pos, end);
            offer(&mut best, len, d as u64 + 2);
        }
        best
    }

    /// Inserisce la posizione `p` nelle catene, se ha 4 byte disponibili.
    fn index(&mut self, p: usize) {
        if p + HASH_LEN > self.buf.len() {
            return;
        }
        let (row, tag) = hash(&self.buf, p, self.row_bits);
        self.insert(p, row, tag);
    }

    #[inline(always)]
    fn insert(&mut self, p: usize, row: usize, tag: u8) {
        let k = self.next[row] as usize % ROW_LEN;
        self.rows[row][k] = p as u32 + 1;
        self.tags[row][k] = tag;
        self.next[row] = ((k + 1) % ROW_LEN) as u8;
    }
}

impl Default for LzEncoder {
    fn default() -> Self {
        Self::new()
    }
}

/// Legge un corpo del modo 3 e aggiunge a `hist` i `len` byte ricostruiti.
/// Le distanze possono risalire dentro `hist` (i flussi precedenti del blocco).
pub fn read_body(r: &mut Reader, len: usize, hist: &mut Vec<u8>) -> Result<(), Error> {
    let start = hist.len();
    hist.reserve(len);
    let res = read_seqs(r, len, hist);
    if res.is_err() {
        hist.truncate(start);
    }
    res
}

fn read_seqs(r: &mut Reader, len: usize, hist: &mut Vec<u8>) -> Result<(), Error> {
    let nseq = r.varint()?;
    // nessun sotto-flusso può superare `len`: ogni sequenza produce almeno un byte
    let lits = read_basic_max(r, len)?;
    let lit_lens = read_basic_max(r, len)?;
    let match_lens = read_basic_max(r, len)?;
    let codes = read_basic_max(r, len)?;
    let n_extra = usize::try_from(r.varint()?).map_err(|_| Error::BadBlock)?;
    let mut bits = BitReader { buf: r.take(n_extra)?, pos: 0 };
    let (mut lr, mut mr, mut cr) = (codes_of(&lit_lens), codes_of(&match_lens), codes_of(&codes));
    let mut lit_pos = 0;
    let mut rep = REP_INIT;
    let start = hist.len();
    for _ in 0..nseq {
        let lit_n = to_usize(read_code(&mut lr, &mut bits)?)?;
        let match_n = to_usize(read_code(&mut mr, &mut bits)?)?;
        let code = read_code(&mut cr, &mut bits)?;
        let m_len = match_n.checked_add(MIN_MATCH).ok_or(Error::BadBlock)?;
        let produced = hist.len() - start;
        if lit_n > lits.len() - lit_pos
            || lit_n > len - produced
            || m_len > len - produced - lit_n
        {
            return Err(Error::BadBlock);
        }
        hist.extend_from_slice(&lits[lit_pos..lit_pos + lit_n]);
        lit_pos += lit_n;
        let d = rep_update(&mut rep, code);
        if d > hist.len() {
            return Err(Error::BadBlock);
        }
        let from = hist.len() - d;
        if d >= m_len {
            hist.extend_from_within(from..from + m_len);
        } else {
            for i in 0..m_len {
                let b = hist[from + i];
                hist.push(b);
            }
        }
    }
    if lits.len() - lit_pos != len - (hist.len() - start) {
        return Err(Error::BadBlock);
    }
    if lr.next().is_some() || mr.next().is_some() || cr.next().is_some() || !bits.at_end() {
        return Err(Error::BadBlock);
    }
    hist.extend_from_slice(&lits[lit_pos..]);
    Ok(())
}

/// Valore → (codice, numero di bit extra, bit extra), §7.1 *Codici con bit extra*.
#[inline(always)]
fn code_of(v: u64) -> (u8, u32, u64) {
    if v < 16 {
        return (v as u8, 0, 0);
    }
    let n = 63 - v.leading_zeros();
    let t = (v >> (n - 1)) & 1;
    ((16 + 2 * (n - 4) + t as u32) as u8, n - 1, v & ((1u64 << (n - 1)) - 1))
}

#[inline(always)]
fn put_code(codes: &mut Vec<u8>, extra: &mut BitWriter, v: u64) {
    let (c, n, x) = code_of(v);
    codes.push(c);
    extra.put(x, n);
}

fn codes_of(buf: &[u8]) -> std::slice::Iter<'_, u8> {
    buf.iter()
}

fn read_code(codes: &mut std::slice::Iter<'_, u8>, bits: &mut BitReader) -> Result<u64, Error> {
    let c = *codes.next().ok_or(Error::BadBlock)? as u32;
    if c < 16 {
        return Ok(c as u64);
    }
    let n = (c - 16) / 2 + 4;
    if n > 63 {
        return Err(Error::BadBlock);
    }
    let t = ((c - 16) & 1) as u64;
    Ok((1u64 << n) | (t << (n - 1)) | bits.read(n - 1)?)
}

fn to_usize(v: u64) -> Result<usize, Error> {
    usize::try_from(v).map_err(|_| Error::BadBlock)
}

/// Bit extra, dal meno significativo.
#[derive(Default)]
struct BitWriter {
    /// validi i primi `len` byte; oltre c'è spazio già allocato per le scritture a 8 byte
    out: Vec<u8>,
    len: usize,
    acc: u64,
    /// bit in `acc`: meno di 8 fra una `put` e l'altra
    n: u32,
}

impl BitWriter {
    #[inline]
    fn put(&mut self, v: u64, n: u32) {
        if n == 0 {
            return;
        }
        if n > 56 {
            return self.put_wide(v, n);
        }
        self.acc |= (v & ((1u64 << n) - 1)) << self.n;
        self.n += n;
        if self.out.len() < self.len + 8 {
            self.out.resize(self.out.len() * 2 + 64, 0);
        }
        // tutto `acc` in una scrittura: i byte interi avanzano `len`, quello parziale resta in `acc`
        self.out[self.len..self.len + 8].copy_from_slice(&self.acc.to_le_bytes());
        let bytes = self.n >> 3;
        self.len += bytes as usize;
        self.acc >>= bytes * 8;
        self.n &= 7;
    }

    /// Oltre 56 bit non stanno in `acc` insieme al resto: due scritture.
    #[cold]
    fn put_wide(&mut self, v: u64, n: u32) {
        self.put(v & 0xFFFF_FFFF, 32);
        self.put(v >> 32, n - 32);
    }

    fn finish(mut self) -> Vec<u8> {
        // l'ultima `put` ha già scritto anche il byte parziale
        self.out.truncate(self.len + (self.n > 0) as usize);
        self.out
    }
}

struct BitReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl BitReader<'_> {
    fn read(&mut self, n: u32) -> Result<u64, Error> {
        let (mut v, mut got) = (0u64, 0u32);
        while got < n {
            let byte = *self.buf.get(self.pos / 8).ok_or(Error::BadBlock)? as u64;
            let off = (self.pos % 8) as u32;
            let take = (8 - off).min(n - got);
            v |= ((byte >> off) & ((1 << take) - 1)) << got;
            got += take;
            self.pos += take as usize;
        }
        Ok(v)
    }

    /// Tutti i byte usati e riempimento dell'ultimo a zero.
    fn at_end(&self) -> bool {
        self.pos.div_ceil(8) == self.buf.len()
            && (self.pos % 8 == 0 || self.buf[self.pos / 8] >> (self.pos % 8) == 0)
    }
}


/// Aggiorna le distanze ripetute con il codice `code` (SPEC §7.1) e restituisce la distanza usata.
fn rep_update(rep: &mut [usize; 3], code: u64) -> usize {
    let d = if code < 3 {
        let k = code as usize;
        let d = rep[k];
        rep.copy_within(0..k, 1);
        d
    } else {
        rep.copy_within(0..2, 1);
        usize::try_from(code - 2).unwrap_or(usize::MAX)
    };
    rep[0] = d;
    d
}

/// Registra il candidato se è valido (len ≥ MIN_MATCH) e migliora il punteggio.
fn offer(best: &mut Option<Cand>, len: usize, code: u64) {
    if len < MIN_MATCH {
        return;
    }
    let score = len as isize - varint_len(code) as isize;
    let better = match *best {
        Some(b) => score > b.score,
        None => true,
    };
    if better {
        *best = Some(Cand { len, code, score });
    }
}

/// Hash di `HASH_LEN` byte a partire da `p`: indice di riga (`row_bits` bit alti) e tag (8 bit seguenti).
#[inline(always)]
fn hash(buf: &[u8], p: usize, row_bits: u32) -> (usize, u8) {
    // HASH_LEN byte letti come u64 (gli altri azzerati), moltiplicazione e bit alti
    let mut b = [0u8; 8];
    b[..HASH_LEN].copy_from_slice(&buf[p..p + HASH_LEN]);
    let h = u64::from_le_bytes(b).wrapping_mul(0x9E37_79B1_85EB_CA87);
    ((h >> (64 - row_bits)) as usize, (h >> (56 - row_bits)) as u8)
}

/// Lunghezza del match tra `c` e `pos`, senza superare `end`. Confronta 8 byte alla volta.
/// Bit `j` acceso se `tags[j] == tag`: 16 byte confrontati insieme (SWAR su u128, esatto).
#[inline]
fn tag_mask(tags: &[u8; ROW_LEN], tag: u8) -> u16 {
    const LO7: u128 = u128::from_ne_bytes([0x7F; 16]);
    let x = u128::from_le_bytes(*tags) ^ (tag as u128 * u128::from_ne_bytes([1; 16]));
    // byte nullo in x ⇔ bit alto spento qui
    let nz = ((x & LO7) + LO7) | x;
    let z = !nz & !LO7;
    // un bit per byte: la moltiplicazione raccoglie gli 8 bit di ogni metà in un byte
    const GATHER: u64 = 0x0102_0408_1020_4080;
    let z = z >> 7;
    let lo = (z as u64).wrapping_mul(GATHER) >> 56;
    let hi = ((z >> 64) as u64).wrapping_mul(GATHER) >> 56;
    (lo | hi << 8) as u16
}

/// I 4 byte in `c` e in `pos` coincidono (chi chiama garantisce `pos + 4 ≤ len`).
#[inline]
fn same4(buf: &[u8], c: usize, pos: usize) -> bool {
    buf[c..c + 4] == buf[pos..pos + 4]
}

#[inline(always)]
fn match_len(buf: &[u8], c: usize, pos: usize, end: usize) -> usize {
    let max = end - pos;
    let mut n = 0;
    while n + 8 <= max {
        let a = u64::from_le_bytes(buf[c + n..c + n + 8].try_into().unwrap());
        let b = u64::from_le_bytes(buf[pos + n..pos + n + 8].try_into().unwrap());
        let x = a ^ b;
        if x != 0 {
            return n + (x.trailing_zeros() / 8) as usize;
        }
        n += 8;
    }
    while n < max && buf[c + n] == buf[pos + n] {
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Codifica i flussi in ordine con un solo match finder.
    fn encode_all(streams: &[&[u8]]) -> Vec<Option<Vec<u8>>> {
        let mut enc = LzEncoder::new();
        streams.iter().map(|s| enc.put_body(s)).collect()
    }

    /// Decodifica i corpi in ordine con una storia condivisa. Un flusso senza corpo è grezzo.
    fn decode_all(streams: &[&[u8]], bodies: &[Option<Vec<u8>>]) -> Vec<u8> {
        let mut hist = Vec::new();
        for (raw, body) in streams.iter().zip(bodies) {
            match body {
                Some(b) => {
                    let mut r = Reader::new(b);
                    assert!(read_body(&mut r, raw.len(), &mut hist).is_ok());
                    assert_eq!(r.remaining(), 0);
                }
                None => hist.extend_from_slice(raw),
            }
        }
        hist
    }

    /// Codifica e decodifica, verificando che la storia ricostruita sia identica.
    fn roundtrip(streams: &[&[u8]]) -> Vec<Option<Vec<u8>>> {
        let bodies = encode_all(streams);
        assert_eq!(decode_all(streams, &bodies), streams.concat());
        bodies
    }

    #[test]
    fn tag_mask_matches_scalar() {
        let mut x = 0x9E37_79B9u32;
        for _ in 0..20_000 {
            let mut tags = [0u8; ROW_LEN];
            for t in tags.iter_mut() {
                x ^= x << 13; x ^= x >> 17; x ^= x << 5;
                *t = (x % 4) as u8 * 0x55;
            }
            let tag = (x >> 8) as u8 % 4 * 0x55;
            let want = tags.iter().enumerate().fold(0u16, |m, (j, &t)| m | ((t == tag) as u16) << j);
            assert_eq!(tag_mask(&tags, tag), want);
        }
    }

    #[test]
    fn second_stream_copies_first() {
        let s1: Vec<u8> = "https://api.github.com/users/x\n".repeat(10).into_bytes();
        let s2 = s1.clone();
        let bodies = roundtrip(&[&s1[..], &s2[..]]);
        let shared = bodies[1].as_ref().expect("secondo flusso con match");
        let fresh = LzEncoder::new()
            .put_body(&s2)
            .expect("flusso fresco con match");
        assert!(shared.len() * 2 < fresh.len());
    }

    #[test]
    fn rep_codes_are_used_and_roundtrip() {
        let data = b"abcdefgh".repeat(50);
        let bodies = roundtrip(&[&data[..]]);
        let body = bodies[0].as_ref().expect("match");
        let mut r = Reader::new(body);
        let nseq = r.varint().ok().expect("numero di sequenze");
        for _ in 0..3 {
            read_basic(&mut r).ok().expect("sotto-flusso");
        }
        let codes = read_basic(&mut r).ok().expect("distanze");
        assert_eq!(codes.len() as u64, nseq);
        assert!(codes.iter().any(|&c| c < 3));
    }

    #[test]
    fn codes_with_extra_bits_roundtrip() {
        let vals = [0u64, 1, 15, 16, 17, 23, 24, 31, 32, 1000, 65535, 1 << 40, u64::MAX >> 1, u64::MAX];
        let mut w = BitWriter::default();
        let mut codes = Vec::new();
        for &v in &vals {
            put_code(&mut codes, &mut w, v);
        }
        assert!(codes.iter().all(|&c| c <= 135));
        let buf = w.finish();
        let mut br = BitReader { buf: &buf, pos: 0 };
        let mut it = codes_of(&codes);
        for &v in &vals {
            assert_eq!(read_code(&mut it, &mut br).unwrap(), v);
        }
        assert!(br.at_end());
        // codice 136 o oltre: rifiutato
        let mut it = [136u8].iter();
        assert!(read_code(&mut it, &mut BitReader { buf: &[0; 16], pos: 0 }).is_err());
    }

    #[test]
    fn overlap_and_zeros() {
        let abc: Vec<u8> = b"abc".repeat(1000);
        assert!(roundtrip(&[&abc[..]])[0].is_some());
        let zeros = vec![0u8; 10_000];
        let bodies = roundtrip(&[&zeros[..]]);
        assert!(bodies[0].as_ref().map_or(false, |b| b.len() < 100));
    }

    #[test]
    fn random_bytes_roundtrip() {
        let mut x: u32 = 12345;
        let rnd: Vec<u8> = (0..100_000)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (x >> 16) as u8
            })
            .collect();
        roundtrip(&[&rnd[..]]);
    }

    #[test]
    fn short_stream_then_copy() {
        // l'hash delle catene usa HASH_LEN byte: il flusso corto deve averne almeno tanti
        let s1 = b"abcdef".to_vec();
        let s2 = b"abcdefabcdef".to_vec();
        let bodies = roundtrip(&[&s1[..], &s2[..]]);
        assert!(bodies[0].is_none());
        assert!(bodies[1].is_some());
    }

    #[test]
    fn corrupt_bodies_never_panic() {
        let s1: Vec<u8> = "https://api.github.com/users/x\n".repeat(10).into_bytes();
        let mut s2 = s1[..100].to_vec();
        s2.extend_from_slice(b"-- tail --");
        s2.extend_from_slice(&s1[40..]);
        let bodies = encode_all(&[&s1[..], &s2[..]]);
        let body = bodies[1].clone().expect("corpo");
        let prefix = s1.clone();
        let check = |bad: &[u8]| {
            let mut hist = prefix.clone();
            let ok = read_body(&mut Reader::new(bad), s2.len(), &mut hist).is_ok();
            let grown = hist.len() - prefix.len();
            assert_eq!(grown, if ok { s2.len() } else { 0 });
        };
        for cut in 0..body.len() {
            check(&body[..cut]);
        }
        for i in 0..body.len() {
            for f in [0x01u8, 0x80, 0xFF] {
                let mut bad = body.clone();
                bad[i] ^= f;
                check(&bad);
            }
        }
    }
}
