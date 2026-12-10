//! LZ mode of a stream (SPEC §7.1, mode 3): match finder with block-wide shared history.
use crate::huffman::{put_basic, read_basic_max};
#[cfg(test)]
use crate::huffman::read_basic;
use crate::value::Error;
use crate::wire::{put_varint, varint_len, Reader};

/// Minimum match length, in bytes.
pub const MIN_MATCH: usize = 4;
/// Repeated distances at the start of each stream in LZ mode.
/// Length beyond which a match is good enough: the search stops.
const NICE: usize = 64;
/// Positions without a match before the step starts to accelerate (as in LZ4): 2^SKIP_SHIFT.
const SKIP_SHIFT: u32 = 5;
/// The same on blocks below `SLOW_SKIP_BELOW` bytes, where a full search costs little.
const SKIP_SHIFT_SMALL: u32 = 8;
const SLOW_SKIP_BELOW: usize = 16 << 10;

pub const REP_INIT: [usize; 3] = [1, 4, 8];

/// Row index bits, minimum and maximum: chosen according to the block's byte count.
/// A small minimum keeps tiny blocks (single messages, legends) from clearing a large table.
const MIN_ROW_BITS: u32 = 6;
const MAX_ROW_BITS: u32 = 18;
/// Block bytes below which the table is dense (see `LzEncoder::with_size`).
const DENSE_BELOW: usize = 4 << 20;
/// Positions per row (power of 2): the most recent ones with the same row hash.
const ROW_LEN: usize = 16;
/// Candidates with a matching tag checked per position, at most.
const MAX_CHAIN: usize = 8;
/// Bytes used by the chain hash: longer = shorter, more relevant chains.
const HASH_LEN: usize = 6;
/// Maximum match distance, in bytes.
pub(crate) const MAX_DIST: usize = 1 << 24;
/// Positions indexed inside a match, at most.
const MAX_INSERT: usize = 64;

/// A parsed stream: number of sequences, the 4 sub-streams, extra bits.
type Parsed = (u64, [Vec<u8>; 4], Vec<u8>);

/// Size of the mode 3 body of a parsed stream, without its length and mode byte.
fn body_size(p: &Parsed) -> usize {
    varint_len(p.0) + p.1.iter().map(|s| crate::huffman::plan_basic(s).total).sum::<usize>() + varint_len(p.2.len() as u64) + p.2.len()
}

/// Spare bytes `read_body` needs past a stream's end: its copies go 16 bytes at a time.
pub const SLACK: usize = 16;

/// Candidate match: length, code C and score (length − length of C's varint).
#[derive(Clone, Copy)]
struct Cand {
    len: usize,
    code: u64,
    score: isize,
}

/// Match finder for a block: indexes the bytes of all streams received so far,
/// which serve as history for the following streams.
pub struct LzEncoder {
    /// All raw bytes received in the block: history ++ current stream.
    buf: Vec<u8>,
    /// Rows of `ROW_LEN` positions (pos + 1, 0 = empty), contiguous in memory as in zstd.
    rows: Vec<[u32; ROW_LEN]>,
    /// 8-bit hash tag for each slot: discards candidates without reading `buf`.
    tags: Vec<[u8; ROW_LEN]>,
    /// Next slot to write in each row (circular buffer).
    next: Vec<u8>,
    /// Row index bits of this encoder.
    row_bits: u32,
    /// Skip acceleration of this encoder (see `SKIP_SHIFT`).
    skip_shift: u32,
    /// Optimal parser, when enabled: each stream takes the smaller of its parse and the greedy one.
    opt: Option<crate::lz_opt::OptFinder>,
}

impl LzEncoder {
    pub fn new() -> Self {
        Self::with_size(0)
    }

    /// Encoder for a block of about `total` bytes. Below `DENSE_BELOW`, one slot every 2 bytes;
    /// above, one every 8: smaller tables stay in cache, and on large blocks the loss is nil.
    pub fn with_size(total: usize) -> Self {
        Self::with_size_opt(total, false)
    }

