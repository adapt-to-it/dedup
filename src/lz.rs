//! Modo LZ di un flusso (SPEC §7.1, modo 3): match finder con storia condivisa del blocco.
use crate::huffman::{put_basic, read_basic};
use crate::value::Error;
use crate::wire::{put_varint, Reader};

/// Lunghezza minima di un match, in byte.
pub const MIN_MATCH: usize = 4;
/// Distanze ripetute all'inizio di ogni flusso in modo LZ.
pub const REP_INIT: [usize; 3] = [1, 4, 8];

/// Match finder di un blocco: indicizza i byte di tutti i flussi già ricevuti,
/// che fanno da storia per i flussi successivi.
pub struct LzEncoder {}

impl LzEncoder {
    pub fn new() -> Self {
        todo!()
    }

    /// Corpo del modo 3 per `raw` (senza lunghezza né byte di modo), che può copiare dalla storia,
    /// oppure `None` se non trova match utili. In ogni caso aggiunge `raw` alla storia.
    pub fn put_body(&mut self, raw: &[u8]) -> Option<Vec<u8>> {
        let _ = (raw, put_basic, put_varint);
        todo!()
    }
}

impl Default for LzEncoder {
    fn default() -> Self {
        Self::new()
    }
}

/// Legge un corpo del modo 3 e aggiunge a `hist` i `len` byte ricostruiti.
/// Le distanze possono risalire dentro `hist` (i flussi precedenti del blocco).
pub fn read_body(r: &mut Reader, len: usize, hist: &mut Vec<u8>) -> Result<(), Error> {
    let _ = (r, len, hist, read_basic);
    todo!()
}
