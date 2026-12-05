//! Livello 4 (SPEC §7.1): dati di blocco in colonne, ogni colonna codificata con `huffman`.
//! I numeri (int, date UTC, float) seguono le regole di delta e piani di byte.
use crate::huffman::{put_stream, read_stream, total_len};
use crate::value::{Error, PARAM_EXT};
use crate::wire::{put_tag, put_varint, put_zvarint, Reader};

mod build;
pub(crate) use build::unpack_values;

/// Profondità massima di annidamento dei valori.
const MAX_DEPTH: usize = 512;

/// Marcatore del delta di un int (tag `D0`) e di una data UTC (tag `D1`), solo nei dati impacchettati.
const MARK_INT: u8 = 0xD0;
const MARK_DATE: u8 = 0xD1;

/// Sorgente dei byte percorsi dalla grammatica. In compressione `get` legge da `data` e
/// `put` scrive nel flusso indicato; in decompressione `get` legge dal flusso indicato e
/// `put` scrive in uscita (il flusso indicato è ignorato da chi scrive in uscita).
trait Sink {
    /// `true` in compressione: i numeri si leggono da `data` e si scrivono come delta.
    const PACKING: bool;
    fn get(&mut self, stream: usize) -> Result<u8, Error>;
    fn put(&mut self, stream: usize, b: u8);
    /// `n` byte dal flusso `stream` all'uscita (o al flusso), in blocco.
    fn copy(&mut self, stream: usize, n: usize) -> Result<(), Error>;
}

struct PackSink<'a> {
    data: &'a [u8],
    pos: usize,
    streams: Vec<Vec<u8>>,
    /// ordine delle scritture nei flussi ancora sotto `MERGE_BELOW`: (flusso, byte), corse consecutive
    /// fuse. Basta a ricomporre il flusso comune senza ripercorrere i dati; al più `MERGE_BELOW`
    /// byte registrati per flusso.
    log: Vec<(u32, u32)>,
}

impl PackSink<'_> {
    /// Flusso `stream` pronto a ricevere `n` byte, con la scrittura registrata se è ancora piccolo.
    #[inline]
    fn target(&mut self, stream: usize, n: usize) -> &mut Vec<u8> {
        // gli id di flusso crescono di uno alla volta
        while self.streams.len() <= stream {
            self.streams.push(Vec::new());
        }
        if self.streams[stream].len() < MERGE_BELOW {
            match self.log.last_mut() {
                Some((s, len)) if *s as usize == stream => *len += n as u32,
                _ => self.log.push((stream as u32, n as u32)),
            }
        }
        &mut self.streams[stream]
    }
}

impl Sink for PackSink<'_> {
    const PACKING: bool = true;

    fn get(&mut self, _stream: usize) -> Result<u8, Error> {
        // i dati vengono dal nostro encoder: se finiscono prima, sono malformati
        let b = *self.data.get(self.pos).expect("entropy::pack: dati troncati");
        self.pos += 1;
        Ok(b)
    }

    fn put(&mut self, stream: usize, b: u8) {
        self.target(stream, 1).push(b);
    }
    fn copy(&mut self, stream: usize, n: usize) -> Result<(), Error> {
        let src = self.data.get(self.pos..self.pos + n).expect("dati troncati");
        self.target(stream, n).extend_from_slice(src);
        self.pos += n;
        Ok(())
    }
}

struct UnpackSink {
    /// storia del blocco: tutti i flussi fisici decodificati, uno dopo l'altro
    hist: Vec<u8>,
    /// parte ancora da leggere di ogni flusso fisico dentro `hist`
    streams: Vec<std::ops::Range<usize>>,
    /// flusso logico → fisico; vuota = identità
    map: Vec<usize>,
    out: Vec<u8>,
}

impl Sink for UnpackSink {
    const PACKING: bool = false;

    fn get(&mut self, stream: usize) -> Result<u8, Error> {
        let stream = if self.map.is_empty() { stream } else { *self.map.get(stream).ok_or(Error::BadBlock)? };
        let s = self.streams.get_mut(stream).ok_or(Error::BadBlock)?;
        let i = s.next().ok_or(Error::Eof)?;
        Ok(self.hist[i])
    }

    fn put(&mut self, _stream: usize, b: u8) {
        self.out.push(b);
    }

