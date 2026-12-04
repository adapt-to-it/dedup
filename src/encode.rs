//! Encoder (SPEC §4–§11).
use crate::value::Value;

#[derive(Debug, Clone)]
pub struct EncodeOptions {
    /// Livello 1: forme.
    pub shapes: bool,
    /// Livello 2: riferimenti a valori.
    pub value_refs: bool,
    /// Livello 3: stringhe tokenizzate.
    pub tokens: bool,
    /// Valori radice per blocco; 0 = un solo blocco.
    pub block_roots: usize,
    /// Indice blocchi + trailer.
    pub index: bool,
    /// CRC32C per blocco.
    pub crc: bool,
    /// Copia della legenda globale ogni N blocchi (dal secondo); 0 = mai.
    pub legend_copy_every: usize,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        EncodeOptions { shapes: true, value_refs: true, tokens: true, block_roots: 0, index: false, crc: false, legend_copy_every: 0 }
    }
}

pub fn encode(roots: &[Value], opts: &EncodeOptions) -> Vec<u8> {
    let _ = (roots, opts);
    todo!()
}
