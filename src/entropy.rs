//! Livello 4 (SPEC §7.1): dati di blocco in colonne, ogni colonna codificata con `huffman`.
use crate::huffman::{put_stream, read_stream};
use crate::value::{Error, PARAM_EXT};
use crate::wire::{put_varint, Reader};
use ahash::AHashMap;

/// Profondità massima di annidamento dei valori.
const MAX_DEPTH: usize = 512;

/// Sorgente dei byte percorsi dalla grammatica: in compressione legge i dati,
/// in decompressione legge dai flussi. Ogni byte passa da qui, col flusso corrente.
trait Sink {
    fn byte(&mut self, stream: usize) -> Result<u8, Error>;
}

struct PackSink<'a> {
    data: &'a [u8],
    pos: usize,
    streams: Vec<Vec<u8>>,
}

impl Sink for PackSink<'_> {
    fn byte(&mut self, stream: usize) -> Result<u8, Error> {
        // i dati vengono dal nostro encoder: se finiscono prima, sono malformati
        let b = *self.data.get(self.pos).expect("entropy::pack: dati troncati");
        self.pos += 1;
        // gli id di colonna crescono di uno alla volta
        while self.streams.len() <= stream {
            self.streams.push(Vec::new());
        }
        self.streams[stream].push(b);
        Ok(b)
    }
}

struct UnpackSink {
    streams: Vec<std::vec::IntoIter<u8>>,
    out: Vec<u8>,
}

impl Sink for UnpackSink {
    fn byte(&mut self, stream: usize) -> Result<u8, Error> {
        let s = self.streams.get_mut(stream).ok_or(Error::BadBlock)?;
        let b = s.next().ok_or(Error::Eof)?;
        self.out.push(b);
        Ok(b)
    }
}

/// Percorre la grammatica di §6 per `roots` valori radice, assegnando le colonne di §7.1.
/// È l'unica logica di pack e unpack: ogni byte passa da `Sink::byte`.
struct Walker<'a, S> {
    sink: S,
    shape_lens: &'a [usize],
    /// colonna di ogni coppia (forma, campo)
    ids: AHashMap<(usize, usize), usize>,
    /// primo id libero: il flusso 0 esiste sempre
    next: usize,
}

impl<'a, S: Sink> Walker<'a, S> {
    fn new(sink: S, shape_lens: &'a [usize]) -> Self {
        Walker { sink, shape_lens, ids: AHashMap::new(), next: 1 }
    }

    fn roots(&mut self, roots: u64) -> Result<(), Error> {
        for _ in 0..roots {
            self.value(0, 0)?;
        }
        Ok(())
    }

    /// Colonna del campo `i` della forma `s`: assegnata alla prima comparsa nella percorsa.
    fn column(&mut self, s: usize, i: usize) -> usize {
        if let Some(&id) = self.ids.get(&(s, i)) {
            return id;
        }
        let id = self.next;
        self.ids.insert((s, i), id);
        self.next += 1;
        id
    }