    fn copy(&mut self, stream: usize, n: usize) -> Result<(), Error> {
        let stream = if self.map.is_empty() { stream } else { *self.map.get(stream).ok_or(Error::BadBlock)? };
        let s = self.streams.get_mut(stream).ok_or(Error::BadBlock)?;
        if s.len() < n {
            return Err(Error::Eof);
        }
        self.out.extend_from_slice(&self.hist[s.start..s.start + n]);
        s.start += n;
        Ok(())
    }
}

/// Come `put_zvarint`, ma su un buffer in stack: (byte, lunghezza).
fn zvarint_stack(v: i64) -> ([u8; 10], usize) {
    let mut z = ((v << 1) ^ (v >> 63)) as u64;
    let (mut buf, mut n) = ([0u8; 10], 0);
    while z >= 0x80 {
        buf[n] = z as u8 | 0x80;
        n += 1;
        z >>= 7;
    }
    buf[n] = z as u8;
    (buf, n + 1)
}

/// Inverso dello zigzag usato da `put_zvarint`.
fn unzigzag(z: u64) -> i64 {
    ((z >> 1) as i64) ^ -((z & 1) as i64)
}

/// Ultimo valore di ogni flusso, indicizzato per id di flusso (denso); assente = `0`.
#[derive(Default)]
struct Prec(Vec<i64>);

impl Prec {
    #[inline]
    fn get(&self, s: usize) -> i64 {
        self.0.get(s).copied().unwrap_or(0)
    }

    #[inline]
    fn set(&mut self, s: usize, v: i64) {
        if s >= self.0.len() {
            self.0.resize(s + 1, 0);
        }
        self.0[s] = v;
    }
}

/// Percorre la grammatica di §6 per `roots` valori radice, assegnando le colonne di §7.1.
/// È l'unica logica di pack e unpack: ogni byte passa da `Sink`.
struct Walker<'a, S> {
    sink: S,
    shape_lens: &'a [usize],
    /// colonna di ogni coppia (forma, campo): `cols[s][i]`, `u32::MAX` = non ancora assegnata
    cols: Vec<Vec<u32>>,
    /// flusso piano di ogni coppia (flusso, posizione del byte)
    /// indicizzato per flusso; `u32::MAX` = piano non ancora assegnato. k < 10 (zvarint) o < 8 (float)
    planes: Vec<[u32; 10]>,
    /// ultimo int di ogni flusso (§7.1), `0` all'inizio del blocco
    prec_int: Prec,
    /// ultima data UTC di ogni flusso (§7.1), `0` all'inizio del blocco
    prec_date: Prec,
    /// ultima mantissa di float decimale di ogni flusso (§7.1), `0` all'inizio del blocco
    prec_dec: Prec,
    /// primo id libero: il flusso 0 esiste sempre
    next: usize,
}

impl<'a, S: Sink> Walker<'a, S> {
    fn new(sink: S, shape_lens: &'a [usize]) -> Self {
        Walker {
            sink,
            shape_lens,
            cols: Vec::new(),
            planes: Vec::new(),
            prec_int: Prec::default(),
            prec_date: Prec::default(),
            prec_dec: Prec::default(),
            next: 1,
        }
    }

    fn roots(&mut self, roots: u64) -> Result<(), Error> {
        for _ in 0..roots {
            self.value(0, 0)?;
        }
        Ok(())
    }

    /// Colonna del campo `i` della forma `s`: assegnata alla prima comparsa nella percorsa.
    fn column(&mut self, s: usize, i: usize) -> usize {
        if s >= self.cols.len() {
            self.cols.resize_with(s + 1, Vec::new);
        }
        let row = &mut self.cols[s];
        if row.is_empty() {
            row.resize(self.shape_lens[s], u32::MAX);
        }
        let e = row[i];
        if e != u32::MAX {
            return e as usize;
        }
        let id = self.next;
        row[i] = id as u32;
        self.next += 1;
        id
    }

    /// Flusso piano del byte `k` del flusso `s`: assegnato alla prima comparsa, come le colonne.
    fn plane(&mut self, s: usize, k: usize) -> usize {
        if s >= self.planes.len() {
            self.planes.resize(s + 1, [u32::MAX; 10]);
        }
        let e = self.planes[s][k];
        if e != u32::MAX {
            return e as usize;
        }
        let id = self.next;
        self.planes[s][k] = id as u32;
        self.next += 1;
        id
    }

