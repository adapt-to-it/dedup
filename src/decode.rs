//! Decoder (SPEC §4–§8).
use crate::value::{Error, Value};

/// Tutti i valori radice del messaggio, in ordine.
pub fn decode(bytes: &[u8]) -> Result<Vec<Value>, Error> {
    let _ = bytes;
    todo!()
}

/// Valori radice del solo blocco `block` (da 0), tramite indice e trailer.
/// `Err(Error::BadBlock)` se il messaggio non ha indice o `block` è fuori intervallo.
pub fn decode_block(bytes: &[u8], block: usize) -> Result<Vec<Value>, Error> {
    let _ = (bytes, block);
    todo!()
}
