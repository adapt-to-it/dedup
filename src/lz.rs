//! Modo LZ di un flusso (SPEC §7.1, modo 3): match finder con storia condivisa del blocco.
use crate::huffman::{put_basic, read_basic};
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

/// Bit della tabella di hash (4 byte → 17 bit).
const HASH_BITS: u32 = 17;
/// Candidati controllati per posizione nella catena.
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
    /// Ultima posizione (pos + 1) per ogni hash, 0 = vuoto.
    head: Vec<u32>,
    /// Per ogni posizione, la precedente con lo stesso hash (pos + 1), 0 = nessuna.
    chain: Vec<u32>,
}

impl LzEncoder {
    pub fn new() -> Self {
        LzEncoder {
            buf: Vec::new(),
            head: vec![0u32; 1 << HASH_BITS],
            chain: Vec::new(),
        }
    }

    /// Corpo del modo 3 per `raw` (senza lunghezza né byte di modo), che può copiare dalla storia,
    /// oppure `None` se non trova match utili. In ogni caso aggiunge `raw` alla storia.
    pub fn put_body(&mut self, raw: &[u8]) -> Option<Vec<u8>> {
        let start = self.buf.len();
        self.buf.extend_from_slice(raw);
        let end = self.buf.len();
        self.chain.resize(end, 0);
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
        let mut pos = start;
        let mut lit_start = start;
        let mut misses: usize = 0;
        // match già calcolato per `pos` dal passo lazy precedente
        let mut next: Option<(usize, Option<Cand>)> = None;
        while pos < end {
            let cur = match next.take() {
                Some((p, c)) if p == pos => c,
                _ => self.best(pos, end, &rep),
            };
            self.index(pos);
            let Some(cur) = cur else {
                // dati senza ripetizioni: il passo cresce, come in LZ4
                misses += 1;
                pos = (pos + 1 + (misses >> SKIP_SHIFT)).min(end);
                continue;
            };
            misses = 0;
            // lazy di un passo: il letterale in `pos` se in `pos + 1` il match rende almeno 2 punti in più
            if cur.len < NICE {
                let n = self.best(pos + 1, end, &rep);
                if n.map_or(false, |n| n.score >= cur.score + 2) {
                    next = Some((pos + 1, n));
                    pos += 1;
                    continue;
                }
            }
            for p in pos + 1..(pos + cur.len).min(pos + 1 + MAX_INSERT) {
                self.index(p);
            }
            lits.extend_from_slice(&self.buf[lit_start..pos]);
            put_varint(&mut lit_lens, (pos - lit_start) as u64);
            put_varint(&mut match_lens, (cur.len - MIN_MATCH) as u64);
            put_varint(&mut codes, cur.code);
            rep_update(&mut rep, cur.code);
            nseq += 1;
            pos += cur.len;
            lit_start = pos;
        }
        if nseq == 0 {
            return None;
        }
        lits.extend_from_slice(&self.buf[lit_start..end]);

        let mut out = Vec::new();
        put_varint(&mut out, nseq);
        put_basic(&mut out, &lits);
        put_basic(&mut out, &lit_lens);
        put_basic(&mut out, &match_lens);
        put_basic(&mut out, &codes);
        Some(out)
    }

    /// Miglior match che inizia in `pos` e finisce entro `end`: prima le distanze ripetute, poi la catena.
    fn best(&self, pos: usize, end: usize, rep: &[usize; 3]) -> Option<Cand> {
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
        let mut cur = if pos + HASH_LEN <= end { self.head[hash(&self.buf, pos)] } else { 0 };
        for _ in 0..MAX_CHAIN {
            if cur == 0 {
                break;
            }
            let c = (cur - 1) as usize;
            let d = pos - c;
            if d > MAX_DIST {
                break;
            }
            // scarto rapido: un candidato migliore deve coincidere anche sul byte oltre il match attuale
            let skip = match best {
                Some(b) if b.len >= NICE => break,
                // un candidato migliore deve coincidere anche sul byte oltre il match attuale
                Some(b) => pos + b.len >= end || self.buf[c + b.len] != self.buf[pos + b.len],
                None => !same4(&self.buf, c, pos),
            };
            if skip {
                cur = self.chain[c];
                continue;
            }
            let len = match_len(&self.buf, c, pos, end);
            offer(&mut best, len, d as u64 + 2);
            cur = self.chain[c];
        }
        best
    }

    /// Inserisce la posizione `p` nelle catene, se ha 4 byte disponibili.
    fn index(&mut self, p: usize) {
        if p + HASH_LEN > self.buf.len() {
            return;
        }
        let h = hash(&self.buf, p);
        self.chain[p] = self.head[h];
        self.head[h] = p as u32 + 1;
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
    let lits = read_basic(r)?;
    let lit_lens = read_basic(r)?;
    let match_lens = read_basic(r)?;
    let codes = read_basic(r)?;
    let mut lr = Reader::new(&lit_lens);
    let mut mr = Reader::new(&match_lens);
    let mut cr = Reader::new(&codes);
    let mut lit_pos = 0;
    let mut rep = REP_INIT;
    let start = hist.len();
    for _ in 0..nseq {
        let lit_n = sub_len(&mut lr)?;
        let match_n = sub_len(&mut mr)?;
        let code = cr.varint().map_err(|_| Error::BadBlock)?;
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
        for _ in 0..m_len {
            let b = hist[hist.len() - d];
            hist.push(b);
        }
    }
    if lits.len() - lit_pos != len - (hist.len() - start) {
        return Err(Error::BadBlock);
    }
    if lr.remaining() != 0 || mr.remaining() != 0 || cr.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    hist.extend_from_slice(&lits[lit_pos..]);
    Ok(())
}

/// Legge un varint da un sotto-flusso già completo: se manca o non sta in `usize`, il blocco è malformato.
fn sub_len(r: &mut Reader) -> Result<usize, Error> {
    let v = r.varint().map_err(|_| Error::BadBlock)?;
    usize::try_from(v).map_err(|_| Error::BadBlock)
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

/// Hash di 4 byte LE a `HASH_BITS` bit, a partire da `p`.
fn hash(buf: &[u8], p: usize) -> usize {
    // HASH_LEN byte letti come u64 (gli altri azzerati), moltiplicazione e bit alti
    let mut b = [0u8; 8];
    b[..HASH_LEN].copy_from_slice(&buf[p..p + HASH_LEN]);
    (u64::from_le_bytes(b).wrapping_mul(0x9E37_79B1_85EB_CA87) >> (64 - HASH_BITS)) as usize
}

/// Lunghezza del match tra `c` e `pos`, senza superare `end`. Confronta 8 byte alla volta.
/// I 4 byte in `c` e in `pos` coincidono (chi chiama garantisce `pos + 4 ≤ len`).
#[inline]
fn same4(buf: &[u8], c: usize, pos: usize) -> bool {
    buf[c..c + 4] == buf[pos..pos + 4]
}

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
        let mut cr = Reader::new(&codes);
        let small = (0..nseq).any(|_| cr.varint().ok().expect("codice") < 3);
        assert!(small);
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
