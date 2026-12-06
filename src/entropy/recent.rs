//! Recent values of a level 4 walk (SPEC §7.1): the sources of derived strings.

use std::ops::Range;

/// Number of recent values kept.
pub(super) const RECENT: usize = 8;
/// Shortest value kept, and shortest source of a derived string, in bytes.
pub(super) const MIN_LEN: usize = 4;
/// Longest value kept, in bytes.
pub(super) const MAX_LEN: usize = 255;

/// What a slot holds: its own bytes, an int still to be rendered, or a range of the caller's base.
#[derive(Default)]
enum Src {
    #[default]
    Bytes,
    Int(i128),
    Range(Range<usize>),
}

/// The last `RECENT` qualifying values of the walk (strings and decimal text of ints, of
/// `MIN_LEN..=MAX_LEN` bytes), most recent first. The slots are reused: no allocation once warm.
#[derive(Default)]
pub(super) struct Recent {
    slots: [Vec<u8>; RECENT],
    /// what each slot holds, see `Src`
    src: [Src; RECENT],
    /// slot of the most recent value
    head: usize,
    /// values present, at most `RECENT`
    len: usize,
}

impl Recent {
    /// Records `v` as the most recent value; ignored if its length is outside `MIN_LEN..=MAX_LEN`.
    #[inline]
    pub(super) fn push(&mut self, v: &[u8]) {
        if !(MIN_LEN..=MAX_LEN).contains(&v.len()) {
            return;
        }
        let slot = self.next_slot();
        self.src[slot] = Src::Bytes;
        let buf = &mut self.slots[slot];
        buf.clear();
        buf.extend_from_slice(v);
    }

    /// Records the decimal text of `v` (`-` for negatives), with the rule of `push`.
    #[inline]
    pub(super) fn push_int(&mut self, v: i128) {
        // the decimal text of an int is `MIN_LEN..=MAX_LEN` bytes exactly when v >= 1000 or v <= -100
        if v < 1000 && v > -100 {
            return;
        }
        let slot = self.next_slot();
        self.src[slot] = Src::Int(v);
    }

    /// Records the range `r` of the caller's base buffer as the most recent value, with the rule
    /// of `push`; the bytes are not copied.
    #[inline]
    pub(super) fn push_at(&mut self, r: Range<usize>) {
        if !(MIN_LEN..=MAX_LEN).contains(&r.len()) {
            return;
        }
        let slot = self.next_slot();
        self.src[slot] = Src::Range(r);
    }

    /// Value `i` positions back (`0` = most recent), if present. A range is read from `base`.
    pub(super) fn get<'a>(&'a mut self, i: usize, base: &'a [u8]) -> Option<&'a [u8]> {
        if i >= self.len {
            return None;
        }
        let slot = self.slot_of(i);
        if let Src::Range(r) = &self.src[slot] {
            return base.get(r.clone());
        }
        self.render(slot);
        Some(&self.slots[slot])
    }

    /// Longest recorded value contained in `v`: `(i, at, len)` with `v[at..at + len] == get(i)`.
    /// Ties go to the most recent value; `at` is its first occurrence in `v`. A range that is
    /// out of bounds in `base` is skipped.
    pub(super) fn find(&mut self, v: &[u8], base: &[u8]) -> Option<(usize, usize, usize)> {
        if v.len() < MIN_LEN {
            return None;
        }
        let mut best: Option<(usize, usize, usize)> = None;
        for i in 0..self.len {
            let slot = self.slot_of(i);
            if !matches!(self.src[slot], Src::Range(_)) {
                self.render(slot);
            }
            let e: &[u8] = match &self.src[slot] {
                Src::Range(r) => match base.get(r.clone()) {
                    Some(e) => e,
                    None => continue,
                },
                _ => &self.slots[slot],
            };
            if e.len() > v.len() {
                continue;
            }
            if let Some((_, _, len)) = best {
                if e.len() <= len {
                    continue;
                }
            }
            let last = v.len() - e.len();
            let found = memchr::memchr_iter(e[0], &v[..=last])
                .find(|&p| v[p..p + e.len()] == e[..]);
            if let Some(at) = found {
                best = Some((i, at, e.len()));
            }
        }
        best
    }

    /// Makes the slot after the head the most recent one, reusing the oldest when full.
    fn next_slot(&mut self) -> usize {
        if self.len > 0 {
            self.head = (self.head + 1) % RECENT;
        }
        self.len = (self.len + 1).min(RECENT);
        self.head
    }

