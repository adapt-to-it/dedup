//! Livello 4 (SPEC §7.1): dati di blocco in colonne, ogni colonna codificata con `huffman`.
use crate::value::Error;

/// Impacchetta i dati di un blocco (§6) contenente `roots` valori radice.
/// `shape_lens[s]` = numero di campi della forma `s` nello spazio di indici combinato (globale + Δ).
pub fn pack(data: &[u8], roots: u64, shape_lens: &[usize]) -> Vec<u8> {
    let _ = (data, roots, shape_lens);
    todo!()
}

/// Inverso di `pack`: restituisce esattamente i byte originali dei dati.
pub fn unpack(packed: &[u8], roots: u64, shape_lens: &[usize]) -> Result<Vec<u8>, Error> {
    let _ = (packed, roots, shape_lens);
    todo!()
}
