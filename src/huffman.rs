//! Huffman canonico per un flusso di byte (SPEC §7.1, modi 0/1/2).
use crate::value::Error;
use crate::wire::Reader;

/// Lunghezza massima di un codice, in bit.
pub const MAX_CODE_LEN: u8 = 12;

/// Scrive un flusso: lunghezza originale, modo e corpo. Sceglie il modo più corto.
pub fn put_stream(out: &mut Vec<u8>, raw: &[u8]) {
    let _ = (out, raw);
    todo!()
}

/// Legge un flusso scritto da `put_stream` e restituisce i byte originali.
pub fn read_stream(r: &mut Reader) -> Result<Vec<u8>, Error> {
    let _ = r;
    todo!()
}
