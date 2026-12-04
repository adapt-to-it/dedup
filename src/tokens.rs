//! Scelta dei token e suddivisione delle stringhe (SPEC §5.4, §6.3, §13). Non normativo.
use crate::wire::varint_len;
use ahash::AHashMap;
use aho_corasick::{AhoCorasick, MatchKind};
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Indice nel `Vocab::tokens`.
    Token(u32),
    /// Intervallo di byte della stringa originale da scrivere letterale.
    Lit(Range<usize>),
}

#[derive(Debug, Clone, Default)]
pub struct Vocab {
    /// Token ordinati per numero di usi decrescente.
    pub tokens: Vec<String>,
    /// Automa per la ricerca dei token; assente se il vocabolario è vuoto.
    ac: Option<AhoCorasick>,
}

/// Numero massimo di token di un vocabolario.
pub const MAX_TOKENS: usize = 4096;

/// `strings`: stringhe distinte con il numero di occorrenze nel messaggio.
pub fn build_vocab(strings: &[(&str, u32)]) -> Vocab {
    // Pesi per stringa distinta: le occorrenze ripetute si sommano.
    let mut weights: AHashMap<&str, u64> = AHashMap::new();
    for (s, count) in strings {
        *weights.entry(*s).or_insert(0) += u64::from(*count);
    }
    let mut sorted: Vec<(&str, u64)> = weights.into_iter().collect();
    sorted.sort_unstable_by(|a, b| a.0.cmp(b.0));
    let names: Vec<&str> = sorted.iter().map(|&(s, _)| s).collect();

    // Somme cumulate dei pesi in ordine: le stringhe con un dato prefisso sono un intervallo.
    let mut cumulative: Vec<u64> = Vec::with_capacity(sorted.len() + 1);
    cumulative.push(0);
    for &(_, w) in &sorted {
        let last = cumulative[cumulative.len() - 1];
        cumulative.push(last + w);
    }

    // Usi dei pezzi: ogni pezzo distinto di `s` conta le occorrenze di `s`,
    // salvo quando è anche prefisso di `s` (già contato dall'intervallo dei prefissi).
    let mut uses: AHashMap<&str, u64> = AHashMap::new();
    for (k, &s) in names.iter().enumerate() {
        let w = sorted[k].1;
        let mut pl = pieces(s);
        pl.sort_unstable();
        pl.dedup();
        for piece in pl {
            // Pezzi di sole cifre esclusi: non sono parole.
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

    // Usi come prefisso: le stringhe che iniziano con `c` sono un intervallo contiguo di `names`.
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
    ordina(&mut kept);
    kept.truncate(MAX_TOKENS);

    // Potatura per uso reale, al più 2 giri; poi un ricalcolo sul vocabolario finale.
    // Un giro che non toglie nulla lascia il vocabolario stabile: il ricalcolo finale sarebbe identico.
    let mut stabile = false;
    for _ in 0..2 {
        let prima = kept.len();
        kept = potatura(kept, &names, &sorted);
        if kept.len() == prima {
            stabile = true;
            break;
        }
    }
    if !stabile {
        kept = potatura(kept, &names, &sorted);
    }
    vocab_di(&kept)
}

/// Un giro di potatura per uso reale: si tokenizza con il vocabolario `kept`
/// e si tiene un token solo se gli usi effettivi ripagano il costo del suo indice.
fn potatura<'a>(
    kept: Vec<(&'a str, u64)>,
    names: &[&str],
    sorted: &[(&str, u64)],
) -> Vec<(&'a str, u64)> {
    let vocab = vocab_di(&kept);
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
            let guadagno = len - varint_len(2 * r as u64) as i64;
            (guadagno > 0 && u as i64 * guadagno > len + 1).then_some((c, u))
        })
        .collect();
    ordina(&mut out);
    out
}

/// Ordine dei token: usi decrescenti, a parità di pari byte crescenti.
fn ordina(v: &mut [(&str, u64)]) {
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
}

/// Vocabolario con i token di `ordinati`, nell'ordine dato (l'indice è la posizione).
fn vocab_di(ordinati: &[(&str, u64)]) -> Vocab {
    let tokens: Vec<String> = ordinati.iter().map(|(c, _)| c.to_string()).collect();
    let ac = (!tokens.is_empty()).then(|| {
        AhoCorasick::builder()
            .match_kind(MatchKind::LeftmostLongest)
            .build(&tokens)
            .expect("token non vuoti")
    });
    Vocab { tokens, ac }
}

/// Pezzi alfanumerici di `s`, separati da punteggiatura, spazi, cambi di caso e passaggi lettera/cifra.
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

/// Come `pieces` per caratteri ASCII: confine tra il byte `p` e il byte `c`.
fn ascii_split(p: u8, c: u8) -> bool {
    !p.is_ascii_alphanumeric()
        || !c.is_ascii_alphanumeric()
        || (p.is_ascii_lowercase() && c.is_ascii_uppercase())
        || (p.is_ascii_alphabetic() && c.is_ascii_digit())
        || (p.is_ascii_digit() && c.is_ascii_alphabetic())
}

