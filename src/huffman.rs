//! Canonical Huffman for a byte stream (SPEC §7.1, modes 0/1/2).
use crate::value::Error;
use crate::wire::{put_varint, varint_len, Reader};

/// Maximum code length, in bits.
pub const MAX_CODE_LEN: u8 = 12;

/// Maximum sum of the original stream lengths in a block (SPEC §7.1).
pub const MAX_STREAM_LEN: usize = 1 << 28;

/// Writes a stream using the shortest of modes 0–3.
/// `lz` is the block's match finder: it receives every stream, which becomes history for later ones.
pub fn put_stream(out: &mut Vec<u8>, raw: &[u8], lz: &mut crate::lz::LzEncoder) {
    let plan = plan_basic(raw);
    // the LZ body is written only if it beats modes 0–2
    if lz.put_body_within(out, raw, plan.total) {
        return;
    }
    write_basic(out, raw, &plan);
}

/// Four-table u32 histogram (streams are under 2^28 bytes); short streams skip the tables,
/// whose setup and merge would cost more than the count.
fn histogram(raw: &[u8]) -> [u64; 256] {
    if raw.len() < 1024 {
        let mut f = [0u64; 256];
        for &b in raw {
            f[b as usize] += 1;
        }
        return f;
    }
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

/// Mode chosen for a stream and the exact byte count `put_basic` would write.
pub(crate) struct Plan {
    /// total bytes put_basic writes
    pub(crate) total: usize,
    /// 0 empty/raw, 1 huffman, 2 constant
    mode: u8,
    lens: [u8; 256],
    nsym: usize,
    nb: usize,
    /// range table `(lo, hi)` instead of pairs
    range: Option<(u8, u8)>,
}

pub(crate) fn plan_basic(raw: &[u8]) -> Plan {
    let v = varint_len(raw.len() as u64);
    let mut p = Plan { total: v + 1, mode: 0, lens: [0; 256], nsym: 0, nb: 0, range: None };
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
    // lower bound of the Huffman body (smallest table, one bit per byte): if raw already
    // matches it, the code lengths are not worth computing
    if (1 + 2 * nsym).min(3 + nsym.div_ceil(2)) + 1 + raw.len().div_ceil(8) >= raw.len() {
        p.total = v + 1 + raw.len();
        return p;
    }
    let lens = code_lengths(&freq);
    let nbits: u64 = (0..256).map(|s| freq[s] * lens[s] as u64).sum();
    let nb = nbits.div_ceil(8) as usize;
    // table: the shorter of pairs and range (one nibble per symbol between `lo` and `hi`)
    let lo = freq.iter().position(|&f| f > 0).unwrap();
    let hi = freq.iter().rposition(|&f| f > 0).unwrap();
    let pairs = varint_len(nsym as u64) + 2 * nsym;
    let range = 3 + (hi - lo + 2) / 2;
    let body = pairs.min(range) + varint_len(nb as u64) + nb;
    if body < raw.len() {
        p.range = (range < pairs).then_some((lo as u8, hi as u8));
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

/// Writes a stream using only modes 0–2 (also used for the LZ mode's sub-streams).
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
    // code << 4 | length in a single word
    let mut tab = [0u32; 256];
    for (&(len, sym), &c) in syms.iter().zip(&codes) {
        tab[sym as usize] = c << 4 | len as u32;
    }
    out.push(1);
    if let Some((lo, hi)) = p.range {
        out.extend_from_slice(&[0, lo, hi]);
        for c in lens[lo as usize..=hi as usize].chunks(2) {
            out.push(c[0] | c.get(1).map_or(0, |&l| l << 4));
        }
    } else {
        put_varint(out, p.nsym as u64);
        for &(len, sym) in &syms {
            out.push(sym);
            out.push(len);
        }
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

/// Reads a stream in any of modes 0–3 and appends it to `hist`, the block history.
/// Returns the stream's range within `hist`.
pub fn read_stream(r: &mut Reader, hist: &mut Vec<u8>) -> Result<std::ops::Range<usize>, Error> {
    let len = read_len(r)?;
    if len > MAX_STREAM_LEN - hist.len().min(MAX_STREAM_LEN) {
        return Err(Error::BadBlock);
    }
    crate::limit::charge(len as u64)?;
    let start = hist.len();
    match r.u8()? {
        3 => crate::lz::read_body(r, len, hist)?,
        m => read_mode(r, m, len, hist)?,
    }
    Ok(start..hist.len())
}

/// Reads a stream in modes 0–2 only.
pub fn read_basic(r: &mut Reader) -> Result<Vec<u8>, Error> {
    read_basic_max(r, MAX_STREAM_LEN)
}

/// Like `read_basic`, rejecting lengths above `max` before allocating.
pub fn read_basic_max(r: &mut Reader, max: usize) -> Result<Vec<u8>, Error> {
    let len = read_len(r)?;
    if len > max {
        return Err(Error::BadBlock);
    }
    crate::limit::charge(len as u64)?;
    let m = r.u8()?;
    let mut out = Vec::new();
    read_mode(r, m, len, &mut out)?;
    Ok(out)
}

fn read_len(r: &mut Reader) -> Result<usize, Error> {
    let len = usize::try_from(r.varint()?).map_err(|_| Error::BadBlock)?;
    if len > MAX_STREAM_LEN {
        return Err(Error::BadBlock);
    }
    Ok(len)
}

/// Appends to `out` the `len` bytes of a body in modes 0–2.
fn read_mode(r: &mut Reader, mode: u8, len: usize, out: &mut Vec<u8>) -> Result<(), Error> {
    match mode {
        0 => out.extend_from_slice(r.take(len)?),
        1 => return read_huffman(r, len, out),
        2 => {
            let b = r.u8()?;
            out.resize(out.len() + len, b);
        }
        _ => return Err(Error::BadBlock),
    }
    Ok(())
}

/// Sum of the lengths declared by the first `n` streams (modes 0–3) in `data`, without decoding them:
/// used to reserve the block history in one go. Does not validate: `None` if the structure is inconsistent.
pub fn total_len(data: &[u8], n: usize) -> Option<usize> {
    fn skip(r: &mut Reader, lz: bool) -> Option<usize> {
        let len = read_len(r).ok()?;
        let n = |r: &mut Reader| usize::try_from(r.varint().ok()?).ok();
        match r.u8().ok()? {
            0 => drop(r.take(len).ok()?),
            1 => {
                let table = match n(r)? {
                    0 => (r.u8().ok()? as usize, r.u8().ok()? as usize),
                    k => (0, k.checked_mul(4)?.checked_sub(2)?),
                };
                r.take((table.1.checked_sub(table.0)? + 2) / 2).ok()?;
                let bits = n(r)?;
                r.take(bits).ok()?;
            }
            2 => drop(r.u8().ok()?),
            3 if lz => {
                r.varint().ok()?;
                for _ in 0..4 {
                    skip(r, false)?;
                }
                let extra = n(r)?;
                r.take(extra).ok()?;
            }
            _ => return None,
        }
        Some(len)
    }
    let mut r = Reader::new(data);
    let mut total = 0usize;
    for _ in 0..n {
        total = total.checked_add(skip(&mut r, true)?)?;
    }
    (total <= MAX_STREAM_LEN).then_some(total)
}

/// Code lengths for the frequencies, capped at `MAX_CODE_LEN`:
/// if the tree is too deep, the frequencies are halved (minimum 1) and it retries.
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

/// Unlimited Huffman lengths (at least two symbols with frequency > 0).
/// Two queues ordered by (weight, id): same extraction sequence as the heap, hence the same tree.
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
    // internal nodes: weight and children (id < 256 is a leaf, otherwise 256 + internal index)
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

/// Canonical codes for already-sorted (length, symbol) pairs.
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

/// Code lengths of a mode 1 body, in the table's two shapes (SPEC §7.1).
fn read_lengths(r: &mut Reader) -> Result<[u8; 256], Error> {
    let mut lens = [0u8; 256];
    let n = r.varint()?;
    if n == 0 {
        // range: one nibble per symbol between `lo` and `hi`, 0 = absent
        let (lo, hi) = (r.u8()? as usize, r.u8()? as usize);
        if lo > hi {
            return Err(Error::BadBlock);
        }
        let nib = r.take((hi - lo + 2) / 2)?;
        for (i, l) in lens[lo..=hi].iter_mut().enumerate() {
            *l = (nib[i / 2] >> (4 * (i & 1))) & 15;
        }
        // endpoints present, padding nibble zero
        let pad = (hi - lo) % 2 == 0 && nib[nib.len() - 1] >> 4 != 0;
        if lens[lo] == 0 || lens[hi] == 0 || pad || lens[lo..=hi].iter().any(|&l| l > MAX_CODE_LEN) {
            return Err(Error::BadBlock);
        }
    } else {
        if n > 256 {
            return Err(Error::BadBlock);
        }
        for _ in 0..n {
            let sym = r.u8()? as usize;
            let l = r.u8()?;
            if l == 0 || l > MAX_CODE_LEN || lens[sym] != 0 {
                return Err(Error::BadBlock);
            }
            lens[sym] = l;
        }
    }
    Ok(lens)
}

/// Mode 1 body: table, bitstream length, bits. Appends `len` bytes to `out`.
fn read_huffman(r: &mut Reader, len: usize, out: &mut Vec<u8>) -> Result<(), Error> {
    let lens = read_lengths(r)?;
    let mut count = [0usize; MAX_CODE_LEN as usize + 1];
    for &l in &lens {
        count[l as usize] += 1;
    }
    let kraft: usize = (1..count.len()).map(|l| count[l] << (MAX_CODE_LEN as usize - l)).sum();
    if kraft > 1 << MAX_CODE_LEN {
        return Err(Error::BadBlock);
    }
    let maxl = (1..count.len()).rev().find(|&l| count[l] > 0).unwrap() as u32;

    // Table indexed by the next `maxl` bits: symbol << 8 | length, 0 = no code.
    // Canonical codes increase by (length, symbol): `at[l]` is the next entry for length `l`.
    let mut at = [0usize; MAX_CODE_LEN as usize + 1];
    for l in 1..maxl as usize {
        at[l + 1] = at[l] + (count[l] << (maxl as usize - l));
    }
    let mut table = [0u16; 1 << MAX_CODE_LEN];
    for (sym, &l) in lens.iter().enumerate() {
        if l > 0 {
            let span = 1usize << (maxl - l as u32);
            table[at[l as usize]..at[l as usize] + span].fill((sym as u16) << 8 | l as u16);
            at[l as usize] += span;
        }
    }

    let n_bytes = usize::try_from(r.varint()?).map_err(|_| Error::BadBlock)?;
    let bits = r.take(n_bytes)?;
    // every symbol takes at least one bit
    if len > n_bytes * 8 {
        return Err(Error::Eof);
    }
    let start = out.len();
    out.resize(start + len, 0);
    // the pair table costs one pass over 2^maxl entries: worth it only on long streams
    let pairs = (len >= 16 << maxl).then(|| pair_table(&table, maxl));
    let res = decode_bits(&table, pairs.as_ref(), maxl, bits, &mut out[start..]);
    if res.is_err() {
        out.truncate(start);
    }
    res
}

/// Pair table: for the next `maxl` bits, the first symbol and, when its code fits in the bits
/// left, the second one. Entry: sym1 | sym2 << 8 | count << 16 | total bits << 24; 0 = no code.
fn pair_table(table: &[u16; 1 << MAX_CODE_LEN], maxl: u32) -> [u32; 1 << MAX_CODE_LEN] {
    let mut pairs = [0u32; 1 << MAX_CODE_LEN];
    let mask = (1usize << maxl) - 1;
    for i in 0..=mask {
        let e1 = table[i] as u32;
        let l1 = e1 & 0xFF;
        if l1 == 0 {
            continue;
        }
        // the bits after the first code, zero-filled: a code no longer than those is fully known
        let e2 = table[(i << l1) & mask] as u32;
        let l2 = e2 & 0xFF;
        pairs[i] = if l2 != 0 && l1 + l2 <= maxl {
            e1 >> 8 | (e2 >> 8) << 8 | 2 << 16 | (l1 + l2) << 24
        } else {
            e1 >> 8 | 1 << 16 | l1 << 24
        };
    }
    pairs
}

/// Fills `dst` with the symbols read from `bits` (most significant bit first).
/// `acc` holds the next bits aligned at the top; `nbits` counts those from bytes already taken from `bits`.
fn decode_bits(
    table: &[u16; 1 << MAX_CODE_LEN],
    pairs: Option<&[u32; 1 << MAX_CODE_LEN]>,
    maxl: u32,
    bits: &[u8],
    dst: &mut [u8],
) -> Result<(), Error> {
    const MASK: usize = (1 << MAX_CODE_LEN) - 1;
    let shift = 64 - maxl;
    let (mut acc, mut nbits, mut pos) = (0u64, 0u32, 0usize);
    let mut i = 0usize;
    // Pair path: four lookups per refill (at most 48 bits), each yielding one or two symbols.
    if let Some(pairs) = pairs {
        while dst.len() - i >= 8 && bits.len() - pos >= 8 {
            let w = u64::from_be_bytes(bits[pos..pos + 8].try_into().unwrap());
            acc |= w >> nbits;
            pos += ((63 - nbits) >> 3) as usize;
            nbits |= 56;
            let mut min = u32::MAX;
            for _ in 0..4 {
                let e = pairs[(acc >> shift) as usize & MASK];
                let l = e >> 24;
                min = min.min(l);
                acc <<= l;
                nbits -= l;
                dst[i] = e as u8;
                dst[i + 1] = (e >> 8) as u8;
                i += (e >> 16 & 3) as usize;
            }
            if min == 0 {
                return Err(Error::BadBlock);
            }
        }
    }
    // Fast path: an 8-byte refill leaves at least 56 bits, and four codes use at most 48.
    while dst.len() - i >= 4 && bits.len() - pos >= 8 {
        let w = u64::from_be_bytes(bits[pos..pos + 8].try_into().unwrap());
        acc |= w >> nbits;
        pos += ((63 - nbits) >> 3) as usize;
        nbits |= 56;
        let mut min = u32::MAX;
        for d in &mut dst[i..i + 4] {
            let e = table[(acc >> shift) as usize & MASK];
            let l = (e & 0xFF) as u32;
            min = min.min(l);
            acc <<= l;
            nbits -= l;
            *d = (e >> 8) as u8;
        }
        if min == 0 {
            return Err(Error::BadBlock);
        }
        i += 4;
    }
    // Tail: one byte at a time, with end-of-data checks.
    for d in &mut dst[i..] {
        while nbits <= 56 && pos < bits.len() {
            acc |= (bits[pos] as u64) << (56 - nbits);
            nbits += 8;
            pos += 1;
        }
        let e = table[(acc >> shift) as usize & MASK];
        let l = (e & 0xFF) as u32;
        if l == 0 {
            return Err(Error::BadBlock);
        }
        if l > nbits {
            return Err(Error::Eof);
        }
        acc <<= l;
        nbits -= l;
        *d = (e >> 8) as u8;
    }
    // the remaining bits must be only the padding of the last byte
    if nbits as usize + 8 * (bits.len() - pos) >= 8 {
        return Err(Error::BadBlock);
    }
    Ok(())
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
        assert_eq!(total_len(&enc, 1), Some(raw.len()));
        enc
    }

    /// Reference decoder for mode 1: one symbol per iteration, 12-bit table.
    fn read_huffman_ref(r: &mut Reader, len: usize) -> Result<Vec<u8>, Error> {
        let n = r.varint()?;
        if n > 256 {
            return Err(Error::BadBlock);
        }
        let mut syms: Vec<(u8, u8)> = Vec::new();
        let mut seen = [false; 256];
        let mut kraft: u32 = 0;
        let mut add = |sym: u8, l: u8| {
            if l == 0 || l > MAX_CODE_LEN || seen[sym as usize] {
                return Err(Error::BadBlock);
            }
            seen[sym as usize] = true;
            kraft += 1u32 << (MAX_CODE_LEN - l);
            syms.push((l, sym));
            Ok(())
        };
        if n == 0 {
            // range shape: nibbles expand into pairs
            let (lo, hi) = (r.u8()?, r.u8()?);
            if lo > hi {
                return Err(Error::BadBlock);
            }
            let nib = r.take((hi as usize - lo as usize) / 2 + 1)?;
            let all: Vec<u8> = nib.iter().flat_map(|&b| [b & 15, b >> 4]).collect();
            let span = hi as usize - lo as usize + 1;
            if all[0] == 0 || all[span - 1] == 0 || all[span..].iter().any(|&l| l != 0) {
                return Err(Error::BadBlock);
            }
            for (sym, &l) in (lo..=hi).zip(&all) {
                if l != 0 {
                    add(sym, l)?;
                }
            }
        } else {
            for _ in 0..n {
                let (sym, l) = (r.u8()?, r.u8()?);
                add(sym, l)?;
            }
        }
        if kraft > 1u32 << MAX_CODE_LEN {
            return Err(Error::BadBlock);
        }
        syms.sort_unstable();
        let mut table = vec![(0u8, 0u8); 1usize << MAX_CODE_LEN];
        for (&(l, sym), &c) in syms.iter().zip(&canonical_codes(&syms)) {
            let shift = MAX_CODE_LEN - l;
            table[(c as usize) << shift..((c as usize) + 1) << shift].fill((sym, l));
        }
        let n_bytes = usize::try_from(r.varint()?).map_err(|_| Error::BadBlock)?;
        let bits = r.take(n_bytes)?;
        if len > n_bytes * 8 {
            return Err(Error::Eof);
        }
        let mut out = Vec::new();
        let (mut acc, mut nbits, mut pos) = (0u64, 0u32, 0usize);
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
        if nbits as usize + 8 * (bits.len() - pos) >= 8 {
            return Err(Error::BadBlock);
        }
        Ok(out)
    }

    /// Same outcome as the reference (bytes, error, bytes consumed) on valid and corrupted bodies.
    #[test]
    fn huffman_decoder_equals_reference() {
        let mut st = 0x1234_5678_9ABC_DEF1u64;
        let (mut ok, mut bad) = (0, 0);
        for round in 0..4000 {
            let n = 2 + (xorshift(&mut st) % if round % 8 == 0 { 3000 } else { 60 }) as usize;
            let spread = [2u64, 3, 7, 40, 256][(xorshift(&mut st) % 5) as usize];
            let raw: Vec<u8> = (0..n)
                .map(|_| {
                    let x = xorshift(&mut st);
                    if x & 7 != 0 { ((x >> 8) % spread.min(4)) as u8 } else { ((x >> 8) % spread) as u8 }
                })
                .collect();
            let mut enc = Vec::new();
            put_basic(&mut enc, &raw);
            let head = varint_len(raw.len() as u64);
            if enc[head] != 1 {
                continue;
            }
            let mut body = enc[head + 1..].to_vec();
            let mut len = raw.len();
            // one round in four stays valid; the others alter bytes, tail or length
            match round % 4 {
                0 => {}
                1 => {
                    for _ in 0..1 + xorshift(&mut st) % 3 {
                        let i = (xorshift(&mut st) % body.len() as u64) as usize;
                        body[i] ^= 1 << (xorshift(&mut st) % 8);
                    }
                }
                2 => body.truncate((xorshift(&mut st) % body.len() as u64) as usize),
                _ => len = (len as u64 + xorshift(&mut st) % 20).saturating_sub(10) as usize,
            }
            let mut ra = Reader::new(&body);
            let want = read_huffman_ref(&mut ra, len);
            let mut rb = Reader::new(&body);
            let mut out = vec![0xAA; 3];
            let got = read_huffman(&mut rb, len, &mut out).map(|()| out[3..].to_vec());
            assert_eq!(got, want, "round {round}");
            assert_eq!(&out[..3], [0xAA; 3]);
            if want.is_ok() {
                assert_eq!(ra.remaining(), rb.remaining());
                ok += 1;
            } else {
                assert_eq!(out.len(), 3, "on error `out` is left unchanged");
                bad += 1;
            }
        }
        assert!(ok > 500 && bad > 500, "{ok} valid, {bad} rejected");
    }


    use std::cmp::Reverse; use std::collections::BinaryHeap;
/// Unlimited Huffman lengths (at least two symbols with frequency > 0).
fn huffman_lengths_ref(freq: &[u64; 256]) -> [u8; 256] {
    // nodes 0..256 are the leaves (index = symbol), then the internal nodes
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

    /// The table uses the shortest shape, and a malformed range table is rejected.
    #[test]
    fn table_forms() {
        // close symbols: range (0, lo, hi, nibbles); distant symbols: pairs
        let basic = |raw: &[u8]| {
            let mut enc = Vec::new();
            put_basic(&mut enc, raw);
            assert_eq!(read_basic(&mut Reader::new(&enc)).ok().as_deref(), Some(raw));
            assert_eq!(total_len(&enc, 1), Some(raw.len()));
            enc
        };
        let near: Vec<u8> = (0..400).map(|i| b"aaaabbcd"[i % 8]).collect();
        assert_eq!(&basic(&near)[2..8], [1, 0, b'a', b'd', 0x21, 0x33]);
        let far: Vec<u8> = (0..400).map(|i| [0u8, 0, 0, 255][i % 4]).collect();
        assert_eq!(&basic(&far)[2..8], [1, 2, 0, 1, 255, 1]);

        let lens = |t: &[u8]| read_lengths(&mut Reader::new(t)).map(|l| l[b'a' as usize..=b'd' as usize].to_vec());
        assert_eq!(lens(&[0, b'a', b'd', 0x21, 0x33]), Ok(vec![1, 2, 3, 3]));
        assert_eq!(lens(&[0, b'a', b'c', 0x21, 0x02]), Ok(vec![1, 2, 2, 0]));
        assert_eq!(lens(&[0, b'd', b'a', 0x21, 0x33]), Err(Error::BadBlock), "lo > hi");
        assert_eq!(lens(&[0, b'a', b'd', 0x20, 0x33]), Err(Error::BadBlock), "low endpoint absent");
        assert_eq!(lens(&[0, b'a', b'd', 0x21, 0x03]), Err(Error::BadBlock), "high endpoint absent");
        assert_eq!(lens(&[0, b'a', b'c', 0x21, 0x32]), Err(Error::BadBlock), "non-zero padding");
        assert_eq!(lens(&[0, b'a', b'd', 0xD1, 0x33]), Err(Error::BadBlock), "length above 12");
        assert_eq!(lens(&[0, b'a', b'd', 0x21]), Err(Error::Eof));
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
