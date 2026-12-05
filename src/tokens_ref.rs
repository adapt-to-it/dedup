//! Frozen reference of the v0 tokenizer (test only): the optimized implementation must produce the same vocabulary and the same parts.
use ahash::AHashMap;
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
    /// Token → position in `tokens`.
    index: AHashMap<String, u32>,
    /// Maximum length of a token, in bytes.
    max_len: usize,
}

/// `strings`: distinct strings with their number of occurrences in the message.
pub fn build_vocab(strings: &[(&str, u32)]) -> Vocab {
    let mut sorted: Vec<&str> = strings.iter().map(|(s, _)| *s).collect();
    sorted.sort_unstable();
    sorted.dedup();

    // Candidates (a): pieces between natural boundaries of each string.
    // Candidates (b): common prefix of neighbors in the sorted list, if ≥ 3 bytes.
    let mut candidates: AHashMap<&str, u64> = AHashMap::new();
    for (s, _) in strings {
        for piece in pieces(s) {
            candidates.entry(piece).or_insert(0);
        }
    }
    for pair in sorted.windows(2) {
        let p = common_prefix(pair[0], pair[1]);
        if p.len() >= 3 {
            candidates.entry(p).or_insert(0);
        }
    }

    // Uses: for each string, each candidate appears at its positions
    // (pieces or prefixes) and contributes once there with its occurrences.
    for (s, count) in strings {
        let cnt = u64::from(*count);
        let mut occ = pieces(s);
        for end in 3..=s.len() {
            if s.is_char_boundary(end) {
                occ.push(&s[..end]);
            }
        }
        occ.retain(|c| candidates.contains_key(c));
        occ.sort_unstable();
        occ.dedup();
        for c in occ {
            if let Some(uses) = candidates.get_mut(&c) {
                *uses += cnt;
            }
        }
    }

    let mut kept: Vec<(&str, u64)> = candidates
        .into_iter()
        .filter(|&(c, uses)| {
            let len = c.len() as u64;
            uses * (len - 1) > len + 2
        })
        .collect();
    kept.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

    let tokens: Vec<String> = kept.iter().map(|(c, _)| c.to_string()).collect();
    let index: AHashMap<String, u32> = tokens
        .iter()
        .enumerate()
        .map(|(i, t)| (t.clone(), i as u32))
        .collect();
    let max_len = tokens.iter().map(String::len).max().unwrap_or(0);
    Vocab {
        tokens,
        index,
        max_len,
    }
}

/// Alphanumeric pieces of `s`, separated by punctuation, spaces, case changes and letter/digit transitions.
fn pieces(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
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
    push_piece(&mut out, &s[start..]);
    out
}

/// Adds `seg` only if it is non-empty and starts with an alphanumeric character.
fn push_piece<'a>(out: &mut Vec<&'a str>, seg: &'a str) {
    if seg.chars().next().is_some_and(char::is_alphanumeric) {
        out.push(seg);
    }
}

/// Common prefix of `a` and `b`, moved back to the nearest character boundary.
fn common_prefix<'a>(a: &'a str, b: &str) -> &'a str {
    let mut n = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    while n > 0 && !(a.is_char_boundary(n) && b.is_char_boundary(n)) {
        n -= 1;
    }
    &a[..n]
}

impl Vocab {
    /// Parts that, concatenated, rebuild `s`.
    pub fn tokenize(&self, s: &str) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut lit: Option<usize> = None;
        let mut i = 0;
        while i < s.len() {
            // Longest token starting at `i`, on character boundaries.
            let hi = s.len().min(i + self.max_len);
            let found = (i + 1..=hi).rev().find_map(|j| {
                s.get(i..j)
                    .and_then(|t| self.index.get(t))
                    .map(|&id| (id, j))
            });
            match found {
                Some((id, j)) => {
                    if let Some(st) = lit.take() {
                        parts.push(Part::Lit(st..i));
                    }
                    parts.push(Part::Token(id));
                    i = j;
                }
                None => {
                    lit.get_or_insert(i);
                    i += s[i..].chars().next().map_or(1, char::len_utf8);
                }
            }
        }
        if let Some(st) = lit {
            parts.push(Part::Lit(st..s.len()));
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn variants_share_a_token() {
        let strings = [("attivo", 3), ("attiva", 3), ("attivi", 3), ("attività", 3)];
        let v = build_vocab(&strings);
        for (s, _) in strings {
            match v.tokenize(s).first() {
                Some(Part::Token(id)) => assert!(v.tokens[*id as usize].len() >= 5),
                other => panic!("unexpected first piece for {s}: {other:?}"),
            }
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
}