    /// Varint LEB128, come `Reader::varint`.
    fn varint(&mut self, stream: usize) -> Result<u64, Error> {
        let mut v: u64 = 0;
        for i in 0..10 {
            let b = self.sink.byte(stream)?;
            v |= ((b & 0x7F) as u64) << (7 * i);
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(Error::BadVarint)
    }

    /// Parametro del tag: diretto se < 15, altrimenti varint.
    fn param(&mut self, stream: usize, low: u8) -> Result<u64, Error> {
        if low < PARAM_EXT { Ok(low as u64) } else { self.varint(stream) }
    }

    /// `n` byte di payload (stringhe, bytes, mantissa, float).
    fn payload(&mut self, stream: usize, n: u64) -> Result<(), Error> {
        for _ in 0..n {
            self.sink.byte(stream)?;
        }
        Ok(())
    }

    /// Un valore (§6). `stream` è il flusso corrente, `depth` il livello di annidamento.
    fn value(&mut self, stream: usize, depth: usize) -> Result<(), Error> {
        if depth > MAX_DEPTH {
            return Err(Error::BadBlock);
        }
        let tag = self.sink.byte(stream)?;
        let (ty, low) = (tag >> 4, tag & 0x0F);
        match ty {
            // costanti: null, false, true
            0x0 if low <= 2 => {}
            // int >= 0 e int < 0
            0x1 | 0x2 => {
                self.param(stream, low)?;
            }
            // float: f32 o f64
            0x3 if low <= 1 => self.payload(stream, if low == 0 { 4 } else { 8 })?,
            // string letterale e bytes
            0x4 | 0x6 => {
                let n = self.param(stream, low)?;
                self.payload(stream, n)?;
            }
            // string tokenizzata: parti token (pari) o letterale (dispari)
            0x5 => {
                let parts = self.param(stream, low)?;
                for _ in 0..parts {
                    let p = self.varint(stream)?;
                    if p & 1 == 1 {
                        self.payload(stream, (p - 1) / 2)?;
                    }
                }
            }
            // list
            0x7 => {
                let n = self.param(stream, low)?;
                for _ in 0..n {
                    self.value(stream, depth + 1)?;
                }
            }
            // map libera: indice chiave e valore
            0x8 => {
                let n = self.param(stream, low)?;
                for _ in 0..n {
                    self.varint(stream)?;
                    self.value(stream, depth + 1)?;
                }
            }
            // oggetto con forma: ogni campo va nella sua colonna
            0x9 => {
                let s = self.param(stream, low)?;
                if s >= self.shape_lens.len() as u64 {
                    return Err(Error::BadIndex);
                }
                let s = s as usize;
                for i in 0..self.shape_lens[s] {
                    let col = self.column(s, i);
                    self.value(col, depth + 1)?;
                }
            }
            // riferimento a valore
            0xA => {
                self.param(stream, low)?;
            }
            // date: zvarint/varint, con 1 o 2 numeri a seconda del sottotipo
            0xB => {
                let n = match low {
                    0 | 2 | 3 => 1,
                    1 => 2,
                    _ => return Err(Error::BadTag(tag)),
                };
                for _ in 0..n {
                    self.varint(stream)?;
                }
            }
            // decimal: mantissa (zvarint o byte) e scala
            0xC => match low {
                0 => {
                    self.varint(stream)?;
                    self.varint(stream)?;
                }
                1 => {
                    let n = self.varint(stream)?;
                    self.payload(stream, n)?;
                    self.varint(stream)?;
                }
                _ => return Err(Error::BadTag(tag)),
            },
            _ => return Err(Error::BadTag(tag)),
        }
        Ok(())
    }
}

/// Impacchetta i dati di un blocco (§6) contenente `roots` valori radice.
/// `shape_lens[s]` = numero di campi della forma `s` nello spazio di indici combinato (globale + Δ).
pub fn pack(data: &[u8], roots: u64, shape_lens: &[usize]) -> Vec<u8> {
    let sink = PackSink { data, pos: 0, streams: vec![Vec::new()] };
    let mut w = Walker::new(sink, shape_lens);
    w.roots(roots).expect("entropy::pack: dati malformati");
    assert_eq!(w.sink.pos, data.len(), "entropy::pack: byte residui");
    let mut out = Vec::new();
    put_varint(&mut out, w.sink.streams.len() as u64);
    for s in &w.sink.streams {
        put_stream(&mut out, s);
    }
    out
}

/// Inverso di `pack`: restituisce esattamente i byte originali dei dati.
pub fn unpack(packed: &[u8], roots: u64, shape_lens: &[usize]) -> Result<Vec<u8>, Error> {
    let mut r = Reader::new(packed);
    let count = usize::try_from(r.varint()?).map_err(|_| Error::BadBlock)?;
    let mut streams = Vec::new();
    for _ in 0..count {
        streams.push(read_stream(&mut r)?.into_iter());
    }
    if r.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    let mut w = Walker::new(UnpackSink { streams, out: Vec::new() }, shape_lens);
    w.roots(roots)?;
    // ogni flusso consumato per intero, e tanti flussi quanti ne usa la grammatica
    if w.next != count || w.sink.streams.iter().any(|s| !s.as_slice().is_empty()) {
        return Err(Error::BadBlock);
    }
    Ok(w.sink.out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::huffman::put_stream;
    use crate::wire::{put_tag, put_varint, put_zvarint, Reader};

    /// Stringa come literal di token (§6.3): p dispari, lunghezza (p-1)/2.
    fn lit(d: &mut Vec<u8>, s: &str) {
        put_varint(d, 2 * s.len() as u64 + 1);
        d.extend_from_slice(s.as_bytes());
    }

    fn roundtrip(data: &[u8], roots: u64, shape_lens: &[usize]) -> Vec<u8> {
        let packed = pack(data, roots, shape_lens);
        assert_eq!(unpack(&packed, roots, shape_lens).unwrap(), data);
        packed
    }

    fn stream_count(packed: &[u8]) -> u64 {
        Reader::new(packed).varint().unwrap()
    }

    /// Forme 0 (3 campi) e 1 (2 campi); la forma 1 è annidata nel campo 2 della forma 0.
    const SHAPES: &[usize] = &[3, 2];

    fn shapes_sample() -> Vec<u8> {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 2);
        // primo oggetto
        put_tag(&mut d, 9, 0);
        put_tag(&mut d, 1, 1);
        put_tag(&mut d, 4, 5);
        d.extend_from_slice(b"Mario");
        put_tag(&mut d, 9, 1);
        put_tag(&mut d, 1, 7);
        put_tag(&mut d, 5, 2);
        put_varint(&mut d, 0);
        lit(&mut d, "ità");
        // secondo oggetto
        put_tag(&mut d, 9, 0);
        put_tag(&mut d, 1, 2);
        put_tag(&mut d, 4, 4);
        d.extend_from_slice(b"Luca");
        put_tag(&mut d, 9, 1);
        put_tag(&mut d, 1, 8);
        put_tag(&mut d, 5, 2);
        put_varint(&mut d, 14);
        lit(&mut d, "ità");
        d
    }

    #[test]
    fn empty() {
        let packed = roundtrip(&[], 0, &[]);
        assert_eq!(packed, vec![1, 0, 0]);
    }

    #[test]
    fn scalars_all_tags() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 15); // list con parametro esteso (15 elementi)
        put_tag(&mut d, 0, 0);
        put_tag(&mut d, 0, 1);
        put_tag(&mut d, 0, 2);
        put_tag(&mut d, 1, 3);
        put_tag(&mut d, 1, 300);
        put_tag(&mut d, 2, 0);
        put_tag(&mut d, 2, 999);
        put_tag(&mut d, 3, 0);
        d.extend_from_slice(&[1, 2, 3, 4]);
        put_tag(&mut d, 3, 1);
        d.extend_from_slice(&[9; 8]);
        put_tag(&mut d, 4, 2);
        d.extend_from_slice(b"ab");
        put_tag(&mut d, 4, 200);
        d.extend_from_slice(&[b'x'; 200]);
        put_tag(&mut d, 6, 3);
        d.extend_from_slice(&[1, 2, 3]);
        put_tag(&mut d, 6, 0);
        put_tag(&mut d, 0xA, 0);
        put_tag(&mut d, 0xA, 40);
        let packed = roundtrip(&d, 1, &[]);
        assert_eq!(stream_count(&packed), 1);
    }

    #[test]
    fn shapes_nested_columns() {
        let d = shapes_sample();
        let packed = roundtrip(&d, 1, SHAPES);
        // flusso 0, poi colonne (0,0) (0,1) (0,2) (1,0) (1,1)
        assert_eq!(stream_count(&packed), 6);
    }

    #[test]
    fn shape_index_above_15() {
        let mut shapes = vec![0usize; 15];
        shapes.push(1);
        let mut d = Vec::new();
        put_tag(&mut d, 9, 15);
        put_tag(&mut d, 1, 3);
        let packed = roundtrip(&d, 1, &shapes);
        assert_eq!(stream_count(&packed), 2);
    }

    #[test]
    fn shape_list_and_map() {
        let mut d = Vec::new();
        put_tag(&mut d, 8, 2);
        put_varint(&mut d, 0);
        put_tag(&mut d, 7, 2);
        for _ in 0..2 {
            put_tag(&mut d, 9, 0);
            put_tag(&mut d, 1, 1);
            put_tag(&mut d, 0xA, 0);
        }
        put_varint(&mut d, 1);
        put_tag(&mut d, 9, 0);
        put_tag(&mut d, 0, 0);
        put_tag(&mut d, 4, 1);
        d.push(b'x');
        let packed = roundtrip(&d, 1, &[2]);
        assert_eq!(stream_count(&packed), 3);
    }

    #[test]
    fn tokenized_strings() {
        let mut d = Vec::new();
        put_tag(&mut d, 5, 4);
        put_varint(&mut d, 14); // token 7
        lit(&mut d, "ità");
        put_varint(&mut d, 1); // letterale vuoto
        put_varint(&mut d, 0); // token 0
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn dates_and_decimals() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 7);
        put_tag(&mut d, 0xB, 0);
        put_zvarint(&mut d, -5);
        put_tag(&mut d, 0xB, 1);
        put_zvarint(&mut d, 1_700_000_000_000_000);
        put_zvarint(&mut d, 60);
        put_tag(&mut d, 0xB, 2);
        put_zvarint(&mut d, -20000);
        put_tag(&mut d, 0xB, 3);
        put_varint(&mut d, 3_600_000_000);
        put_tag(&mut d, 0xC, 0);
        put_zvarint(&mut d, 12345);
        put_varint(&mut d, 2);
        put_tag(&mut d, 0xC, 0);
        put_zvarint(&mut d, -7);
        put_varint(&mut d, 0);
        put_tag(&mut d, 0xC, 1);
        put_varint(&mut d, 3);
        d.extend_from_slice(&[0xFF, 0x01, 0x02]);
        put_varint(&mut d, 2);
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn several_roots() {
        let mut d = Vec::new();
        put_tag(&mut d, 1, 1);
        put_tag(&mut d, 4, 3);
        d.extend_from_slice(b"abc");
        put_tag(&mut d, 0, 0);
        roundtrip(&d, 3, &[]);
    }

    #[test]
    fn deep_nesting_within_limit() {
        let mut d = vec![0x71; 500];
        d.push(0x00);
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn deep_nesting_over_limit_is_rejected() {
        let mut d = vec![0x71; 600];
        d.push(0x00);
        let mut packed = Vec::new();
        put_varint(&mut packed, 1);
        put_stream(&mut packed, &d);
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn shape_index_out_of_range_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 1);
        put_stream(&mut packed, &[0x90]);
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadIndex)));
    }

    #[test]
    fn stream_count_mismatch_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &[0x01]);
        put_stream(&mut packed, &[]);
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn unconsumed_stream_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 1);
        put_stream(&mut packed, &[0x01, 0x02]);
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn trailing_bytes_are_rejected() {
        let mut packed = pack(&[0x01], 1, &[]);
        packed.push(0);
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn truncations_and_flips_never_panic() {
        let d = shapes_sample();
        let packed = pack(&d, 1, SHAPES);
        for n in 0..packed.len() {
            let _ = unpack(&packed[..n], 1, SHAPES);
        }
        for i in 0..packed.len() {
            for x in [0x01u8, 0x80, 0xFF] {
                let mut p = packed.clone();
                p[i] ^= x;
                let _ = unpack(&p, 1, SHAPES);
            }
        }
    }
}
