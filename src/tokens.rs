//! Scelta dei token e suddivisione delle stringhe (SPEC §5.4, §6.3, §13). Non normativo.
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
}

/// `strings`: stringhe distinte con il numero di occorrenze nel messaggio.
pub fn build_vocab(strings: &[(&str, u32)]) -> Vocab {
    let _ = strings;
    todo!()
}

impl Vocab {
    /// Parti che, concatenate, ricostruiscono `s`.
    pub fn tokenize(&self, s: &str) -> Vec<Part> {
        let _ = s;
        todo!()
    }
}
