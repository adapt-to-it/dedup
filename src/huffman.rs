//! Huffman canonico per un flusso di byte (SPEC §7.1, modi 0/1/2).
use crate::value::Error;
use crate::wire::{put_varint, varint_len, Reader};

/// Lunghezza massima di un codice, in bit.
pub const MAX_CODE_LEN: u8 = 12;

/// Somma massima delle lunghezze originali dei flussi di un blocco (SPEC §7.1).
pub const MAX_STREAM_LEN: usize = 1 << 28;

/// Scrive un flusso scegliendo il più corto fra i modi 0–3.
/// `lz` è il match finder del blocco: riceve ogni flusso, che diventa storia per i successivi.
pub fn put_stream(out: &mut Vec<u8>, raw: &[u8], lz: &mut crate::lz::LzEncoder) {
    let plan = plan_basic(raw);
    // il corpo LZ si scrive solo se batte i modi 0–2
    if lz.put_body_within(out, raw, plan.total) {
        return;
    }
    write_basic(out, raw, &plan);
}

/// Istogramma a quattro tabelle u32 (i flussi stanno sotto 2^28 byte).
fn histogram(raw: &[u8]) -> [u64; 256] {
    let mut t = [[0u32; 256]; 4];
    let mut ch = raw.chunks_exact(16);
    for c in &mut ch {
        let a = u64::from_le_bytes(c[0..8].try_into().unwrap());
        let b = u64::from_le_bytes(c[8..16].try_into().unwrap());
        for i in 0..2 {
            let x = a >> (32 * i);
            t[0][(x & 0xFF) as usize] += 1;
            t[1][((x >> 8) & 0xFF) as usize] += 1;
            t[2][((x >> 16) & 0xFF) as usize] += 1;
            t[3][((x >> 24) & 0xFF) as usize] += 1;
            let y = b >> (32 * i);
            t[0][(y & 0xFF) as usize] += 1;
            t[1][((y >> 8) & 0xFF) as usize] += 1;
            t[2][((y >> 16) & 0xFF) as usize] += 1;
            t[3][((y >> 24) & 0xFF) as usize] += 1;
        }
    }
    for &b in ch.remainder() {
        t[0][b as usize] += 1;
    }
    let mut f = [0u64; 256];
    for s in 0..256 {
        f[s] = t[0][s] as u64 + t[1][s] as u64 + t[2][s] as u64 + t[3][s] as u64;
    }
    f
}

/// Modo scelto per un flusso e byte esatti che `put_basic` scriverebbe.
pub(crate) struct Plan {
    /// byte totali che put_basic scrive
    pub(crate) total: usize,
    /// 0 vuoto/raw, 1 huffman, 2 costante
    mode: u8,
    lens: [u8; 256],
    nsym: usize,
    nb: usize,
}

pub(crate) fn plan_basic(raw: &[u8]) -> Plan {
    let v = varint_len(raw.len() as u64);
    let mut p = Plan { total: v + 1, mode: 0, lens: [0; 256], nsym: 0, nb: 0 };
    if raw.is_empty() {
        return p;
    }
    let freq = histogram(raw);
    let nsym = freq.iter().filter(|&&f| f > 0).count();
    if nsym == 1 {
        p.total = v + 2;
        p.mode = 2;
        return p;
    }
    let lens = code_lengths(&freq);
    let nbits: u64 = (0..256).map(|s| freq[s] * lens[s] as u64).sum();
    let nb = nbits.div_ceil(8) as usize;
    let body = varint_len(nsym as u64) + 2 * nsym + varint_len(nb as u64) + nb;
    if body < raw.len() {
        p.mode = 1;
        p.total = v + 1 + body;
        p.lens = lens;
        p.nsym = nsym;
        p.nb = nb;
    } else {
        p.total = v + 1 + raw.len();
    }
    p
}

/// Scrive un flusso con i soli modi 0–2 (anche i sotto-flussi del modo LZ).
pub fn put_basic(out: &mut Vec<u8>, raw: &[u8]) {
    let plan = plan_basic(raw);
    write_basic(out, raw, &plan);
}

