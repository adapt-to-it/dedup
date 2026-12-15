//! Optimal (price-based) parsing for the LZ mode of a stream (SPEC §7.1, mode 3). Encoder only:
//! it produces the same sequences as the greedy parser in `lz.rs`, so the format does not change.
use crate::lz::{code_of, rep_update, MAX_DIST, MIN_MATCH, REP_INIT};

/// One LZ sequence: `lit_len` literals, then a match of `match_len` bytes (at least
/// `lz::MIN_MATCH`) with code `code`: 0–2 a repeated distance, otherwise distance + 2,
/// as `lz::rep_update` reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seq {
    pub lit_len: usize,
    pub match_len: usize,
    pub code: u64,
}

/// Longest match searched and coded.
const MAX_LEN: usize = SEGMENT;
/// Tree nodes visited per position.
const DEPTH: usize = 24;
/// Candidates kept per position, of strictly increasing length.
const MAX_CANDS: usize = 8;
/// A match of this length or more is taken as is: the positions it covers are not searched.
const NICE: usize = 256;
/// Bytes per optimal segment: a match never crosses its end.
const SEGMENT: usize = 1 << 16;
/// Symbols of the code alphabet: `code_of` gives at most 135.
const CODES: usize = 136;
/// Hash table bits, minimum and maximum.
const MIN_BITS: u32 = 12;
const MAX_BITS: u32 = 22;
/// Price bounds of a symbol, in bits: Huffman codes are 1 to 12 bits long.
const MIN_PRICE: f32 = 1.0;
const MAX_PRICE: f32 = 12.0;

/// Match finder and price model of the optimal parser, shared by all streams of a block:
/// the positions of earlier streams stay indexed and serve as history.
pub struct OptFinder {
    /// Root position + 1 of the binary tree of each hash of `MIN_MATCH` bytes (0 = none).
    head: Vec<u32>,
    /// Children of each position, by position: the left one (`2 * p`) holds the suffixes
    /// smaller than the one at `p`, the right one (`2 * p + 1`) the larger ones. Each is a
    /// position + 1, 0 = none.
    tree: Vec<u32>,
    /// Bits of the hash: `head` has `1 << bits` entries.
    bits: u32,
}

/// Literal run and repeated distances at a position: the state a sequence starts from.
#[derive(Clone, Copy)]
struct State {
    lit_run: usize,
    rep: [usize; 3],
}

/// Best path to a position: its cost in bits, the match that ends there (`len` 0 = literal),
/// and the state after it.
#[derive(Clone, Copy)]
struct Node {
    cost: f32,
    len: usize,
    code: u64,
    state: State,
}

/// Symbol counts of the four tables, per stream.
#[derive(Clone)]
struct Model {
    lit: Vec<u64>,
    ll: Vec<u64>,
    ml: Vec<u64>,
    mc: Vec<u64>,
}

impl Model {
    /// Literal counts start from the histogram of `stream`; the code tables start flat.
    fn new(stream: &[u8]) -> Self {
        let mut lit = vec![0u64; 256];
        for &b in stream {
            lit[b as usize] += 1;
        }
        Model { lit, ll: vec![0; CODES], ml: vec![0; CODES], mc: vec![0; CODES] }
    }
}

/// Price in bits of each symbol: −log2 of its frequency, every count smoothed by 1, and
/// clamped to `MIN_PRICE..=MAX_PRICE`.
fn prices(counts: &[u64]) -> Vec<f32> {
    let total = counts.iter().sum::<u64>() + counts.len() as u64;
    counts
        .iter()
        .map(|&c| ((total as f64 / (c + 1) as f64).log2() as f32).clamp(MIN_PRICE, MAX_PRICE))
        .collect()
}

/// Adds the symbols of a path to `model`: its literal bytes and its sequences.
fn count(model: &mut Model, seqs: &[Seq], lits: &[u8]) {
    for &b in lits {
        model.lit[b as usize] += 1;
    }
    for s in seqs {
        model.ll[code_of(s.lit_len as u64).0 as usize] += 1;
        model.ml[code_of((s.match_len - MIN_MATCH) as u64).0 as usize] += 1;
        model.mc[code_of(s.code).0 as usize] += 1;
    }
}

impl OptFinder {
    /// Finder for a block of about `total` bytes.
    pub fn new(total: usize) -> Self {
        let bits = (usize::BITS - total.leading_zeros()).clamp(MIN_BITS, MAX_BITS);
        OptFinder { head: vec![0; 1 << bits], tree: vec![0; 2 * total], bits }
    }

