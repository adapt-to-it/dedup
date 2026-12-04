//! Modo LZ di un flusso (SPEC §7.1, modo 3): match finder e ricostruzione.
use crate::huffman::{put_basic, read_basic};
use crate::value::Error;
use crate::wire::{put_varint, Reader};

/// Lunghezza minima di un match, in byte.
pub const MIN_MATCH: usize = 4;

/// Entrate della tabella hash (potenza di due, sta in L1/L2).
const HASH_SIZE: usize = 1 << 14;
/// Distanza massima di un match accettato.
const WINDOW: usize = 1 << 16;
/// Inserimenti nella tabella per ogni match (limite di velocità).
const MAX_INSERTS: usize = 16;

/// Corpo del modo 3 per `raw` (senza lunghezza né byte di modo), oppure `None` se non trova match utili.
/// I sotto-flussi si scrivono con `crate::huffman::put_basic`.
pub fn put_body(raw: &[u8]) -> Option<Vec<u8>> {
    let n = raw.len();
    let mut table = vec![0u32; HASH_SIZE];
    let mut lits: Vec<u8> = Vec::new();
    let mut lit_lens: Vec<u8> = Vec::new();
    let mut match_lens: Vec<u8> = Vec::new();
    let mut dists: Vec<u8> = Vec::new();
    let mut count: u64 = 0;
    let mut lit_start = 0;
    let mut i = 0;
    while i + MIN_MATCH <= n {
        let (len, dist) = find(raw, &table, i);
        table[hash4(load32(raw, i))] = (i + 1) as u32;
        if len < MIN_MATCH {
            i += 1;
            continue;
        }
        // lazy: se a i+1 il match è più lungo di almeno 2, si emette un letterale
        let (len2, _) = find(raw, &table, i + 1);
        if len2 >= len + 2 {
            i += 1;
            continue;
        }
        lits.extend_from_slice(&raw[lit_start..i]);
        put_varint(&mut lit_lens, (i - lit_start) as u64);
        put_varint(&mut match_lens, (len - MIN_MATCH) as u64);
        put_varint(&mut dists, (dist - 1) as u64);
        count += 1;
        // inserisce le posizioni interne al match, al più MAX_INSERTS
        let end = i + len;
        let mut j = i + 1;
        let mut inserts = 0;
        while j < end && j + MIN_MATCH <= n && inserts < MAX_INSERTS {
            table[hash4(load32(raw, j))] = (j + 1) as u32;
            j += 1;
            inserts += 1;
        }
        i = end;
        lit_start = end;
    }
    if count == 0 {
        return None;
    }
    // i letterali finali restano nel flusso dei letterali
    lits.extend_from_slice(&raw[lit_start..]);
    let mut out = Vec::new();
    put_varint(&mut out, count);
    put_basic(&mut out, &lits);
    put_basic(&mut out, &lit_lens);
    put_basic(&mut out, &match_lens);
    put_basic(&mut out, &dists);
    Some(out)
}

/// Legge il corpo del modo 3 e restituisce esattamente `len` byte.
/// I sotto-flussi si leggono con `crate::huffman::read_basic`.
pub fn read_body(r: &mut Reader, len: usize) -> Result<Vec<u8>, Error> {
    let count = r.varint()?;
    let lits = read_basic(r)?;
    let lit_lens = read_basic(r)?;
    let match_lens = read_basic(r)?;
    let dists = read_basic(r)?;
    let mut lit_r = Reader::new(&lits);
    let mut lit_len_r = Reader::new(&lit_lens);
    let mut match_r = Reader::new(&match_lens);
    let mut dist_r = Reader::new(&dists);
    let mut out = Vec::with_capacity(len);
    for _ in 0..count {
        let room = len - out.len();
        let l = bounded(lit_len_r.varint()?, room)?;
        out.extend_from_slice(lit_r.take(l)?);
        let room = len - out.len();
        let mlen = match_r
            .varint()?
            .checked_add(MIN_MATCH as u64)
            .ok_or(Error::BadBlock)?;
        let mlen = bounded(mlen, room)?;
        let dist = dist_r.varint()?.checked_add(1).ok_or(Error::BadBlock)?;
        if dist > out.len() as u64 {
            return Err(Error::BadBlock);
        }
        let dist = dist as usize;
        let start = out.len() - dist;
        if dist >= mlen {
            out.extend_from_within(start..start + mlen);
        } else {
            // copia sovrapposta: byte per byte
            for k in 0..mlen {
                let b = out[start + k];
                out.push(b);
            }
        }
    }
    let rest_len = lit_r.remaining();
    let rest = lit_r.take(rest_len)?;
    if rest.len() != len - out.len() {
        return Err(Error::BadBlock);
    }
    out.extend_from_slice(rest);
    if lit_len_r.remaining() != 0 || match_r.remaining() != 0 || dist_r.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    Ok(out)
}