pub(crate) fn write_basic(out: &mut Vec<u8>, raw: &[u8], p: &Plan) {
    out.reserve(p.total + 8);
    put_varint(out, raw.len() as u64);
    match p.mode {
        2 => {
            out.push(2);
            out.push(raw[0]);
            return;
        }
        0 => {
            out.push(0);
            out.extend_from_slice(raw);
            return;
        }
        _ => {}
    }
    let lens = &p.lens;
    let mut syms: Vec<(u8, u8)> = (0..256).filter(|&s| lens[s] > 0).map(|s| (lens[s], s as u8)).collect();
    syms.sort_unstable();
    let codes = canonical_codes(&syms);
    // codice << 4 | lunghezza in una sola parola
    let mut tab = [0u32; 256];
    for (&(len, sym), &c) in syms.iter().zip(&codes) {
        tab[sym as usize] = c << 4 | len as u32;
    }
    out.push(1);
    put_varint(out, p.nsym as u64);
    for &(len, sym) in &syms {
        out.push(sym);
        out.push(len);
    }
    put_varint(out, p.nb as u64);

    let base = out.len();
    out.resize(base + p.nb + 8, 0);
    let dst = &mut out[base..];
    let mut pos = 0usize;
    let mut acc: u64 = 0;
    let mut nbits: u32 = 0;
    let mut ch = raw.chunks_exact(4);
    for c in &mut ch {
        for &b in c {
            let e = tab[b as usize];
            let l = e & 15;
            acc = (acc << l) | (e >> 4) as u64;
            nbits += l;
        }
        // nbits <= 7 + 48
        let w = acc << (64 - nbits);
        dst[pos..pos + 8].copy_from_slice(&w.to_be_bytes());
        pos += (nbits >> 3) as usize;
        nbits &= 7;
    }
    for &b in ch.remainder() {
        let e = tab[b as usize];
        let l = e & 15;
        acc = (acc << l) | (e >> 4) as u64;
        nbits += l;
    }
    if nbits > 0 {
        let w = acc << (64 - nbits);
        dst[pos..pos + 8].copy_from_slice(&w.to_be_bytes());
        pos += nbits.div_ceil(8) as usize;
    }
    debug_assert_eq!(pos, p.nb);
    out.truncate(base + pos);
}

/// Legge un flusso in uno qualsiasi dei modi 0–3 e lo aggiunge a `hist`, la storia del blocco.
/// Restituisce l'intervallo del flusso dentro `hist`.
pub fn read_stream(r: &mut Reader, hist: &mut Vec<u8>) -> Result<std::ops::Range<usize>, Error> {
    let len = read_len(r)?;
    if len > MAX_STREAM_LEN - hist.len().min(MAX_STREAM_LEN) {
        return Err(Error::BadBlock);
    }
    let start = hist.len();
    match r.u8()? {
        3 => crate::lz::read_body(r, len, hist)?,
        m => hist.extend_from_slice(&read_mode(r, m, len)?),
    }
    Ok(start..hist.len())
}

/// Legge un flusso con i soli modi 0–2.
pub fn read_basic(r: &mut Reader) -> Result<Vec<u8>, Error> {
    read_basic_max(r, MAX_STREAM_LEN)
}

/// Come `read_basic`, rifiutando lunghezze oltre `max` prima di allocare.
pub fn read_basic_max(r: &mut Reader, max: usize) -> Result<Vec<u8>, Error> {
    let len = read_len(r)?;
    if len > max {
        return Err(Error::BadBlock);
    }
    let m = r.u8()?;
    read_mode(r, m, len)
}

fn read_len(r: &mut Reader) -> Result<usize, Error> {
    let len = usize::try_from(r.varint()?).map_err(|_| Error::BadBlock)?;
    if len > MAX_STREAM_LEN {
        return Err(Error::BadBlock);
    }
    Ok(len)
}

fn read_mode(r: &mut Reader, mode: u8, len: usize) -> Result<Vec<u8>, Error> {
    match mode {
        0 => Ok(r.take(len)?.to_vec()),
        1 => read_huffman(r, len),
        2 => {
            let b = r.u8()?;
            Ok(vec![b; len])
        }
        _ => Err(Error::BadBlock),
    }
}