    /// Varint LEB128 letto dal flusso; con `copy` ogni byte passa anche in uscita.
    fn varint(&mut self, stream: usize, copy: bool) -> Result<u64, Error> {
        let mut v: u64 = 0;
        for i in 0..10 {
            let b = self.sink.get(stream)?;
            if copy {
                self.sink.put(stream, b);
            }
            v |= ((b & 0x7F) as u64) << (7 * i);
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(Error::BadVarint)
    }

    /// Parametro del tag: diretto se < 15, altrimenti varint.
    fn param(&mut self, stream: usize, low: u8, copy: bool) -> Result<u64, Error> {
        if low < PARAM_EXT { Ok(low as u64) } else { self.varint(stream, copy) }
    }

    /// `n` byte di payload (stringhe, bytes, mantissa), copiati nel flusso.
    fn payload(&mut self, stream: usize, n: u64) -> Result<(), Error> {
        let n = usize::try_from(n).map_err(|_| Error::BadBlock)?;
        self.sink.copy(stream, n)
    }

    /// Scrive in uscita (decompressione) o nel flusso (compressione) il tag minimo di §6.
    fn emit_tag(&mut self, stream: usize, ty: u8, n: u64) {
        let mut buf = Vec::new();
        put_tag(&mut buf, ty, n);
        self.put_all(stream, &buf);
    }

    fn put_all(&mut self, stream: usize, buf: &[u8]) {
        for &b in buf {
            self.sink.put(stream, b);
        }
    }

    /// Compressione: scrive il marcatore seguito dal delta come zvarint, i cui byte vanno ai piani.
    fn put_delta(&mut self, stream: usize, marker: u8, delta: i64) {
        self.sink.put(stream, marker);
        let (buf, nb) = zvarint_stack(delta);
        for (k, &b) in buf[..nb].iter().enumerate() {
            let p = self.plane(stream, k);
            self.sink.put(p, b);
        }
    }

    /// Decompressione: legge il delta dai piani del flusso, byte `k` dal piano `p(stream, k)`.
    fn read_delta(&mut self, stream: usize) -> Result<i64, Error> {
        let mut z: u64 = 0;
        for k in 0..10 {
            let p = self.plane(stream, k);
            let b = self.sink.get(p)?;
            z |= ((b & 0x7F) as u64) << (7 * k);
            if b & 0x80 == 0 {
                return Ok(unzigzag(z));
            }
        }
        Err(Error::BadVarint)
    }

    /// Compressione: int (tag `1x`/`2x`). Se il valore sta in i64 va come delta,
    /// altrimenti resta con la codifica originale. Decompressione: int grezzo.
    fn int(&mut self, stream: usize, ty: u8, low: u8) -> Result<(), Error> {
        let n = self.param(stream, low, false)?;
        if !S::PACKING {
            self.emit_tag(stream, ty, n);
            return Ok(());
        }
        match (ty, i64::try_from(n)) {
            (1, Ok(v)) => self.int_delta(stream, v),
            (2, Ok(x)) => self.int_delta(stream, !x),
            _ => self.emit_tag(stream, ty, n),
        }
        Ok(())
    }

    /// Compressione: int come delta rispetto all'ultimo int del flusso.
    fn int_delta(&mut self, stream: usize, v: i64) {
        let prec = self.prec_int.get(stream);
        self.prec_int.set(stream, v);
        self.put_delta(stream, MARK_INT, v.wrapping_sub(prec));
    }

    /// Compressione: data istante UTC (`B0`) come delta in microsecondi.
    fn date_utc(&mut self, stream: usize) -> Result<(), Error> {
        let us = unzigzag(self.varint(stream, false)?);
        let prec = self.prec_date.get(stream);
        self.prec_date.set(stream, us);
        self.put_delta(stream, MARK_DATE, us.wrapping_sub(prec));
        Ok(())
    }

    /// Decompressione: ricostruisce int (`D0`) o data UTC (`D1`) e li riscrive in §6 minimo.
    fn marker(&mut self, stream: usize, tag: u8) -> Result<(), Error> {
        match tag & 0x0F {
            0 => {
                let delta = self.read_delta(stream)?;
                let prec = self.prec_int.get(stream);
                let v = prec.wrapping_add(delta);
                self.prec_int.set(stream, v);
                if v >= 0 {
                    self.emit_tag(stream, 1, v as u64);
                } else {
                    self.emit_tag(stream, 2, (!v) as u64);
                }
            }
            1 => {
                let delta = self.read_delta(stream)?;
                let prec = self.prec_date.get(stream);
                let us = prec.wrapping_add(delta);
                self.prec_date.set(stream, us);
                self.sink.put(stream, 0xB0);
                let mut buf = Vec::new();
                put_zvarint(&mut buf, us);
                self.put_all(stream, &buf);
            }
            _ => return Err(Error::BadTag(tag)),
        }
        Ok(())
    }

    /// Float decimale (`32`): tag e scala nel flusso, mantissa come delta nei piani.
    fn dec_float(&mut self, stream: usize, tag: u8) -> Result<(), Error> {
        self.sink.put(stream, tag);
        let prec = self.prec_dec.get(stream);
        if S::PACKING {
            let m = unzigzag(self.varint(stream, false)?);
            let s = self.sink.get(stream)?;
            self.sink.put(stream, s);
            self.prec_dec.set(stream, m);
            let (buf, nb) = zvarint_stack(m.wrapping_sub(prec));
            for (k, &b) in buf[..nb].iter().enumerate() {
                let p = self.plane(stream, k);
                self.sink.put(p, b);
            }
        } else {
            let s = self.sink.get(stream)?;
            let m = prec.wrapping_add(self.read_delta(stream)?);
            self.prec_dec.set(stream, m);
            let mut buf = Vec::new();
            put_zvarint(&mut buf, m);
            buf.push(s);
            self.put_all(stream, &buf);
        }
        Ok(())
    }

    /// Un valore (§6). `stream` è il flusso corrente, `depth` il livello di annidamento.
    fn value(&mut self, stream: usize, depth: usize) -> Result<(), Error> {
        if depth > MAX_DEPTH {
            return Err(Error::BadBlock);
        }
        let tag = self.sink.get(stream)?;
        let (ty, low) = (tag >> 4, tag & 0x0F);
        // numeri: il tag scritto dipende dal verso, lo gestisce il ramo
        match ty {
            0x1 | 0x2 => return self.int(stream, ty, low),
            0xB if low == 0 && S::PACKING => return self.date_utc(stream),
            0xD if !S::PACKING => return self.marker(stream, tag),
            0x3 if low == 2 => return self.dec_float(stream, tag),
            _ => {}
        }
        // gli altri tag passano nel flusso così come sono
        self.sink.put(stream, tag);
        match ty {
            // costanti: null, false, true
            0x0 if low <= 2 => {}
            // float: il payload va nei piani, byte k nel piano p(S, k)
            0x3 if low <= 1 => {
                let n = if low == 0 { 4 } else { 8 };
                for k in 0..n {
                    let p = self.plane(stream, k);
                    let b = self.sink.get(p)?;
                    self.sink.put(p, b);
                }
            }
            // string letterale e bytes
            0x4 | 0x6 => {
                let n = self.param(stream, low, true)?;
                self.payload(stream, n)?;
            }
            // string tokenizzata: parti token (pari) o letterale (dispari)
            0x5 => {
                let parts = self.param(stream, low, true)?;
                for _ in 0..parts {
                    let p = self.varint(stream, true)?;
                    if p & 1 == 1 {
                        self.payload(stream, (p - 1) / 2)?;
                    }
                }
            }
            // list
            0x7 => {
                let n = self.param(stream, low, true)?;
                for _ in 0..n {
                    self.value(stream, depth + 1)?;
                }
            }
            // map libera: indice chiave e valore
            0x8 => {
                let n = self.param(stream, low, true)?;
                for _ in 0..n {
                    self.varint(stream, true)?;
                    self.value(stream, depth + 1)?;
                }
            }
            // oggetto con forma: ogni campo va nella sua colonna
            0x9 => {
                let s = self.param(stream, low, true)?;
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
                self.param(stream, low, true)?;
            }
            // date: zvarint/varint, con 1 o 2 numeri a seconda del sottotipo
            0xB => {
                let n = match low {
                    0 | 2 | 3 => 1,
                    1 => 2,
                    _ => return Err(Error::BadTag(tag)),
                };
                for _ in 0..n {
                    self.varint(stream, true)?;
                }
            }
            // decimal: mantissa (zvarint o byte) e scala
            0xC => match low {
                0 => {
                    self.varint(stream, true)?;
                    self.varint(stream, true)?;
                }
                1 => {
                    let n = self.varint(stream, true)?;
                    self.payload(stream, n)?;
                    self.varint(stream, true)?;
                }
                _ => return Err(Error::BadTag(tag)),
            },
            _ => return Err(Error::BadTag(tag)),
        }
        Ok(())
    }
}

/// Flussi logici più corti di così vanno nel flusso comune (§7.1, non normativo).
const MERGE_BELOW: usize = 8192;

/// Percorre i dati e li distribuisce nei flussi; `map` vuota = flussi logici.
/// Restituisce i flussi logici, il loro numero e il registro delle scritture (vedi `PackSink::log`).
fn route(data: &[u8], roots: u64, shape_lens: &[usize]) -> (Vec<Vec<u8>>, usize, Vec<(u32, u32)>) {
    let sink = PackSink { data, pos: 0, streams: vec![Vec::new()], log: Vec::new() };
    let mut w = Walker::new(sink, shape_lens);
    w.roots(roots).expect("entropy::pack: dati malformati");
    assert_eq!(w.sink.pos, data.len(), "entropy::pack: byte residui");
    (w.sink.streams, w.next, w.sink.log)
}

/// Impacchetta i dati di un blocco (§6) contenente `roots` valori radice.
/// `shape_lens[s]` = numero di campi della forma `s` nello spazio di indici combinato (globale + Δ).
pub fn pack(data: &[u8], roots: u64, shape_lens: &[usize]) -> Vec<u8> {
    let (mut logical, count, log) = route(data, roots, shape_lens);
    logical.resize(count, Vec::new());
    let merged: Vec<bool> = logical.iter().map(|s| s.len() < MERGE_BELOW).collect();
    let k = merged.iter().filter(|&&m| m).count();
    let mut out = Vec::new();
    let streams = if k >= 2 {
        put_varint(&mut out, (count as u64) << 1 | 1);
        let mut bits = vec![0u8; count.div_ceil(8)];
        let common = count - k;
        for (i, &m) in merged.iter().enumerate() {
            if m {
                bits[i / 8] |= 1 << (i % 8);
            }
        }
        out.extend_from_slice(&bits);
        // flusso comune: i byte dei flussi uniti nell'ordine in cui sono stati scritti
        let mut shared = Vec::with_capacity(merged.iter().zip(&logical).filter(|(m, _)| **m).map(|(_, s)| s.len()).sum());
        let mut cursor = vec![0usize; count];
        for &(s, n) in &log {
            let (s, n) = (s as usize, n as usize);
            if merged[s] {
                shared.extend_from_slice(&logical[s][cursor[s]..cursor[s] + n]);
                cursor[s] += n;
            }
        }
        let mut phys: Vec<Vec<u8>> = logical.into_iter().zip(&merged).filter(|(_, m)| !**m).map(|(s, _)| s).collect();
        debug_assert_eq!(phys.len(), common);
        phys.push(shared);
        phys
    } else {
        put_varint(&mut out, (count as u64) << 1);
        logical
    };
    let mut lz = crate::lz::LzEncoder::with_size(streams.iter().map(Vec::len).sum());
    for s in &streams {
        put_stream(&mut out, s, &mut lz);
    }
    out
}

/// Inverso di `pack`: restituisce esattamente i byte originali dei dati.
pub fn unpack(packed: &[u8], roots: u64, shape_lens: &[usize]) -> Result<Vec<u8>, Error> {
    let (mut sink, count) = open(packed)?;
    sink.out.reserve(packed.len() * 3);
    let mut w = Walker::new(sink, shape_lens);
    w.roots(roots)?;
    check_consumed(&w, count)?;
    Ok(w.sink.out)
}

/// Ogni flusso consumato per intero, e tanti flussi logici quanti ne usa la grammatica.
fn check_consumed(w: &Walker<'_, UnpackSink>, count: usize) -> Result<(), Error> {
    if w.next != count || w.sink.streams.iter().any(|s| !s.is_empty()) {
        return Err(Error::BadBlock);
    }
    Ok(())
}

/// Legge intestazione, mappa e flussi fisici: restituisce la sorgente pronta e il numero di flussi logici.
fn open(packed: &[u8]) -> Result<(UnpackSink, usize), Error> {
    let mut r = Reader::new(packed);
    let head = r.varint()?;
    let count = usize::try_from(head >> 1).map_err(|_| Error::BadBlock)?;
    let mut map = Vec::new();
    let physical = if head & 1 == 1 {
        let bits = r.take(count.checked_add(7).ok_or(Error::BadBlock)? / 8)?;
        let mut next = 0;
        for i in 0..count {
            if bits[i / 8] >> (i % 8) & 1 == 0 {
                map.push(next);
                next += 1;
            } else {
                map.push(usize::MAX);
            }
        }
        let k = count - next;
        let padding = if count % 8 == 0 { 0 } else { bits[count / 8] >> (count % 8) };
        if k == 0 || padding != 0 {
            return Err(Error::BadBlock);
        }
        for m in map.iter_mut().filter(|m| **m == usize::MAX) {
            *m = next;
        }
        next + 1
    } else {
        count
    };
    let rest = &packed[packed.len() - r.remaining()..];
    let mut streams = Vec::with_capacity(physical.min(rest.len()));
    let mut hist = Vec::with_capacity(total_len(rest, physical).unwrap_or(0));
    for _ in 0..physical {
        streams.push(read_stream(&mut r, &mut hist)?);
    }
    if r.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    Ok((UnpackSink { hist, streams, map, out: Vec::new() }, count))
}

#[cfg(test)]
mod tests {