/// Valore di lunghezza che deve stare nello spazio rimasto.
fn bounded(v: u64, room: usize) -> Result<usize, Error> {
    if v > room as u64 {
        Err(Error::BadBlock)
    } else {
        Ok(v as usize)
    }
}

fn hash4(x: u32) -> usize {
    (x.wrapping_mul(2654435761) >> 18) as usize
}

fn load32(s: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([s[i], s[i + 1], s[i + 2], s[i + 3]])
}

fn load64(s: &[u8], i: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&s[i..i + 8]);
    u64::from_le_bytes(b)
}

/// Lunghezza del prefisso comune di `raw[a..]` e `raw[b..]`, con `a < b`.
fn match_len(raw: &[u8], a: usize, b: usize) -> usize {
    let max = raw.len() - b;
    let mut n = 0;
    while n + 8 <= max {
        let x = load64(raw, a + n) ^ load64(raw, b + n);
        if x != 0 {
            return n + (x.trailing_zeros() / 8) as usize;
        }
        n += 8;
    }
    while n < max && raw[a + n] == raw[b + n] {
        n += 1;
    }
    n
}

/// Miglior candidato per la posizione `i`: (lunghezza, distanza), (0, 0) se nessuno.
fn find(raw: &[u8], table: &[u32], i: usize) -> (usize, usize) {
    if i + MIN_MATCH > raw.len() {
        return (0, 0);
    }
    let cand = table[hash4(load32(raw, i))] as usize;
    if cand == 0 {
        return (0, 0);
    }
    let p = cand - 1;
    if p >= i || i - p > WINDOW {
        return (0, 0);
    }
    if load32(raw, p) != load32(raw, i) {
        return (0, 0);
    }
    (match_len(raw, p, i), i - p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xorshift(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    fn random_bytes(n: usize, seed: u64) -> Vec<u8> {
        let mut s = seed;
        (0..n).map(|_| xorshift(&mut s) as u8).collect()
    }

    fn log_lines(n: usize) -> Vec<u8> {
        let mut s = String::new();
        for k in 0..n {
            s.push_str(&format!(
                "2026-12-04 INFO worker={} request id={} status=ok bytes={}\n",
                k % 7,
                100000 + k * 37,
                k * 13 % 4096
            ));
        }
        s.into_bytes()
    }

    /// Scrive il corpo e verifica il round-trip. `None` se non ci sono match.
    fn roundtrip(raw: &[u8]) -> Option<Vec<u8>> {
        let body = put_body(raw)?;
        let mut r = Reader::new(&body);
        let out = read_body(&mut r, raw.len()).unwrap();
        assert_eq!(out, raw);
        assert_eq!(r.remaining(), 0);
        Some(body)
    }

    /// Un corpo corrotto deve dare Err oppure esattamente `len` byte.
    fn check_corrupted(body: &[u8], len: usize) {
        let mut r = Reader::new(body);
        if let Ok(out) = read_body(&mut r, len) {
            assert_eq!(out.len(), len);
        }
    }

    #[test]
    fn repeated_log_lines_roundtrip_and_shrink() {
        let raw = log_lines(500);
        let body = roundtrip(&raw).expect("match attesi");
        assert!(body.len() < raw.len());
    }

    #[test]
    fn overlapping_copy_roundtrip() {
        let raw = b"abc".repeat(1000);
        let body = roundtrip(&raw).expect("match attesi");
        assert!(body.len() < 100);
    }

    #[test]
    fn random_bytes_roundtrip_or_none() {
        let raw = random_bytes(100_000, 1);
        let _ = roundtrip(&raw);
    }

    #[test]
    fn all_zero_roundtrip() {
        let raw = vec![0u8; 10_000];
        let body = roundtrip(&raw).expect("match attesi");
        assert!(body.len() < 100);
    }

    #[test]
    fn matches_beyond_window_are_ignored_but_roundtrip() {
        let pattern = random_bytes(64, 7);
        let mut raw = pattern.clone();
        raw.extend(random_bytes(70_000, 99));
        raw.extend_from_slice(&pattern);
        let _ = roundtrip(&raw);
    }

    #[test]
    fn corrupted_bodies_never_panic() {
        let raw = log_lines(60);
        let body = put_body(&raw).expect("match attesi");
        for k in 0..body.len() {
            let mut bad = body.clone();
            bad[k] ^= 0xFF;
            check_corrupted(&bad, raw.len());
            check_corrupted(&bad, raw.len() / 2);
            check_corrupted(&bad, raw.len() * 2);
        }
        for cut in 0..body.len() {
            check_corrupted(&body[..cut], raw.len());
        }
    }
}