/// Lunghezze di codice per le frequenze, con limite `MAX_CODE_LEN`:
/// se l'albero è troppo profondo, le frequenze si dimezzano (minimo 1) e si riprova.
fn code_lengths(raw_freq: &[u64; 256]) -> [u8; 256] {
    let mut freq = *raw_freq;
    loop {
        let lens = huffman_lengths(&freq);
        if lens.iter().all(|&l| l <= MAX_CODE_LEN) {
            return lens;
        }
        for f in freq.iter_mut() {
            if *f > 0 {
                *f = (*f >> 1).max(1);
            }
        }
    }
}

/// Lunghezze di Huffman non limitate (almeno due simboli con frequenza > 0).
/// Due code ordinate per (peso, id): stessa sequenza di estrazioni dell'heap, quindi stesso albero.
fn huffman_lengths(freq: &[u64; 256]) -> [u8; 256] {
    let mut leaves: [(u64, u16); 256] = [(0, 0); 256];
    let mut n = 0;
    for s in 0..256 {
        if freq[s] > 0 {
            leaves[n] = (freq[s], s as u16);
            n += 1;
        }
    }
    let leaves = &mut leaves[..n];
    leaves.sort_unstable();
    // nodi interni: peso e figli (id < 256 foglia, altrimenti 256 + indice interno)
    let mut iw = [0u64; 256];
    let mut kids = [(0u16, 0u16); 256];
    let (mut li, mut ii, mut ni) = (0usize, 0usize, 0usize);
    let pop = |li: &mut usize, ii: &mut usize, iw: &[u64; 256], ni: usize| -> (u64, u16) {
        if *li < n && (*ii >= ni || (leaves[*li].0, leaves[*li].1) < (iw[*ii], 256 + *ii as u16)) {
            *li += 1;
            leaves[*li - 1]
        } else {
            *ii += 1;
            (iw[*ii - 1], 255 + *ii as u16)
        }
    };
    for _ in 0..n - 1 {
        let (wa, a) = pop(&mut li, &mut ii, &iw, ni);
        let (wb, b) = pop(&mut li, &mut ii, &iw, ni);
        iw[ni] = wa + wb;
        kids[ni] = (a, b);
        ni += 1;
    }
    let mut depth = [0u8; 256];
    let mut lens = [0u8; 256];
    for k in (0..ni).rev() {
        let d = depth[k] + 1;
        for c in [kids[k].0, kids[k].1] {
            if c >= 256 { depth[c as usize - 256] = d; } else { lens[c as usize] = d; }
        }
    }
    lens
}

/// Codici canonici per coppie (lunghezza, simbolo) già ordinate.
fn canonical_codes(syms: &[(u8, u8)]) -> Vec<u32> {
    let mut codes = Vec::with_capacity(syms.len());
    let mut code: u32 = 0;
    let mut prev: u8 = 0;
    for (i, &(len, _)) in syms.iter().enumerate() {
        if i > 0 {
            code = (code + 1) << (len - prev);
        }
        prev = len;
        codes.push(code);
    }
    codes
}