    /// Slot of the value `i` positions back.
    fn slot_of(&self, i: usize) -> usize {
        (self.head + RECENT - i) % RECENT
    }

    /// Renders the pending int of `slot`, if any, into its buffer.
    fn render(&mut self, slot: usize) {
        let Src::Int(v) = self.src[slot] else {
            return;
        };
        self.src[slot] = Src::Bytes;
        // 40 bytes: the sign and the 39 digits of the magnitude of i128::MIN
        let mut buf = [0u8; 40];
        let mut pos = buf.len();
        let mut n = v.unsigned_abs();
        while n > u64::MAX as u128 {
            pos -= 1;
            buf[pos] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        let mut m = n as u64;
        loop {
            pos -= 1;
            buf[pos] = b'0' + (m % 10) as u8;
            m /= 10;
            if m == 0 {
                break;
            }
        }
        if v < 0 {
            pos -= 1;
            buf[pos] = b'-';
        }
        let out = &mut self.slots[slot];
        out.clear();
        out.extend_from_slice(&buf[pos..]);
    }
}

/// Encoder-side choice, non-normative: which streams keep using derived strings.
#[derive(Default)]
pub(super) struct Gate {
    /// per stream: strings searched, strings with a source found
    seen: Vec<(u32, u32)>,
}

impl Gate {
    /// Whether the strings of `stream` are still worth a search.
    pub(super) fn searching(&self, stream: usize) -> bool {
        match self.seen.get(stream) {
            Some(&(searched, found)) => !(searched >= 32 && found * 8 < searched),
            None => true,
        }
    }

