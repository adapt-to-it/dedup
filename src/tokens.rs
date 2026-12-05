//! Token selection and string splitting (SPEC §5.4, §6.3, §13). Non-normative.
use crate::wire::varint_len;
use ahash::AHashMap;
use aho_corasick::{AhoCorasick, MatchKind};
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Index into `Vocab::tokens`.
    Token(u32),
    /// Byte range of the original string to write literally.
    Lit(Range<usize>),
}

#[derive(Debug, Clone, Default)]
pub struct Vocab {
    /// Tokens sorted by descending number of uses.
    pub tokens: Vec<String>,
    /// Automaton for token search; absent if the vocabulary is empty.
    ac: Option<AhoCorasick>,
}

/// Maximum number of tokens in a vocabulary.
pub const MAX_TOKENS: usize = 4096;

/// `strings`: distinct strings with their number of occurrences in the message.
pub fn build_vocab(strings: &[(&str, u32)]) -> Vocab {
    // Weights per distinct string: repeated occurrences add up.
    let mut weights: AHashMap<&str, u64> = AHashMap::new();
    for (s, count) in strings {
        *weights.entry(*s).or_insert(0) += u64::from(*count);
    }
    let mut sorted: Vec<(&str, u64)> = weights.into_iter().collect();
    sorted.sort_unstable_by(|a, b| a.0.cmp(b.0));
    let names: Vec<&str> = sorted.iter().map(|&(s, _)| s).collect();

    // Cumulative sums of the weights in order: the strings with a given prefix form a range.
    let mut cumulative: Vec<u64> = Vec::with_capacity(sorted.len() + 1);
    cumulative.push(0);
    for &(_, w) in &sorted {
        let last = cumulative[cumulative.len() - 1];
        cumulative.push(last + w);
    }

    // Piece uses: each distinct piece of `s` counts the occurrences of `s`,
    // except when it is also a prefix of `s` (already counted by the prefix range).
    let mut uses: AHashMap<&str, u64> = AHashMap::new();
    for (k, &s) in names.iter().enumerate() {
        let w = sorted[k].1;
        let mut pl = pieces(s);
        pl.sort_unstable();
        pl.dedup();
        for piece in pl {
            // Digit-only pieces excluded: they are not words.
            if piece.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let add = if piece.len() >= 3 && s.starts_with(piece) {
                0
            } else {
                w
            };
            *uses.entry(piece).or_insert(0) += add;
        }
    }

    // Uses as prefix: the strings starting with `c` are a contiguous range of `names`.
    for (c, u) in uses.iter_mut() {
        if c.len() >= 3 {
            let lo = names.partition_point(|x| *x < *c);
            let hi = names.partition_point(|x| *x < *c || x.starts_with(*c));
            *u += cumulative[hi] - cumulative[lo];
        }
    }

    let mut kept: Vec<(&str, u64)> = uses
        .into_iter()
        .filter(|&(c, u)| {
            let len = c.len() as u64;
            u * (len - 1) > len + 2
        })
        .collect();
    sort_tokens(&mut kept);
    kept.truncate(MAX_TOKENS);

    // Pruning by real use, at most 2 rounds; then a recomputation on the final vocabulary.
    // A round that removes nothing leaves the vocabulary stable: the final recomputation would be identical.
    let mut stabile = false;
    for _ in 0..2 {
        let before = kept.len();
        kept = prune(kept, &names, &sorted);
        if kept.len() == before {
            stabile = true;
            break;
        }
    }
    if !stabile {
        kept = prune(kept, &names, &sorted);
    }
    vocab_from(&kept)
}