/// Aggiunge `seg` solo se non è vuoto e inizia con un carattere alfanumerico.
fn push_piece<'a>(out: &mut Vec<&'a str>, seg: &'a str) {
    if seg.chars().next().is_some_and(char::is_alphanumeric) {
        out.push(seg);
    }
}

impl Vocab {
    /// Parti che, concatenate, ricostruiscono `s`.
    pub fn tokenize(&self, s: &str) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut pos = 0;
        if let Some(ac) = &self.ac {
            // Match leftmost-longest: non sovrapposti, da sinistra a destra.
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

    /// Ricostruisce la stringa dalle parti, come farebbe il lettore.
    fn ricostruisci(v: &Vocab, s: &str, parts: &[Part]) -> String {
        parts
            .iter()
            .map(|p| match p {
                Part::Token(id) => v.tokens[*id as usize].as_str(),
                Part::Lit(r) => &s[r.clone()],
            })
            .collect()
    }

    /// Generatore pseudocasuale a seme fisso (xorshift64), per test ripetibili.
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

    fn stringa_casuale(rng: &mut Rng) -> String {
        if rng.below(20) == 0 {
            return String::new();
        }
        let n = 1 + rng.below(6);
        (0..n).map(|_| PEZZI[rng.below(PEZZI.len())]).collect()
    }

    #[test]
    fn varianti_condividono_un_token() {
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
    fn ricostruzione_con_caratteri_multibyte() {
        let strings = [("città", 3), ("cittadina", 3), ("cittadini", 3), ("🙂 città 🙂", 1)];
        let v = build_vocab(&strings);
        for s in ["città", "🙂 città 🙂", "ç🙂ab", ""] {
            let parts = v.tokenize(s);
            assert_eq!(ricostruisci(&v, s, &parts), s);
        }
        assert!(v.tokenize("").is_empty());
    }

    #[test]
    fn stringa_singola_non_produce_token() {
        let v = build_vocab(&[("ciao", 1)]);
        assert!(v.tokens.is_empty());
    }

    #[test]
    fn stesso_input_stessi_token() {
        let strings = [("attivo", 3), ("attiva", 3), ("attivi", 3), ("attività", 3)];
        let a = build_vocab(&strings);
        let b = build_vocab(&strings);
        assert_eq!(a.tokens, b.tokens);
    }

    #[test]
    fn token_non_solo_cifre() {
        let strings = [("2024 2024 2024", 10), ("2024-05 2024", 10), ("id 42 7f3", 4)];
        let v = build_vocab(&strings);
        for t in &v.tokens {
            assert!(!t.bytes().all(|b| b.is_ascii_digit()), "token solo cifre {t:?}");
        }
    }

    #[test]
    fn vocabolario_entro_il_tetto() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        let owned: Vec<(String, u32)> = (0..10_000)
            .map(|i| (format!("{} #{i}", stringa_casuale(&mut rng)), 1 + rng.below(5) as u32))
            .collect();
        let input: Vec<(&str, u32)> = owned.iter().map(|(s, c)| (s.as_str(), *c)).collect();
        let v = build_vocab(&input);
        assert!(v.tokens.len() <= MAX_TOKENS);
    }

    #[test]
    fn potatura_per_uso_reale() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for _ in 0..200 {
            let n = 1 + rng.below(30);
            let mut owned: Vec<(String, u32)> = Vec::with_capacity(n);
            for _ in 0..n {
                let s = stringa_casuale(&mut rng);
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

            // Usi reali: occorrenze pesate di ogni token nella tokenizzazione finale.
            let mut pesi: AHashMap<&str, u64> = AHashMap::new();
            for (s, c) in &input {
                *pesi.entry(*s).or_insert(0) += u64::from(*c);
            }
            let mut usi = vec![0u64; v.tokens.len()];
            for (s, w) in &pesi {
                for p in v.tokenize(s) {
                    if let Part::Token(id) = p {
                        usi[id as usize] += *w;
                    }
                }
            }
            for (idx, t) in v.tokens.iter().enumerate() {
                let len = t.len() as i64;
                let guadagno = len - varint_len(2 * idx as u64) as i64;
                assert!(usi[idx] > 0, "token inutilizzato {t:?}");
                assert!(
                    guadagno > 0 && usi[idx] as i64 * guadagno > len + 1,
                    "token {t:?} sotto la soglia"
                );
            }

            // Stringhe dell'insieme e stringhe nuove, con caratteri a caso.
            let mut prova: Vec<String> = owned.iter().map(|(s, _)| s.clone()).collect();
            for _ in 0..5 {
                prova.push(stringa_casuale(&mut rng));
            }
            for s in &prova {
                let parts = v.tokenize(s);
                assert_eq!(ricostruisci(&v, s, &parts), *s);
            }
        }
    }
}