    /// Indexes positions `start..end` of `buf` without parsing them (a stream too short to parse).
    pub fn index(&mut self, buf: &[u8], start: usize, end: usize) {
        self.grow(end);
        let mut out = Vec::with_capacity(MAX_CANDS);
        for p in start..end {
            self.find(buf, p, buf.len().saturating_sub(p).min(MAX_LEN), &mut out);
        }
    }

    /// Parses `buf[start..end]` into sequences, `buf[..start]` being history (earlier streams of
    /// the block, already indexed). The bytes after the last sequence are trailing literals.
    /// Indexes `start..end`. Returns an empty Vec when no match is worth taking.
    pub fn parse(&mut self, buf: &[u8], start: usize, end: usize) -> Vec<Seq> {
        self.grow(end);
        let mut model = Model::new(&buf[start..end]);
        let mut seqs = Vec::new();
        let mut state = State { lit_run: 0, rep: REP_INIT };
        let mut seg = start;
        while seg < end {
            let seg_end = (seg + SEGMENT).min(end);
            state = self.parse_segment(buf, seg, seg_end, &mut model, state, &mut seqs);
            seg = seg_end;
        }
        seqs
    }

    /// Optimal path through `buf[seg..seg_end]`, starting from `state` (left by the previous
    /// segment). Parses the segment twice: the first pass prices with the current model, the
    /// second with the model plus the symbols of the first pass. Appends the sequences of the
    /// second pass to `seqs`, adds its symbols to `model`, and returns the state it ends in.
    fn parse_segment(
        &mut self,
        buf: &[u8],
        seg: usize,
        seg_end: usize,
        model: &mut Model,
        state: State,
        seqs: &mut Vec<Seq>,
    ) -> State {
        let (all, offs) = self.matches(buf, seg, seg_end);
        let (first, first_lits, _) = dp(buf, seg, seg_end, model, state, &all, &offs);
        let mut trial = model.clone();
        count(&mut trial, &first, &first_lits);
        let (path, lits, end) = dp(buf, seg, seg_end, &trial, state, &all, &offs);
        count(model, &path, &lits);
        seqs.extend(path);
        end
    }

    /// Candidates of each position of `buf[seg..seg_end]`, found in the trees, which then
    /// index the positions. The lists do not depend on the prices. Returns them flat: the
    /// candidates of position `seg + i` are `all[offs[i]..offs[i + 1]]`. A position covered by
    /// a long match (at least `NICE`) gets no candidates and is only indexed.
    fn matches(&mut self, buf: &[u8], seg: usize, seg_end: usize) -> (Vec<(usize, usize)>, Vec<usize>) {
        let mut all = Vec::new();
        let mut offs = Vec::with_capacity(seg_end - seg + 1);
        offs.push(0);
        let mut found = Vec::with_capacity(MAX_CANDS);
        let mut p = seg;
        while p < seg_end {
            let max = (seg_end - p).min(MAX_LEN);
            self.find(buf, p, max, &mut found);
            all.extend_from_slice(&found);
            offs.push(all.len());
            // candidates have strictly increasing lengths: the last one is the longest
            let longest = found.last().map_or(0, |&(_, len)| len);
            if longest >= NICE {
                for q in p + 1..p + longest {
                    self.find(buf, q, (seg_end - q).min(NICE), &mut found);
                    offs.push(all.len());
                }
                p += longest;
            } else {
                p += 1;
            }
        }
        (all, offs)
    }

