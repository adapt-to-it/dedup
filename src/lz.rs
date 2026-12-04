//! Modo LZ di un flusso (SPEC §7.1, modo 3): match finder e ricostruzione.
use crate::value::Error;
use crate::wire::Reader;

/// Lunghezza minima di un match, in byte.
pub const MIN_MATCH: usize = 4;

/// Corpo del modo 3 per `raw` (senza lunghezza né byte di modo), oppure `None` se non trova match utili.
/// I sotto-flussi si scrivono con `crate::huffman::put_basic`.
pub fn put_body(raw: &[u8]) -> Option<Vec<u8>> {
    let _ = raw;
    todo!()
}

/// Legge il corpo del modo 3 e restituisce esattamente `len` byte.
/// I sotto-flussi si leggono con `crate::huffman::read_basic`.
pub fn read_body(r: &mut Reader, len: usize) -> Result<Vec<u8>, Error> {
    let _ = (r, len);
    todo!()
}