    #[test]
    fn zvarint_stack_matches_put_zvarint() {
        for v in [0i64, 1, -1, 63, -64, 64, 1 << 40, -(1 << 40), i64::MAX, i64::MIN] {
            let mut want = Vec::new();
            put_zvarint(&mut want, v);
            let (buf, n) = zvarint_stack(v);
            assert_eq!(&buf[..n], &want[..]);
        }
    }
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
        Reader::new(packed).varint().unwrap() >> 1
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

    /// Int, date UTC, float e decimal in una lista di 4 valori.
    fn numeric_sample() -> Vec<u8> {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 4);
        put_tag(&mut d, 1, 1000);
        put_tag(&mut d, 2, 5);
        put_tag(&mut d, 0xB, 0);
        put_zvarint(&mut d, 1_700_000_000_000_000);
        put_tag(&mut d, 3, 1);
        d.extend_from_slice(&0x7FF8_0000_0000_1234u64.to_le_bytes());
        d
    }

    #[test]
    fn empty() {
        let packed = roundtrip(&[], 0, &[]);
        assert_eq!(packed, vec![2, 0, 0]);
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
        // flusso 0, poi piani (0,0)…(0,7) per i delta degli int e i payload dei float
        assert_eq!(stream_count(&packed), 9);
    }