/// One round of pruning by real use: tokenize with the vocabulary `kept`
/// and keep a token only if its actual uses repay the cost of its index.
fn prune<'a>(
    kept: Vec<(&'a str, u64)>,
    names: &[&str],
    sorted: &[(&str, u64)],
) -> Vec<(&'a str, u64)> {
    let vocab = vocab_from(&kept);
    let mut real = vec![0u64; kept.len()];
    for (k, &s) in names.iter().enumerate() {
        let w = sorted[k].1;
        for part in vocab.tokenize(s) {
            if let Part::Token(id) = part {
                real[id as usize] += w;
            }
        }
    }
    let mut out: Vec<(&'a str, u64)> = kept
        .iter()
        .zip(real)
        .enumerate()
        .filter_map(|(r, (&(c, _), u))| {
            let len = c.len() as i64;
            let gain = len - varint_len(2 * r as u64) as i64;
            (gain > 0 && u as i64 * gain > len + 1).then_some((c, u))
        })
        .collect();
    sort_tokens(&mut out);
    out
}

/// Token order: descending uses, ties broken by ascending bytes.
fn sort_tokens(v: &mut [(&str, u64)]) {
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
}

/// Vocabulary with the tokens of `sorted_tokens`, in the given order (the index is the position).
fn vocab_from(sorted_tokens: &[(&str, u64)]) -> Vocab {
    let tokens: Vec<String> = sorted_tokens.iter().map(|(c, _)| c.to_string()).collect();
    let ac = (!tokens.is_empty()).then(|| {
        AhoCorasick::builder()
            .match_kind(MatchKind::LeftmostLongest)
            .build(&tokens)
            .expect("tokens must be non-empty")
    });
    Vocab { tokens, ac }
}

/// Alphanumeric pieces of `s`, separated by punctuation, spaces, case changes and letter/digit transitions.
fn pieces(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    if s.is_ascii() {
        for (i, w) in s.as_bytes().windows(2).enumerate() {
            if ascii_split(w[0], w[1]) {
                push_piece(&mut out, &s[start..i + 1]);
                start = i + 1;
            }
        }
    } else {
        let mut prev: Option<char> = None;
        for (i, c) in s.char_indices() {
            let split = match prev {
                None => false,
                Some(p) => {
                    !p.is_alphanumeric()
                        || !c.is_alphanumeric()
                        || (p.is_lowercase() && c.is_uppercase())
                        || (p.is_alphabetic() && c.is_numeric())
                        || (p.is_numeric() && c.is_alphabetic())
                }
            };
            if split {
                push_piece(&mut out, &s[start..i]);
                start = i;
            }
            prev = Some(c);
        }
    }
    push_piece(&mut out, &s[start..]);
    out
}

/// Like `pieces` for ASCII characters: boundary between byte `p` and byte `c`.
fn ascii_split(p: u8, c: u8) -> bool {
    !p.is_ascii_alphanumeric()
        || !c.is_ascii_alphanumeric()
        || (p.is_ascii_lowercase() && c.is_ascii_uppercase())
        || (p.is_ascii_alphabetic() && c.is_ascii_digit())
        || (p.is_ascii_digit() && c.is_ascii_alphabetic())
}

/// Adds `seg` only if it is non-empty and starts with an alphanumeric character.
fn push_piece<'a>(out: &mut Vec<&'a str>, seg: &'a str) {
    if seg.chars().next().is_some_and(char::is_alphanumeric) {
        out.push(seg);
    }
}