    /// Candidates at `p`, as (distance, length) with strictly increasing lengths, each at most
    /// `max` bytes. Then links `p` into the tree of its hash as the new root. The walk, as in
    /// LZMA's binary tree finder, visits at most `DEPTH` nodes and stops at a distance above
    /// `MAX_DIST`, or at a match of `max` bytes, where `p` takes over the children of the matched
    /// node. Requires `max <= buf.len() - p`.
    fn find(&mut self, buf: &[u8], p: usize, max: usize, out: &mut Vec<(usize, usize)>) {
        out.clear();
        if p + MIN_MATCH > buf.len() {
            return;
        }
        let mut cur = self.head[hash(buf, p, self.bits)] as usize;
        self.head[hash(buf, p, self.bits)] = p as u32 + 1;
        // the slots that receive the links to the nodes smaller (`lo`) and larger (`hi`) than `p`
        let (mut lo, mut hi) = (2 * p, 2 * p + 1);
        // common prefix of `p` with the smaller and the larger bound of the subtree
        let (mut len_lo, mut len_hi) = (0, 0);
        let mut best = MIN_MATCH - 1;
        for _ in 0..DEPTH {
            if cur == 0 {
                break;
            }
            let c = cur - 1;
            let d = p - c;
            if d > MAX_DIST {
                break;
            }
            // the walk skips the bytes the bounds share; this length is an upper bound of the
            // true one, as the tree order may not hold after a take-over at a truncated `max`
            let start = len_lo.min(len_hi);
            let len = start + common(buf, c + start, p + start, max - start);
            if len > best {
                // only a candidate about to be emitted is verified from 0
                let verified = common(buf, c, p, max);
                if verified > best {
                    best = verified;
                    if out.len() < MAX_CANDS {
                        out.push((d, verified));
                    } else {
                        // full: the newest is longer than all, so it replaces the last
                        *out.last_mut().unwrap() = (d, verified);
                    }
                }
            }
            if len == max {
                // `p` takes over the children of `c`
                self.tree[lo] = self.tree[2 * c];
                self.tree[hi] = self.tree[2 * c + 1];
                return;
            }
            if buf[c + len] < buf[p + len] {
                self.tree[lo] = cur as u32;
                lo = 2 * c + 1;
                len_lo = len;
                cur = self.tree[2 * c + 1] as usize;
            } else {
                self.tree[hi] = cur as u32;
                hi = 2 * c;
                len_hi = len;
                cur = self.tree[2 * c] as usize;
            }
        }
        self.tree[lo] = 0;
        self.tree[hi] = 0;
    }

    /// Makes room in `tree` for positions below `end`.
    fn grow(&mut self, end: usize) {
        if self.tree.len() < 2 * end {
            self.tree.resize(2 * end, 0);
        }
    }
}

/// Forward DP over `buf[seg..seg_end]` from `state`, with the prices of `model` and the
/// candidates `all[offs[i]..offs[i + 1]]` of each position `seg + i`. Returns the sequences of
/// the best path, its literal bytes, and the state it ends in.
fn dp(
    buf: &[u8],
    seg: usize,
    seg_end: usize,
    model: &Model,
    state: State,
    all: &[(usize, usize)],
    offs: &[usize],
) -> (Vec<Seq>, Vec<u8>, State) {
    let n = seg_end - seg;
    let (lit, ll, ml, mc) = (prices(&model.lit), prices(&model.ll), prices(&model.ml), prices(&model.mc));
    let mut nodes = vec![Node { cost: f32::INFINITY, len: 0, code: 0, state }; n + 1];
    nodes[0].cost = 0.0;
    // (code, shortest length, longest length)
    let mut cands: Vec<(u64, usize, usize)> = Vec::with_capacity(MAX_CANDS + 3);
    // positions inside a match of at least `NICE` bytes taken at once: not expanded
    let mut skip_to = 0;
    for i in 0..n {
        if i < skip_to {
            continue;
        }
        let p = seg + i;
        let node = nodes[i];
        let max = (seg_end - p).min(MAX_LEN);
        // candidates: the repeated distances, then the chain ones not already repeated
        cands.clear();
        for (k, &d) in node.state.rep.iter().enumerate() {
            if d > p {
                continue;
            }
            let len = common(buf, p - d, p, max);
            if len >= MIN_MATCH {
                cands.push((k as u64, MIN_MATCH, len));
            }
        }
        // a chain candidate starts after the length of the previous candidate of the chain
        let mut prev = MIN_MATCH - 1;
        for &(d, len) in &all[offs[i]..offs[i + 1]] {
            if !node.state.rep.contains(&d) {
                cands.push((d as u64 + 2, prev + 1, len));
            }
            prev = len;
        }

        let ll_code = code_of(node.state.lit_run as u64);
        let ll_base = ll[ll_code.0 as usize] + ll_code.1 as f32;
        // a match of at least `NICE` bytes is taken as it is, as zstd does past its sufficient
        // length: the longest, a repeated distance first on equal length
        if let Some((code, _, len)) = long_match(&cands) {
            let mut rep = node.state.rep;
            rep_update(&mut rep, code);
            let c_code = code_of(code);
            let m = code_of((len - MIN_MATCH) as u64);
            let cost = node.cost + ll_base + mc[c_code.0 as usize] + c_code.1 as f32 + ml[m.0 as usize] + m.1 as f32;
            relax(&mut nodes, i + len, cost, len, code, State { lit_run: 0, rep });
            skip_to = i + len;
            continue;
        }
        let lit_cost = node.cost + lit[buf[p] as usize];
        let lit_state = State { lit_run: node.state.lit_run + 1, rep: node.state.rep };
        relax(&mut nodes, i + 1, lit_cost, 0, 0, lit_state);
        for &(code, lo, len) in &cands {
            let mut rep = node.state.rep;
            rep_update(&mut rep, code);
            let c_code = code_of(code);
            let base = node.cost + ll_base + mc[c_code.0 as usize] + c_code.1 as f32;
            let st = State { lit_run: 0, rep };
            for l in lo..=len {
                let m = code_of((l - MIN_MATCH) as u64);
                let cost = base + ml[m.0 as usize] + m.1 as f32;
                relax(&mut nodes, i + l, cost, l, code, st);
            }
        }
    }

    // the best path, read back from the segment end
    let mut path = Vec::new();
    let mut lits = Vec::new();
    let mut j = n;
    while j > 0 {
        let node = nodes[j];
        if node.len == 0 {
            lits.push(buf[seg + j - 1]);
            j -= 1;
        } else {
            let i = j - node.len;
            path.push(Seq { lit_len: nodes[i].state.lit_run, match_len: node.len, code: node.code });
            j = i;
        }
    }
    path.reverse();
    (path, lits, nodes[n].state)
}