    /// As `with_size`, with the optimal parser when `optimal` (slower, same format).
    pub fn with_size_opt(total: usize, optimal: bool) -> Self {
        let per_slot = if total < DENSE_BELOW { 2 } else { 8 };
        let want = (total / (per_slot * ROW_LEN)).max(1).next_power_of_two().trailing_zeros();
        let row_bits = want.clamp(MIN_ROW_BITS, MAX_ROW_BITS);
        LzEncoder {
            buf: Vec::with_capacity(total),
            rows: vec![[0u32; ROW_LEN]; 1 << row_bits],
            tags: vec![[0u8; ROW_LEN]; 1 << row_bits],
            next: vec![0u8; 1 << row_bits],
            row_bits,
            skip_shift: if total < SLOW_SKIP_BELOW { SKIP_SHIFT_SMALL } else { SKIP_SHIFT },
            opt: optimal.then(|| crate::lz_opt::OptFinder::new(total)),
        }
    }

    /// Mode 3 body for `raw` (without length or mode byte), which may copy from the history,
    /// or `None` if it finds no useful matches. Either way it appends `raw` to the history.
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

    /// Writes the whole stream in mode 3 (length, mode byte, body) to `out` if it takes fewer
    /// than `limit` bytes and returns `true`; otherwise writes nothing. Either way `raw` enters the history.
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

    /// Parses `raw` into sequences: (number of sequences, the 4 sub-streams, extra bits).
    fn parse(&mut self, raw: &[u8]) -> Option<Parsed> {
        let start = self.buf.len();
        self.buf.extend_from_slice(raw);
        let end = self.buf.len();
        let greedy = self.parse_greedy(start, end);
        let Some(opt) = self.opt.as_mut() else { return greedy };
        if raw.len() < 8 {
            opt.index(&self.buf, start, end);
            return greedy;
        }
        let seqs = opt.parse(&self.buf, start, end);
        if seqs.is_empty() {
            return greedy;
        }
        let optimal = {
            let (mut lits, mut lit_lens, mut match_lens, mut codes) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let mut extra = BitWriter::default();
            let mut pos = start;
            for s in &seqs {
                lits.extend_from_slice(&self.buf[pos..pos + s.lit_len]);
                put_code(&mut lit_lens, &mut extra, s.lit_len as u64);
                put_code(&mut match_lens, &mut extra, (s.match_len - MIN_MATCH) as u64);
                put_code(&mut codes, &mut extra, s.code);
                pos += s.lit_len + s.match_len;
            }
            assert!(pos <= end, "lz_opt: sequences past the end of the stream");
            lits.extend_from_slice(&self.buf[pos..end]);
            (seqs.len() as u64, [lits, lit_lens, match_lens, codes], extra.finish())
        };
        // the optimal parse prices with estimates and keeps one state per position: a new
        // distance that pays off only through the repeated distances after it is never taken,
        // and on such streams the greedy parse is smaller
        match greedy {
            Some(g) if body_size(&g) <= body_size(&optimal) => Some(g),
            _ => Some(optimal),
        }
    }