impl Vocab {
    /// Parts that, concatenated, rebuild `s`.
    pub fn tokenize(&self, s: &str) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut pos = 0;
        if let Some(ac) = &self.ac {
            // Leftmost-longest matching: non-overlapping, left to right.
            for m in ac.find_iter(s) {
                if m.start() > pos {
                    parts.push(Part::Lit(pos..m.start()));
                }
                parts.push(Part::Token(m.pattern().as_u32()));
                pos = m.end();
            }
        }
        if pos < s.len() {
            parts.push(Part::Lit(pos..s.len()));
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens_ref;

    /// Rebuilds the string from the parts, as the reader would.
    fn rebuild(v: &Vocab, s: &str, parts: &[Part]) -> String {
        parts
            .iter()
            .map(|p| match p {
                Part::Token(id) => v.tokens[*id as usize].as_str(),
                Part::Lit(r) => &s[r.clone()],
            })
            .collect()
    }

    /// Fixed-seed pseudorandom generator (xorshift64), for repeatable tests.
    struct Rng(u64);

    impl Rng {
        fn next_u64(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }

        fn below(&mut self, n: usize) -> usize {
            (self.next_u64() % n as u64) as usize
        }
    }

    const PEZZI: &[&str] = &[
        "attiv", "attivo", "attiva", "attivi", "attività", "città", "cittadin", "perché", "è",
        "più", "user", "ID", "id", "_", "-", ".", "@", "mario", "Rossi", "esempio", ".it", "42",
        "7f3", "v2", "🙂", "ç", "ß", " ", "ÀB", "Ünter", "x",
    ];

    fn random_string(rng: &mut Rng) -> String {
        if rng.below(20) == 0 {
            return String::new();
        }
        let n = 1 + rng.below(6);
        (0..n).map(|_| PEZZI[rng.below(PEZZI.len())]).collect()
    }

    #[test]
    fn variants_share_a_token() {
        let strings = [("stato attivo", 3), ("utente attivo", 3)];
        let v = build_vocab(&strings);
        for (s, _) in strings {
            let condiviso = v.tokenize(s).iter().any(|p| {
                matches!(p, Part::Token(id) if v.tokens[*id as usize] == "attivo")
            });
            assert!(condiviso, "token \"attivo\" assente in {s:?}");
        }
    }

    #[test]
    fn rebuild_with_multibyte_chars() {
        let strings = [("città", 3), ("cittadina", 3), ("cittadini", 3), ("🙂 città 🙂", 1)];
        let v = build_vocab(&strings);
        for s in ["città", "🙂 città 🙂", "ç🙂ab", ""] {
            let parts = v.tokenize(s);
            assert_eq!(rebuild(&v, s, &parts), s);
        }
        assert!(v.tokenize("").is_empty());
    }

    #[test]
    fn single_string_yields_no_token() {
        let v = build_vocab(&[("ciao", 1)]);
        assert!(v.tokens.is_empty());
    }

    #[test]
    fn same_input_same_tokens() {
        let strings = [("attivo", 3), ("attiva", 3), ("attivi", 3), ("attività", 3)];
        let a = build_vocab(&strings);
        let b = build_vocab(&strings);
        assert_eq!(a.tokens, b.tokens);
    }

    #[test]
    fn token_not_only_digits() {
        let strings = [("2024 2024 2024", 10), ("2024-05 2024", 10), ("id 42 7f3", 4)];
        let v = build_vocab(&strings);
        for t in &v.tokens {
            assert!(!t.bytes().all(|b| b.is_ascii_digit()), "token solo cifre {t:?}");
        }
    }

    #[test]
    fn vocabulary_within_cap() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        let owned: Vec<(String, u32)> = (0..10_000)
            .map(|i| (format!("{} #{i}", random_string(&mut rng)), 1 + rng.below(5) as u32))
            .collect();
        let input: Vec<(&str, u32)> = owned.iter().map(|(s, c)| (s.as_str(), *c)).collect();
        let v = build_vocab(&input);
        assert!(v.tokens.len() <= MAX_TOKENS);
    }

    #[test]
    fn pruning_by_real_use() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for _ in 0..200 {
            let n = 1 + rng.below(30);
            let mut owned: Vec<(String, u32)> = Vec::with_capacity(n);
            for _ in 0..n {
                let s = random_string(&mut rng);
                let c = 1 + rng.below(5) as u32;
                owned.push((s, c));
            }
            // Qualche duplicato: i pesi si sommano.
            let duplicati = rng.below(4);
            for _ in 0..duplicati {
                let i = rng.below(owned.len());
                let dup = owned[i].clone();
                owned.push(dup);
            }
            let input: Vec<(&str, u32)> = owned.iter().map(|(s, c)| (s.as_str(), *c)).collect();

            let v = build_vocab(&input);
            let r = tokens_ref::build_vocab(&input);
            assert!(v.tokens.len() <= r.tokens.len());

            // Real uses: weighted occurrences of each token in the final tokenization.
            let mut pesi: AHashMap<&str, u64> = AHashMap::new();
            for (s, c) in &input {
                *pesi.entry(*s).or_insert(0) += u64::from(*c);
            }
            let mut use_counts = vec![0u64; v.tokens.len()];
            for (s, w) in &pesi {
                for p in v.tokenize(s) {
                    if let Part::Token(id) = p {
                        use_counts[id as usize] += *w;
                    }
                }
            }
            for (idx, t) in v.tokens.iter().enumerate() {
                let len = t.len() as i64;
                let gain = len - varint_len(2 * idx as u64) as i64;
                assert!(use_counts[idx] > 0, "unused token {t:?}");
                assert!(
                    gain > 0 && use_counts[idx] as i64 * gain > len + 1,
                    "token {t:?} below the threshold"
                );
            }

            // Strings from the set and new strings, with random characters.
            let mut trial: Vec<String> = owned.iter().map(|(s, _)| s.clone()).collect();
            for _ in 0..5 {
                trial.push(random_string(&mut rng));
            }
            for s in &trial {
                let parts = v.tokenize(s);
                assert_eq!(rebuild(&v, s, &parts), *s);
            }
        }
    }
}