/// Relaxes node `j` with a path of cost `cost` that ends with the match (`len`, `code`) or
/// with a literal (`len` 0), keeping the cheaper path.
#[inline]
fn relax(nodes: &mut [Node], j: usize, cost: f32, len: usize, code: u64, state: State) {
    if cost < nodes[j].cost {
        nodes[j] = Node { cost, len, code, state };
    }
}

/// Hash of `MIN_MATCH` bytes at `p`, of `bits` bits. Requires `p + MIN_MATCH <= buf.len()`.
#[inline]
fn hash(buf: &[u8], p: usize, bits: u32) -> usize {
    let v = u32::from_le_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
    (v.wrapping_mul(2_654_435_761) >> (32 - bits)) as usize
}

/// Length of the common prefix of `buf[c..]` and `buf[p..]` (`c < p`), at most `max`, which
/// must not exceed `buf.len() - p`. Compares 8 bytes at a time.
#[inline]
/// The longest candidate of at least `NICE` bytes, a repeated distance first on equal length.
fn long_match(cands: &[(u64, usize, usize)]) -> Option<(u64, usize, usize)> {
    cands.iter().copied().filter(|&(_, _, len)| len >= NICE).max_by_key(|&(code, _, len)| (len, std::cmp::Reverse(code)))
}