    /// Records one searched string of `stream` and says whether its source, if `hit`, may be used.
    pub(super) fn record(&mut self, stream: usize, hit: bool) -> bool {
        if stream >= self.seen.len() {
            self.seen.resize(stream + 1, (0, 0));
        }
        let entry = &mut self.seen[stream];
        entry.0 += 1;
        entry.1 += hit as u32;
        let (searched, found) = *entry;
        hit && (searched <= 4 || found * 2 >= searched)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_get_order_and_eviction() {
        let mut r = Recent::default();
        for k in 0..9 {
            r.push(format!("value{k}").as_bytes());
        }
        assert_eq!(r.get(0, &[]), Some(&b"value8"[..]));
        assert_eq!(r.get(1, &[]), Some(&b"value7"[..]));
        assert_eq!(r.get(7, &[]), Some(&b"value1"[..]));
        assert_eq!(r.get(8, &[]), None);
    }

    #[test]
    fn length_bounds() {
        let mut r = Recent::default();
        r.push(b"abc");
        assert_eq!(r.get(0, &[]), None);
        r.push(b"abcd");
        assert_eq!(r.get(0, &[]), Some(&b"abcd"[..]));
        let long = vec![b'x'; 255];
        r.push(&long);
        assert_eq!(r.get(0, &[]), Some(&long[..]));
        let too_long = vec![b'y'; 256];
        r.push(&too_long);
        assert_eq!(r.get(0, &[]), Some(&long[..]));
        assert_eq!(r.get(1, &[]), Some(&b"abcd"[..]));
    }

    #[test]
    fn push_int_text() {
        let mut r = Recent::default();
        // 999 and -99 are 3 bytes: below MIN_LEN, ignored
        r.push_int(999);
        assert_eq!(r.get(0, &[]), None);
        r.push_int(1000);
        assert_eq!(r.get(0, &[]), Some(&b"1000"[..]));
        r.push_int(-99);
        assert_eq!(r.get(0, &[]), Some(&b"1000"[..]));
        r.push_int(-100);
        assert_eq!(r.get(0, &[]), Some(&b"-100"[..]));
        r.push_int(i128::MIN);
        assert_eq!(
            r.get(0, &[]),
            Some(&b"-170141183460469231731687303715884105728"[..])
        );
        assert_eq!(r.get(1, &[]), Some(&b"-100"[..]));
    }

    #[test]
    fn push_int_then_bytes_overwrite() {
        let mut r = Recent::default();
        r.push_int(1000);
        // 8 more pushes wrap around and overwrite the slot of 1000
        for _ in 0..RECENT {
            r.push(b"abcd");
        }
        assert_eq!(r.get(0, &[]), Some(&b"abcd"[..]));
        assert_eq!(r.get(RECENT - 1, &[]), Some(&b"abcd"[..]));
    }

    #[test]
    fn push_at_through_base() {
        let base: &[u8] = b"say hello there";
        let mut r = Recent::default();
        r.push_at(4..9);
        assert_eq!(r.get(0, base), Some(&b"hello"[..]));
        assert_eq!(r.find(b"a hello b", base), Some((0, 2, 5)));
    }

    #[test]
    fn push_at_length_limits() {
        let base = vec![b'x'; 300];
        let mut r = Recent::default();
        r.push_at(0..3);
        assert_eq!(r.get(0, &base), None);
        r.push_at(0..4);
        assert_eq!(r.get(0, &base), Some(&base[..4]));
        r.push_at(0..255);
        assert_eq!(r.get(0, &base), Some(&base[..255]));
        // 256 bytes: ignored, the previous value stays
        r.push_at(0..256);
        assert_eq!(r.get(0, &base), Some(&base[..255]));
        assert_eq!(r.get(1, &base), Some(&base[..4]));
    }

    #[test]
    fn push_at_out_of_bounds_is_skipped() {
        let base: &[u8] = b"abcd";
        let mut r = Recent::default();
        r.push(b"hello");
        // the range is past the end of the base: no value, but index 1 still counts it
        r.push_at(2..10);
        assert_eq!(r.get(0, base), None);
        assert_eq!(r.get(1, base), Some(&b"hello"[..]));
        assert_eq!(r.find(b"hello", base), Some((1, 0, 5)));
    }

    #[test]
    fn mixed_push_eviction() {
        let base: &[u8] = b"base";
        let mut r = Recent::default();
        for k in 0..9 {
            match k % 3 {
                0 => r.push(format!("val{k}").as_bytes()),
                1 => r.push_int(1000 + k as i128),
                _ => r.push_at(0..4),
            }
        }
        assert_eq!(r.get(0, base), Some(&b"base"[..]));
        assert_eq!(r.get(1, base), Some(&b"1007"[..]));
        assert_eq!(r.get(2, base), Some(&b"val6"[..]));
        assert_eq!(r.get(7, base), Some(&b"1001"[..]));
        assert_eq!(r.get(8, base), None);
    }

    #[test]
    fn find_whole_and_inner() {
        let mut r = Recent::default();
        r.push(b"hello");
        assert_eq!(r.find(b"hello", &[]), Some((0, 0, 5)));
        assert_eq!(r.find(b"say hello there", &[]), Some((0, 4, 5)));
    }

    #[test]
    fn find_longest_wins() {
        let mut r = Recent::default();
        r.push(b"bcdefg");
        r.push(b"abcd");
        // "abcd" is the most recent (i = 0) but "bcdefg" (i = 1) is longer
        assert_eq!(r.find(b"xbcdefgx abcd", &[]), Some((1, 1, 6)));
    }

    #[test]
    fn find_tie_goes_to_most_recent() {
        let mut r = Recent::default();
        r.push(b"abcd");
        r.push(b"efgh");
        r.push(b"abcd");
        assert_eq!(r.find(b"..abcd..", &[]), Some((0, 2, 4)));
    }

    #[test]
    fn find_no_match_and_short_input() {
        let mut r = Recent::default();
        r.push(b"hello");
        assert_eq!(r.find(b"zzzzzz", &[]), None);
        r.push(b"abcd");
        assert_eq!(r.find(b"abc", &[]), None);
    }

    #[test]
    fn gate_threshold_at_four_and_five() {
        let mut g = Gate::default();
        for _ in 0..3 {
            g.record(0, false);
        }
        // 4 searched: a hit is always used
        assert!(g.record(0, true));

        let mut g = Gate::default();
        for hit in [false, true, false, false] {
            g.record(1, hit);
        }
        // 5 searched with 2 found: 2 * 2 < 5
        assert!(!g.record(1, true));
        // 6 searched with 3 found: 3 * 2 >= 6
        assert!(g.record(1, true));
    }

    #[test]
    fn gate_stops_at_thirty_two() {
        let mut g = Gate::default();
        assert!(g.searching(5));
        for _ in 0..31 {
            g.record(0, false);
        }
        assert!(g.searching(0));
        g.record(0, false);
        assert!(!g.searching(0));

        // 3 found of 32: 3 * 8 < 32
        let mut g = Gate::default();
        for _ in 0..3 {
            g.record(0, true);
        }
        for _ in 0..28 {
            g.record(0, false);
        }
        assert!(g.searching(0));
        g.record(0, false);
        assert!(!g.searching(0));

        // 4 found of 32: 4 * 8 == 32, still searched
        let mut g = Gate::default();
        for _ in 0..4 {
            g.record(0, true);
        }
        for _ in 0..27 {
            g.record(0, false);
        }
        g.record(0, false);
        assert!(g.searching(0));
    }
}