    #[test]
    fn shapes_nested_columns() {
        let d = shapes_sample();
        let packed = roundtrip(&d, 1, SHAPES);
        // flusso 0, colonne (0,0) (0,1) (0,2) (1,0) (1,1), piani dei delta di (0,0) e (1,0)
        assert_eq!(stream_count(&packed), 8);
    }

    #[test]
    fn shape_index_above_15() {
        let mut shapes = vec![0usize; 15];
        shapes.push(1);
        let mut d = Vec::new();
        put_tag(&mut d, 9, 15);
        put_tag(&mut d, 1, 3);
        let packed = roundtrip(&d, 1, &shapes);
        // flusso 0, colonna del campo, piano del delta
        assert_eq!(stream_count(&packed), 3);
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
        // flusso 0, due colonne, piano del delta della prima colonna
        assert_eq!(stream_count(&packed), 4);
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
    fn utc_dates_roundtrip() {
        let mut d = Vec::new();
        for us in [0i64, 1_700_000_000_000_000, -5, 1_700_000_000_000_001, i64::MIN, i64::MAX] {
            put_tag(&mut d, 0xB, 0);
            put_zvarint(&mut d, us);
        }
        roundtrip(&d, 6, &[]);
    }

    #[test]
    fn int_extremes_roundtrip() {
        let mut d = Vec::new();
        put_tag(&mut d, 1, i64::MAX as u64);
        put_tag(&mut d, 2, i64::MAX as u64); // i64::MIN
        put_tag(&mut d, 1, u64::MAX); // fuori da i64: byte originali
        put_tag(&mut d, 2, u64::MAX); // -2^64: fuori da i64
        put_tag(&mut d, 1, 0);
        put_tag(&mut d, 2, 0);
        roundtrip(&d, 6, &[]);
    }

    #[test]
    fn dec_float_column_roundtrip() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 5);
        for (m, s) in [(-6561i64, 2u8), (-6560, 2), (123_456_789, 6), (0, 0), (-(1i64 << 53), 22)] {
            put_tag(&mut d, 3, 2);
            put_zvarint(&mut d, m);
            d.push(s);
        }
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn float_column_roundtrip_nan_bits() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 4);
        put_tag(&mut d, 3, 0);
        d.extend_from_slice(&f32::NAN.to_bits().to_le_bytes());
        put_tag(&mut d, 3, 1);
        d.extend_from_slice(&0x7FF8_0000_0000_1234u64.to_le_bytes());
        put_tag(&mut d, 3, 1);
        d.extend_from_slice(&f64::NEG_INFINITY.to_bits().to_le_bytes());
        put_tag(&mut d, 3, 0);
        d.extend_from_slice(&1.5f32.to_bits().to_le_bytes());
        roundtrip(&d, 1, &[]);
    }

    #[test]
    fn increasing_ids_pack_small() {
        let mut d = Vec::new();
        put_tag(&mut d, 7, 1000);
        for i in 1..=1000u64 {
            put_tag(&mut d, 9, 0);
            put_tag(&mut d, 1, i);
        }
        let packed = roundtrip(&d, 1, &[1]);
        assert!(packed.len() < 1000 * 2);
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
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &d, &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn shape_index_out_of_range_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &[0x90], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadIndex)));
    }

    #[test]
    fn stream_count_mismatch_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 4);
        put_stream(&mut packed, &[0x01], &mut crate::lz::LzEncoder::new());
        put_stream(&mut packed, &[], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn unconsumed_stream_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &[0x01, 0x02], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadBlock)));
    }

    #[test]
    fn reserved_marker_is_rejected() {
        let mut packed = Vec::new();
        put_varint(&mut packed, 2);
        put_stream(&mut packed, &[0xD2], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&packed, 1, &[]), Err(Error::BadTag(0xD2))));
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

    #[test]
    fn numeric_truncations_and_flips_never_panic() {
        let d = numeric_sample();
        let packed = roundtrip(&d, 1, &[]);
        for n in 0..packed.len() {
            let _ = unpack(&packed[..n], 1, &[]);
        }
        for i in 0..packed.len() {
            for x in [0x01u8, 0x80, 0xFF] {
                let mut p = packed.clone();
                p[i] ^= x;
                let _ = unpack(&p, 1, &[]);
            }
        }
    }

    #[test]
    fn merged_streams_roundtrip_and_bad_maps() {
        // 40 forme da un campo intero: 40 colonne piccole, quasi tutte unite nel flusso comune
        let shapes = vec![1usize; 40];
        let mut d = Vec::new();
        crate::wire::put_tag(&mut d, 0, 0); // placeholder sovrascritto sotto
        d.clear();
        crate::wire::put_tag(&mut d, 0x7, 40); // lista di 40
        for s in 0..40u64 {
            crate::wire::put_tag(&mut d, 0x9, s);
            crate::wire::put_tag(&mut d, 0x1, s * 3);
        }
        let packed = pack(&d, 1, &shapes);
        assert_eq!(Reader::new(&packed).varint().unwrap() & 1, 1, "unione attesa");
        assert_eq!(unpack(&packed, 1, &shapes).unwrap(), d);
        // mappa senza bit a 1, o con bit di riempimento a 1: rifiutata
        let mut bad = Vec::new();
        put_varint(&mut bad, 1 << 1 | 1);
        bad.push(0);
        put_stream(&mut bad, &[0x01], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&bad, 1, &[]), Err(Error::BadBlock)));
        let mut bad = Vec::new();
        put_varint(&mut bad, 1 << 1 | 1);
        bad.push(0b11);
        put_stream(&mut bad, &[0x01], &mut crate::lz::LzEncoder::new());
        assert!(matches!(unpack(&bad, 1, &[]), Err(Error::BadBlock)));
        // intestazione enorme: errore, nessuna allocazione
        let mut bad = Vec::new();
        put_varint(&mut bad, u64::MAX);
        assert!(unpack(&bad, 1, &[]).is_err());
    }
}