fn common(buf: &[u8], c: usize, p: usize, max: usize) -> usize {
    let mut n = 0;
    while n + 8 <= max {
        let a = u64::from_le_bytes(buf[c + n..c + n + 8].try_into().unwrap());
        let b = u64::from_le_bytes(buf[p + n..p + n + 8].try_into().unwrap());
        let x = a ^ b;
        if x != 0 {
            return n + (x.trailing_zeros() / 8) as usize;
        }
        n += 8;
    }
    while n < max && buf[c + n] == buf[p + n] {
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use crate::lz::{read_body, LzEncoder};
    use crate::wire::Reader;
    use crate::{decode, encode, EncodeOptions, Value};

    const README: &[u8] = include_bytes!("../README.md");

    /// Encodes the streams in order with the optimal parser.
    fn encode_opt(streams: &[&[u8]]) -> Vec<Option<Vec<u8>>> {
        let total = streams.iter().map(|s| s.len()).sum();
        let mut enc = LzEncoder::with_size_opt(total, true);
        streams.iter().map(|s| enc.put_body(s)).collect()
    }

    /// Encodes the streams, decodes them with a shared history and checks the rebuilt bytes.
    /// A stream without a body is raw.
    fn roundtrip(streams: &[&[u8]]) -> Vec<Option<Vec<u8>>> {
        let bodies = encode_opt(streams);
        let mut hist = Vec::new();
        for (raw, body) in streams.iter().zip(&bodies) {
            match body {
                Some(b) => {
                    let mut r = Reader::new(b);
                    assert!(read_body(&mut r, raw.len(), &mut hist).is_ok());
                    assert_eq!(r.remaining(), 0);
                }
                None => hist.extend_from_slice(raw),
            }
        }
        assert_eq!(hist, streams.concat());
        bodies
    }

    #[test]
    fn english_text_roundtrip() {
        roundtrip(&[README]);
    }

    #[test]
    fn random_bytes_roundtrip() {
        let mut x: u32 = 2_463_534_242;
        let rnd: Vec<u8> = (0..100_000)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x >> 24) as u8
            })
            .collect();
        roundtrip(&[&rnd[..]]);
    }

    #[test]
    fn one_byte_run_roundtrip() {
        let zeros = vec![0u8; 10_000];
        let bodies = roundtrip(&[&zeros[..]]);
        assert!(bodies[0].as_ref().map_or(false, |b| b.len() < 1000));
    }

    #[test]
    fn short_streams_roundtrip() {
        // streams under 8 bytes are only indexed; the second one copies from them
        let s1 = b"abcde".to_vec();
        let s2 = b"abcdeabcdeabcde".to_vec();
        let bodies = roundtrip(&[&s1[..], &s2[..]]);
        assert!(bodies[0].is_none());
        assert!(bodies[1].is_some());
    }

    #[test]
    fn second_stream_copies_first() {
        let s1: Vec<u8> = "https://api.github.com/users/x\n".repeat(10).into_bytes();
        let s2 = s1.clone();
        let bodies = roundtrip(&[&s1[..], &s2[..]]);
        let shared = bodies[1].as_ref().expect("second stream with a match");
        let fresh = LzEncoder::with_size_opt(s2.len(), true)
            .put_body(&s2)
            .expect("fresh stream with a match");
        assert!(shared.len() * 2 < fresh.len());
    }

    #[test]
    fn not_larger_than_greedy_on_readme() {
        let greedy = LzEncoder::with_size(README.len()).put_body(README).expect("greedy body");
        let opt = LzEncoder::with_size_opt(README.len(), true).put_body(README).expect("opt body");
        assert!(opt.len() <= greedy.len(), "opt {} greedy {}", opt.len(), greedy.len());
    }

    /// Records with text built from a small vocabulary, a third of them repeated, as JSON Lines
    /// with free text: long streams across many segments, with matches truncated at segment ends.
    fn records(n: usize) -> Vec<Value> {
        const WORDS: [&str; 24] = [
            "the", "great", "product", "works", "fine", "battery", "after", "two", "weeks", "broke",
            "would", "buy", "again", "quality", "is", "not", "what", "I", "expected", "for", "price",
            "fast", "shipping", "recommend",
        ];
        let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move |m: u64| {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (x >> 33) % m
        };
        let mut pool: Vec<Vec<&str>> = Vec::new();
        (0..n)
            .map(|i| {
                // a third of the texts repeat an earlier one: matches longer than `MAX_LEN`
                let text = if !pool.is_empty() && next(3) == 0 {
                    pool[next(pool.len() as u64) as usize].clone()
                } else {
                    let words = 5 + next(200) as usize;
                    let t: Vec<&str> = (0..words).map(|_| WORDS[next(WORDS.len() as u64) as usize]).collect();
                    if pool.len() < 512 {
                        pool.push(t.clone());
                    }
                    t
                };
                let words = text.len();
                Value::Map(vec![
                    ("rating".into(), Value::Int(1 + next(5) as i64)),
                    ("title".into(), Value::Str(text[..words.min(4)].join(" "))),
                    ("text".into(), Value::Str(text.join(" "))),
                    ("user_id".into(), Value::Str(format!("U{:012X}", next(1 << 40)))),
                    ("timestamp".into(), Value::Int(1_600_000_000_000 + i as i64 * 997)),
                ])
            })
            .collect()
    }

    /// Round trip through `encode` with optimal parsing over several MB: the case where a match
    /// length inferred from the tree bounds, not verified, once produced a wrong stream.
    #[test]
    fn generated_jsonl_roundtrip() {
        let roots = records(40_000);
        let opts = EncodeOptions { entropy: true, optimal: true, ..Default::default() };
        let bytes = encode(&roots, &opts).unwrap();
        assert_eq!(decode(&bytes).expect("decode"), roots);
        let greedy = encode(&roots, &EncodeOptions { entropy: true, ..Default::default() }).unwrap();
        assert!(bytes.len() <= greedy.len(), "optimal {} > greedy {}", bytes.len(), greedy.len());
    }
}