    /// Greedy parse of `buf[start..end]` with one-step lazy matching; indexes the positions.
    fn parse_greedy(&mut self, start: usize, end: usize) -> Option<Parsed> {
        if end - start < 8 {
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
        // match already computed for `pos` by the previous lazy step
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
                // data without repetitions: the step grows, as in LZ4
                misses += 1;
                pos = (pos + 1 + (misses >> self.skip_shift)).min(end);
                continue;
            };
            misses = 0;
            // one-step lazy: emit the literal at `pos` if the match at `pos + 1` scores at least 2 points more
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

    /// Best match starting at `pos` and ending within `end`: repeated distances first, then the chain.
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
        // the row's 16 tags compared at once; then from the most recent slot to the oldest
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
                // a better candidate must also match on the byte beyond the current match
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

    /// Inserts position `p` into the chains, if 4 bytes are available.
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

/// Reads a mode 3 body and appends the `len` reconstructed bytes to `hist`.
/// Distances may reach back into `hist` (the block's previous streams).
pub fn read_body(r: &mut Reader, len: usize, hist: &mut Vec<u8>) -> Result<(), Error> {
    let start = hist.len();
    hist.reserve(len + SLACK);
    let res = read_seqs(r, len, hist);
    if res.is_err() {
        hist.truncate(start);
    }
    res
}

fn read_seqs(r: &mut Reader, len: usize, hist: &mut Vec<u8>) -> Result<(), Error> {
    let nseq = r.varint()?;
    // no sub-stream can exceed `len`: each sequence produces at least one byte
    let lits = read_basic_max(r, len)?;
    let lit_lens = read_basic_max(r, len)?;
    let match_lens = read_basic_max(r, len)?;
    let codes = read_basic_max(r, len)?;
    let n_extra = usize::try_from(r.varint()?).map_err(|_| Error::BadBlock)?;
    let mut bits = BitReader { buf: r.take(n_extra)?, pos: 0 };
    let (mut lr, mut mr, mut cr) = (codes_of(&lit_lens), codes_of(&match_lens), codes_of(&codes));
    let mut rep = REP_INIT;
    let start = hist.len();
    // Literals and matches are written through a raw pointer, 16 bytes at a time: a copy may
    // overshoot the bytes it owes by up to 15, hence the slack.
    assert!(hist.capacity() - start >= len + SLACK);
    let base = hist.as_mut_ptr();
    let (mut out, mut lit_pos) = (start, 0);
    for _ in 0..nseq {
        let lit_n = to_usize(read_code(&mut lr, &mut bits)?)?;
        let match_n = to_usize(read_code(&mut mr, &mut bits)?)?;
        let code = read_code(&mut cr, &mut bits)?;
        let m_len = match_n.checked_add(MIN_MATCH).ok_or(Error::BadBlock)?;
        let produced = out - start;
        if lit_n > lits.len() - lit_pos || lit_n > len - produced || m_len > len - produced - lit_n {
            return Err(Error::BadBlock);
        }
        // SAFETY: `lits` has `lit_n` bytes at `lit_pos` (checked above), and 16 when the short
        // form is taken. The write ends at most at out + 16 ≤ start + len + SLACK ≤ capacity.
        // `lits` is its own allocation: no overlap with `hist`.
        unsafe {
            let n = if lit_n <= 16 && lits.len() - lit_pos >= 16 { 16 } else { lit_n };
            std::ptr::copy_nonoverlapping(lits.as_ptr().add(lit_pos), base.add(out), n);
        }
        lit_pos += lit_n;
        out += lit_n;
        let d = rep_update(&mut rep, code);
        if d == 0 || d > out {
            return Err(Error::BadBlock);
        }
        let from = out - d;
        // SAFETY: out + m_len ≤ start + len, so the last block ends before start + len + SLACK.
        // With d ≥ 16 a block reads only bytes below `out + i`, all written already, and does not
        // overlap its destination; shorter distances are copied one byte at a time, in order.
        unsafe {
            if d >= 16 {
                let mut i = 0;
                while i < m_len {
                    std::ptr::copy_nonoverlapping(base.add(from + i), base.add(out + i), 16);
                    i += 16;
                }
            } else {
                for i in 0..m_len {
                    *base.add(out + i) = *base.add(from + i);
                }
            }
        }
        out += m_len;
    }
    // SAFETY: every byte in start..out was written above, and out ≤ start + len ≤ capacity.
    unsafe { hist.set_len(out) };
    if lits.len() - lit_pos != len - (out - start) {
        return Err(Error::BadBlock);
    }
    if lr.next().is_some() || mr.next().is_some() || cr.next().is_some() || !bits.at_end() {
        return Err(Error::BadBlock);
    }
    hist.extend_from_slice(&lits[lit_pos..]);
    Ok(())
}

/// Value → (code, number of extra bits, extra bits), §7.1 *Codes with extra bits*.
#[inline(always)]
pub(crate) fn code_of(v: u64) -> (u8, u32, u64) {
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

/// Extra bits, least significant first.
#[derive(Default)]
struct BitWriter {
    /// the first `len` bytes are valid; beyond that there is already-allocated space for 8-byte writes
    out: Vec<u8>,
    len: usize,
    acc: u64,
    /// bits in `acc`: fewer than 8 between one `put` and the next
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
        // all of `acc` in one write: whole bytes advance `len`, the partial one stays in `acc`
        self.out[self.len..self.len + 8].copy_from_slice(&self.acc.to_le_bytes());
        let bytes = self.n >> 3;
        self.len += bytes as usize;
        self.acc >>= bytes * 8;
        self.n &= 7;
    }

    /// More than 56 bits do not fit in `acc` together with the rest: two writes.
    #[cold]
    fn put_wide(&mut self, v: u64, n: u32) {
        self.put(v & 0xFFFF_FFFF, 32);
        self.put(v >> 32, n - 32);
    }

    fn finish(mut self) -> Vec<u8> {
        // the last `put` has already written the partial byte too
        self.out.truncate(self.len + (self.n > 0) as usize);
        self.out
    }
}

struct BitReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl BitReader<'_> {
    #[inline]
    fn read(&mut self, n: u32) -> Result<u64, Error> {
        // one unaligned 64-bit load: after the shift at least 57 bits are valid
        let (byte, shift) = (self.pos / 8, self.pos % 8);
        if n <= 56 && byte + 8 <= self.buf.len() {
            let w = u64::from_le_bytes(self.buf[byte..byte + 8].try_into().unwrap());
            self.pos += n as usize;
            return Ok((w >> shift) & ((1u64 << n) - 1));
        }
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

    /// All bytes used, with the last one zero-padded.
    fn at_end(&self) -> bool {
        self.pos.div_ceil(8) == self.buf.len()
            && (self.pos % 8 == 0 || self.buf[self.pos / 8] >> (self.pos % 8) == 0)
    }
}


/// Updates the repeated distances with code `code` (SPEC §7.1) and returns the distance used.
pub(crate) fn rep_update(rep: &mut [usize; 3], code: u64) -> usize {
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

/// Records the candidate if it is valid (len ≥ MIN_MATCH) and improves the score.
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

/// Hash of `HASH_LEN` bytes starting at `p`: row index (`row_bits` high bits) and tag (next 8 bits).
#[inline(always)]
fn hash(buf: &[u8], p: usize, row_bits: u32) -> (usize, u8) {
    // HASH_LEN bytes read as u64 (the rest zeroed), multiplication and high bits
    let mut b = [0u8; 8];
    b[..HASH_LEN].copy_from_slice(&buf[p..p + HASH_LEN]);
    let h = u64::from_le_bytes(b).wrapping_mul(0x9E37_79B1_85EB_CA87);
    ((h >> (64 - row_bits)) as usize, (h >> (56 - row_bits)) as u8)
}

/// Length of the match between `c` and `pos`, not exceeding `end`. Compares 8 bytes at a time.
/// Bit `j` set if `tags[j] == tag`: 16 bytes compared together (SWAR on u128, exact).
#[inline]
fn tag_mask(tags: &[u8; ROW_LEN], tag: u8) -> u16 {
    const LO7: u128 = u128::from_ne_bytes([0x7F; 16]);
    let x = u128::from_le_bytes(*tags) ^ (tag as u128 * u128::from_ne_bytes([1; 16]));
    // zero byte in x ⇔ high bit clear here
    let nz = ((x & LO7) + LO7) | x;
    let z = !nz & !LO7;
    // one bit per byte: the multiplication gathers the 8 bits of each half into a byte
    const GATHER: u64 = 0x0102_0408_1020_4080;
    let z = z >> 7;
    let lo = (z as u64).wrapping_mul(GATHER) >> 56;
    let hi = ((z >> 64) as u64).wrapping_mul(GATHER) >> 56;
    (lo | hi << 8) as u16
}

/// The 4 bytes at `c` and at `pos` are equal (the caller guarantees `pos + 4 ≤ len`).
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

    /// Encodes the streams in order with a single match finder.
    fn encode_all(streams: &[&[u8]]) -> Vec<Option<Vec<u8>>> {
        let mut enc = LzEncoder::new();
        streams.iter().map(|s| enc.put_body(s)).collect()
    }

    /// Decodes the bodies in order with a shared history. A stream without a body is raw.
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

    /// Encodes and decodes, checking that the rebuilt history is identical.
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
        let shared = bodies[1].as_ref().expect("second stream with a match");
        let fresh = LzEncoder::new()
            .put_body(&s2)
            .expect("fresh stream with a match");
        assert!(shared.len() * 2 < fresh.len());
    }

    #[test]
    fn rep_codes_are_used_and_roundtrip() {
        let data = b"abcdefgh".repeat(50);
        let bodies = roundtrip(&[&data[..]]);
        let body = bodies[0].as_ref().expect("match");
        let mut r = Reader::new(body);
        let nseq = r.varint().ok().expect("number of sequences");
        for _ in 0..3 {
            read_basic(&mut r).ok().expect("sub-stream");
        }
        let codes = read_basic(&mut r).ok().expect("distances");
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
        // code 136 or above: rejected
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
        // the chain hash uses HASH_LEN bytes: the short stream must have at least that many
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
        let body = bodies[1].clone().expect("body");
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