/// Corpo in modo 1: simboli, lunghezza del flusso di bit, bit.
fn read_huffman(r: &mut Reader, len: usize) -> Result<Vec<u8>, Error> {
    let n = r.varint()?;
    if n == 0 || n > 256 {
        return Err(Error::BadBlock);
    }
    let mut syms: Vec<(u8, u8)> = Vec::with_capacity(n as usize);
    let mut seen = [false; 256];
    let mut kraft: u32 = 0;
    for _ in 0..n {
        let sym = r.u8()?;
        let l = r.u8()?;
        if l == 0 || l > MAX_CODE_LEN || seen[sym as usize] {
            return Err(Error::BadBlock);
        }
        seen[sym as usize] = true;
        kraft += 1u32 << (MAX_CODE_LEN - l);
        syms.push((l, sym));
    }
    if kraft > 1u32 << MAX_CODE_LEN {
        return Err(Error::BadBlock);
    }
    syms.sort_unstable();
    let codes = canonical_codes(&syms);

    // tabella indicizzata dai 12 bit successivi: (simbolo, lunghezza), lunghezza 0 = nessun codice
    let mut table = vec![(0u8, 0u8); 1usize << MAX_CODE_LEN];
    for (&(l, sym), &c) in syms.iter().zip(&codes) {
        let shift = MAX_CODE_LEN - l;
        let start = (c as usize) << shift;
        let end = start + (1usize << shift);
        for e in &mut table[start..end] {
            *e = (sym, l);
        }
    }

    let n_bytes = usize::try_from(r.varint()?).map_err(|_| Error::BadBlock)?;
    let bits = r.take(n_bytes)?;
    // ogni simbolo occupa almeno un bit
    if len > n_bytes * 8 {
        return Err(Error::Eof);
    }

    let mut out = Vec::with_capacity(len);
    let mut acc: u64 = 0;
    let mut nbits: u32 = 0;
    let mut pos = 0usize;
    let mask = (1usize << MAX_CODE_LEN) - 1;
    for _ in 0..len {
        while nbits < MAX_CODE_LEN as u32 && pos < bits.len() {
            acc = (acc << 8) | bits[pos] as u64;
            nbits += 8;
            pos += 1;
        }
        let idx = if nbits >= MAX_CODE_LEN as u32 {
            ((acc >> (nbits - MAX_CODE_LEN as u32)) as usize) & mask
        } else {
            ((acc << (MAX_CODE_LEN as u32 - nbits)) as usize) & mask
        };
        let (sym, l) = table[idx];
        if l == 0 {
            return Err(Error::BadBlock);
        }
        if l as u32 > nbits {
            return Err(Error::Eof);
        }
        nbits -= l as u32;
        out.push(sym);
    }
    // i bit residui devono essere solo il padding dell'ultimo byte
    if nbits as usize + 8 * (bits.len() - pos) >= 8 {
        return Err(Error::BadBlock);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {

    #[test]
    fn basic_len_matches_put_basic() {
        let mut seed = 7u64;
        let mut cases: Vec<Vec<u8>> = vec![vec![], vec![5], vec![9; 300], (0..=255).collect()];
        for n in [2usize, 17, 100, 1000, 5000] {
            for spread in [2u64, 5, 40, 256] {
                cases.push((0..n).map(|_| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); ((seed >> 33) % spread) as u8 }).collect());
            }
        }
        for raw in &cases {
            let mut out = Vec::new();
            put_basic(&mut out, raw);
            assert_eq!(plan_basic(raw).total, out.len(), "len {}", raw.len());
        }
    }
    use super::*;

    fn encode(raw: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        put_stream(&mut out, raw, &mut crate::lz::LzEncoder::new());
        out
    }

    fn roundtrip(raw: &[u8]) -> Vec<u8> {
        let enc = encode(raw);
        let mut r = Reader::new(&enc);
        let mut h = Vec::new();
        let rg = read_stream(&mut r, &mut h).unwrap();
        let back = h[rg].to_vec();
        assert_eq!(r.remaining(), 0);
        assert_eq!(back, raw);
        enc
    }


    use std::cmp::Reverse; use std::collections::BinaryHeap;
/// Lunghezze di Huffman non limitate (almeno due simboli con frequenza > 0).
fn huffman_lengths_ref(freq: &[u64; 256]) -> [u8; 256] {
    // i nodi 0..256 sono le foglie (indice = simbolo), poi i nodi interni
    let mut parent: Vec<usize> = vec![usize::MAX; 256];
    let mut heap = BinaryHeap::new();
    for (s, &f) in freq.iter().enumerate() {
        if f > 0 {
            heap.push(Reverse((f, s)));
        }
    }
    while heap.len() > 1 {
        let Reverse((wa, a)) = heap.pop().unwrap();
        let Reverse((wb, b)) = heap.pop().unwrap();
        let id = parent.len();
        parent.push(usize::MAX);
        parent[a] = id;
        parent[b] = id;
        heap.push(Reverse((wa + wb, id)));
    }
    let mut lens = [0u8; 256];
    for s in 0..256 {
        if freq[s] > 0 {
            let mut d = 0u8;
            let mut n = s;
            while parent[n] != usize::MAX {
                n = parent[n];
                d += 1;
            }
            lens[s] = d;
        }
    }
    lens
}


    #[test]
    fn histogram_matches_naive() {
        let mut st = 0xdead_beef_1234_5678u64;
        for n in [0usize, 1, 7, 15, 16, 17, 31, 33, 100, 1000, 4099] {
            for spread in [1u64, 3, 256] {
                let raw: Vec<u8> = (0..n).map(|_| (xorshift(&mut st) % spread) as u8).collect();
                let mut f = [0u64; 256];
                for &b in &raw { f[b as usize] += 1; }
                assert_eq!(histogram(&raw), f);
            }
        }
    }

    #[test]
    fn two_queue_equals_heap() {
        let mut st = 0x1234_5678_9abc_def1u64;
        for it in 0..200000 {
            let mut f = [0u64; 256];
            let nsym = 2 + (xorshift(&mut st) % 255) as usize;
            let maxf = [2u64, 3, 5, 17, 1000, 1 << 40][it % 6];
            for _ in 0..nsym { let s = (xorshift(&mut st) % 256) as usize; f[s] = 1 + xorshift(&mut st) % maxf; }
            if f.iter().filter(|&&x| x > 0).count() < 2 { continue; }
            assert_eq!(huffman_lengths(&f), huffman_lengths_ref(&f));
        }
    }
    fn xorshift(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    fn skewed(n: usize) -> Vec<u8> {
        let mut st = 0x9E37_79B9_7F4A_7C15u64;
        (0..n)
            .map(|_| {
                let x = xorshift(&mut st);
                if x & 3 != 0 { ((x >> 8) % 4) as u8 } else { (x >> 8) as u8 }
            })
            .collect()
    }

    #[test]
    fn empty() {
        let enc = roundtrip(&[]);
        assert_eq!(enc, vec![0, 0]);
    }

    #[test]
    fn one_byte() {
        roundtrip(&[7]);
    }

    #[test]
    fn constant() {
        let raw = vec![42u8; 1000];
        let enc = roundtrip(&raw);
        assert_eq!(enc[varint_len(1000)], 2);
    }

    #[test]
    fn all_256_distinct() {
        let raw: Vec<u8> = (0..=255u8).collect();
        roundtrip(&raw);
    }

    #[test]
    fn skewed_random_is_smaller() {
        let raw = skewed(100_000);
        let enc = roundtrip(&raw);
        assert!(enc.len() < raw.len());
        assert_eq!(enc[varint_len(raw.len() as u64)], 1);
    }

    #[test]
    fn uniform_random_falls_back_to_raw() {
        let mut st = 0x0123_4567_89AB_CDEFu64;
        let raw: Vec<u8> = (0..10_000).map(|_| xorshift(&mut st) as u8).collect();
        let enc = roundtrip(&raw);
        assert_eq!(enc[varint_len(raw.len() as u64)], 0);
    }

    #[test]
    fn fibonacci_frequencies_are_length_limited() {
        let weights: [u64; 14] = [1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377];
        let mut freq = [0u64; 256];
        let mut raw = Vec::new();
        for (s, &w) in weights.iter().enumerate() {
            freq[s] = w;
            raw.extend(std::iter::repeat(s as u8).take(w as usize));
        }
        assert!(huffman_lengths(&freq).iter().any(|&l| l > MAX_CODE_LEN));
        assert!(code_lengths(&freq).iter().all(|&l| l <= MAX_CODE_LEN));
        roundtrip(&raw);
    }

    #[test]
    fn corrupted_mode_is_rejected() {
        let raw = skewed(1000);
        let mut enc = encode(&raw);
        enc[varint_len(raw.len() as u64)] = 9;
        let mut r = Reader::new(&enc);
        assert!(matches!(read_stream(&mut r, &mut Vec::new()), Err(Error::BadBlock)));
    }
}
