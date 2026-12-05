//! Decoder (SPEC §4–§8).
use crate::value::{
    Date, Decimal, Error, Legend, Value, B_DELTA, B_LEGEND_COPY, B_LEGEND_PACKED, F_CRC, F_ENTROPY, F_INDEX,
    F_LEGEND_PACKED, F_RESERVED,
    MAGIC, T_BYTES, T_CONST, T_DATE, T_DEC, T_FLOAT, T_LIST, T_MAP, T_NINT, T_REF, T_SHAPE,
    T_STR, T_TSTR, T_UINT, VERSION,
};
use crate::wire::Reader;

/// Tutti i valori radice del messaggio, in ordine.
pub fn decode(bytes: &[u8]) -> Result<Vec<Value>, Error> {
    let (flags, mut global, start) = header(bytes)?;
    let end = if flags & F_INDEX != 0 { index_offset(bytes, start)? } else { bytes.len() };
    let crc = flags & F_CRC != 0;
    let mut body = Reader { buf: &bytes[..end], pos: start };
    let mut out = Vec::new();
    while body.remaining() > 0 {
        let vals = block(&mut body, &mut global, crc, flags & F_ENTROPY != 0).map_err(bad_eof)?;
        out.extend(vals);
    }
    Ok(out)
}

/// Valori radice del solo blocco `block` (da 0), tramite indice e trailer.
/// `Err(Error::BadBlock)` se il messaggio non ha indice o `block` è fuori intervallo.
pub fn decode_block(bytes: &[u8], block_no: usize) -> Result<Vec<Value>, Error> {
    let (flags, mut global, start) = header(bytes)?;
    if flags & F_INDEX == 0 {
        return Err(Error::BadBlock);
    }
    let index_at = index_offset(bytes, start)?;
    let offset = match index_entry(bytes, index_at, block_no as u64).map_err(bad_eof)? {
        Some(off) => usize::try_from(off).map_err(|_| Error::BadBlock)?,
        None => return Err(Error::BadBlock),
    };
    if offset < start || offset >= index_at {
        return Err(Error::BadBlock);
    }
    let crc = flags & F_CRC != 0;
    let mut body = Reader { buf: &bytes[..index_at], pos: offset };
    block(&mut body, &mut global, crc, flags & F_ENTROPY != 0).map_err(bad_eof)
}

/// Header (§4.1) e legenda globale. Ritorna flag, legenda e posizione dopo l'header.
fn header(bytes: &[u8]) -> Result<(u8, Legend, usize), Error> {
    let mut r = Reader::new(bytes);
    if r.take(4)? != &MAGIC[..] {
        return Err(Error::BadMagic);
    }
    let version = r.u8()?;
    if version != VERSION {
        return Err(Error::UnsupportedVersion(version));
    }
    let flags = r.u8()?;
    if flags & F_RESERVED != 0 {
        return Err(Error::ReservedFlag);
    }
    let global = legend_field(&mut r, flags & F_LEGEND_PACKED != 0)?;
    Ok((flags, global, r.pos))
}

/// Offset dell'indice letto dal trailer (§8); deve cadere tra `body_start` e il trailer.
fn index_offset(bytes: &[u8], body_start: usize) -> Result<usize, Error> {
    let n = bytes.len();
    if n < 8 {
        return Err(Error::Eof);
    }
    let mut t = [0u8; 8];
    t.copy_from_slice(&bytes[n - 8..]);
    let off = usize::try_from(u64::from_le_bytes(t)).map_err(|_| Error::BadBlock)?;
    if off < body_start || off > n - 8 {
        return Err(Error::BadBlock);
    }
    Ok(off)
}

/// Offset del blocco `block` letto dall'indice (§8); `None` se fuori intervallo.
fn index_entry(bytes: &[u8], at: usize, block: u64) -> Result<Option<u64>, Error> {
    let mut ir = Reader { buf: &bytes[..bytes.len() - 8], pos: at };
    let count = ir.varint()?;
    if block >= count {
        return Ok(None);
    }
    let mut found = 0;
    for i in 0..=block {
        let off = ir.varint()?;
        ir.varint()?;
        if i == block {
            found = off;
        }
    }
    Ok(Some(found))
}

/// Un blocco (§7): Δlegenda opzionale, valori radice, CRC opzionale.
/// Una copia della legenda globale sostituisce `global` da questo blocco in poi.
fn block(r: &mut Reader, global: &mut Legend, crc: bool, ent: bool) -> Result<Vec<Value>, Error> {
    let start = r.pos;
    let flags = r.u8()?;
    let packed = flags & B_LEGEND_PACKED != 0;
    if flags & B_LEGEND_COPY != 0 {
        *global = legend_field(r, packed)?;
    }
    let delta = if flags & B_DELTA != 0 {
        Some(legend_field(r, packed)?)
    } else {
        None
    };
    let count = r.varint()?;
    let n = r.varint()?;
    let data = take64(r, n)?;
    if crc {
        let end = r.pos;
        let mut sum = [0u8; 4];
        sum.copy_from_slice(r.take(4)?);
        if u32::from_le_bytes(sum) != crc32c::crc32c(&r.buf[start..end]) {
            return Err(Error::Crc);
        }
    }
    let empty = Legend::default();
    let scope = Scope { g: &*global, d: delta.as_ref().unwrap_or(&empty) };
    // Livello 4 (§7.1): i valori si costruiscono direttamente dalle colonne.
    if ent {
        let lens: Vec<usize> = scope.g.shapes.iter().chain(scope.d.shapes.iter()).map(|s| s.len()).collect();
        return crate::entropy::unpack_values(data, count, &lens, &scope);
    }
    let mut dr = Reader::new(data);
    let mut out = Vec::with_capacity(cap(count, &dr));
    for _ in 0..count {
        out.push(value(&mut dr, &scope)?);
    }
    if dr.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    Ok(out)
}

/// Spazio degli indici (§5.5): la globale, poi la Δlegenda del blocco.
pub(crate) struct Scope<'a> {
    g: &'a Legend,
    d: &'a Legend,
}

impl Scope<'_> {
    pub(crate) fn get_key(&self, i: u64) -> Result<&str, Error> {
        pick(self.g.keys.as_slice(), self.d.keys.as_slice(), i)
            .map(String::as_str)
            .ok_or(Error::BadIndex)
    }
    pub(crate) fn get_shape(&self, i: u64) -> Result<&[u32], Error> {
        pick(self.g.shapes.as_slice(), self.d.shapes.as_slice(), i)
            .map(Vec::as_slice)
            .ok_or(Error::BadIndex)
    }
    fn get_value(&self, i: u64) -> Result<&Value, Error> {
        pick(self.g.values.as_slice(), self.d.values.as_slice(), i).ok_or(Error::BadIndex)
    }
    fn get_token(&self, i: u64) -> Result<&[u8], Error> {
        pick(self.g.tokens.as_slice(), self.d.tokens.as_slice(), i)
            .map(Vec::as_slice)
            .ok_or(Error::BadIndex)
    }
}

fn pick<'b, T>(g: &'b [T], d: &'b [T], i: u64) -> Option<&'b T> {
    let n = g.len() as u64;
    if i < n {
        g.get(i as usize)
    } else {
        usize::try_from(i - n).ok().and_then(|j| d.get(j))
    }
}

/// Un valore del corpo (§6).
/// Annidamento massimo accettato (SPEC §7.1, limiti del decoder).
pub const MAX_DEPTH: usize = 512;

fn value(r: &mut Reader, s: &Scope) -> Result<Value, Error> {
    value_at(r, s, 0)
}

pub(crate) fn value_at(r: &mut Reader, s: &Scope, depth: usize) -> Result<Value, Error> {
    if depth > MAX_DEPTH {
        return Err(Error::BadBlock);
    }
    let (ty, low) = r.tag()?;
    match ty {
        T_LIST => {
            let n = r.param(low)?;
            let mut items = Vec::with_capacity(cap(n, r));
            for _ in 0..n {
                items.push(value_at(r, s, depth + 1)?);
            }
            Ok(Value::List(items))
        }
        T_MAP => {
            let n = r.param(low)?;
            let mut pairs = Vec::with_capacity(cap(n, r));
            for _ in 0..n {
                let k = r.varint()?;
                let key = s.get_key(k)?.to_owned();
                pairs.push((key, value_at(r, s, depth + 1)?));
            }
            Ok(Value::Map(pairs))
        }
        T_SHAPE => {
            let i = r.param(low)?;
            let shape = s.get_shape(i)?;
            let mut pairs = Vec::with_capacity(shape.len());
            for &k in shape {
                let key = s.get_key(k as u64)?.to_owned();
                pairs.push((key, value_at(r, s, depth + 1)?));
            }
            Ok(Value::Map(pairs))
        }
        T_REF => {
            let i = r.param(low)?;
            Ok(s.get_value(i)?.clone())
        }
        T_TSTR => {
            let n = r.param(low)?;
            let mut buf = Vec::new();
            for _ in 0..n {
                let p = r.varint()?;
                if p % 2 == 0 {
                    buf.extend_from_slice(s.get_token(p / 2)?);
                } else {
                    buf.extend_from_slice(take64(r, (p - 1) / 2)?);
                }
            }
            String::from_utf8(buf).map(Value::Str).map_err(|_| Error::BadUtf8)
        }
        T_CONST | T_UINT | T_NINT | T_FLOAT | T_STR | T_BYTES | T_DATE | T_DEC => {
            scalar(r, ty, low)
        }
        _ => Err(Error::BadTag(ty << 4 | low)),
    }
}

/// Valori senza riferimenti alla legenda: usati anche nella sezione valori (§5.3).
fn scalar(r: &mut Reader, ty: u8, low: u8) -> Result<Value, Error> {
    let tag = ty << 4 | low;
    match ty {
        T_CONST => match low {
            0 => Ok(Value::Null),
            1 => Ok(Value::Bool(false)),
            2 => Ok(Value::Bool(true)),
            _ => Err(Error::BadTag(tag)),
        },
        T_UINT => {
            let n = r.param(low)?;
            if n > i64::MAX as u64 {
                return Err(Error::BadVarint);
            }
            Ok(Value::Int(n as i64))
        }
        T_NINT => {
            let n = r.param(low)?;
            if n > i64::MAX as u64 {
                return Err(Error::BadVarint);
            }
            Ok(Value::Int(-1 - n as i64))
        }
        T_FLOAT => match low {
            0 => {
                let mut a = [0u8; 4];
                a.copy_from_slice(r.take(4)?);
                Ok(Value::Float(f32::from_le_bytes(a) as f64))
            }
            1 => {
                let mut a = [0u8; 8];
                a.copy_from_slice(r.take(8)?);
                Ok(Value::Float(f64::from_le_bytes(a)))
            }
            2 => {
                let m = r.zvarint()?;
                let s = r.u8()?;
                crate::wire::dec_float_value(m, s).map(Value::Float).ok_or(Error::BadTag(tag))
            }
            _ => Err(Error::BadTag(tag)),
        },
        T_STR => {
            let n = r.param(low)?;
            let b = take64(r, n)?;
            String::from_utf8(b.to_vec()).map(Value::Str).map_err(|_| Error::BadUtf8)
        }
        T_BYTES => {
            let n = r.param(low)?;
            Ok(Value::Bytes(take64(r, n)?.to_vec()))
        }
        T_DATE => {
            let sub = r.param(low)?;
            match sub {
                0 => Ok(Value::Date(Date::Timestamp(r.zvarint()?))),
                1 => {
                    let micros = r.zvarint()?;
                    let offset_min = i32::try_from(r.zvarint()?).map_err(|_| Error::BadVarint)?;
                    Ok(Value::Date(Date::TimestampTz { micros, offset_min }))
                }
                2 => {
                    let day = i32::try_from(r.zvarint()?).map_err(|_| Error::BadVarint)?;
                    Ok(Value::Date(Date::Day(day)))
                }
                3 => Ok(Value::Date(Date::Time(r.varint()?))),
                _ => Err(Error::BadTag(tag)),
            }
        }
        T_DEC => {
            let sub = r.param(low)?;
            match sub {
                0 => {
                    let mantissa = r.zvarint()? as i128;
                    let scale = read_scale(r)?;
                    Ok(Value::Decimal(Decimal { mantissa, scale }))
                }
                1 => {
                    let n = r.varint()?;
                    if n > 16 {
                        return Err(Error::BadTag(tag));
                    }
                    let b = r.take(n as usize)?;
                    // Complemento a due: si parte dal segno del primo byte e si scorre big-endian.
                    let mut mantissa: i128 = if b.first().map_or(false, |x| x & 0x80 != 0) { -1 } else { 0 };
                    for &x in b {
                        mantissa = (mantissa << 8) | x as i128;
                    }
                    let scale = read_scale(r)?;
                    Ok(Value::Decimal(Decimal { mantissa, scale }))
                }
                _ => Err(Error::BadTag(tag)),
            }
        }
        _ => Err(Error::BadTag(tag)),
    }
}

fn read_scale(r: &mut Reader) -> Result<u32, Error> {
    u32::try_from(r.varint()?).map_err(|_| Error::BadVarint)
}

/// Campo legenda (§4.1, §7): lunghezza e byte. `packed` = forma impacchettata (§5.7):
/// due flussi, il testo di chiavi e token e il resto della legenda.
fn legend_field(r: &mut Reader, packed: bool) -> Result<Legend, Error> {
    let n = r.varint()?;
    let body = take64(r, n)?;
    if !packed {
        return legend_bytes(body);
    }
    let mut pr = Reader::new(body);
    let mut hist = Vec::new();
    let text = crate::huffman::read_stream(&mut pr, &mut hist)?;
    let structure = crate::huffman::read_stream(&mut pr, &mut hist)?;
    let (mut tr, mut sr) = (Reader::new(&hist[text]), Reader::new(&hist[structure]));
    let legend = read_legend(&mut sr, Some(&mut tr))?;
    if pr.remaining() + tr.remaining() + sr.remaining() != 0 {
        return Err(Error::BadBlock);
    }
    Ok(legend)
}

/// Legenda (§5): quattro sezioni in ordine. Lunghezza 0 = legenda vuota.
fn legend_bytes(s: &[u8]) -> Result<Legend, Error> {
    if s.is_empty() {
        return Ok(Legend::default());
    }
    read_legend(&mut Reader::new(s), None)
}

/// Con `text`, i byte di chiavi e token si leggono da lì invece che da `r`.
fn read_legend<'a>(r: &mut Reader<'a>, mut text: Option<&mut Reader<'a>>) -> Result<Legend, Error> {
    let nk = r.varint()?;
    let mut keys = Vec::with_capacity(cap(nk, r));
    for _ in 0..nk {
        let n = r.varint()?;
        let b = take64(text.as_deref_mut().unwrap_or(r), n)?;
        keys.push(String::from_utf8(b.to_vec()).map_err(|_| Error::BadUtf8)?);
    }
    let ns = r.varint()?;
    let mut shapes = Vec::with_capacity(cap(ns, r));
    for _ in 0..ns {
        let nsk = r.varint()?;
        let mut shape = Vec::with_capacity(cap(nsk, r));
        for _ in 0..nsk {
            let i = r.varint()?;
            shape.push(u32::try_from(i).map_err(|_| Error::BadIndex)?);
        }
        shapes.push(shape);
    }
    let nv = r.varint()?;
    let mut values = Vec::with_capacity(cap(nv, r));
    for _ in 0..nv {
        let (ty, low) = r.tag()?;
        match ty {
            T_CONST | T_UINT | T_NINT | T_FLOAT | T_STR | T_BYTES | T_DATE | T_DEC => {
                values.push(scalar(r, ty, low)?)
            }
            _ => return Err(Error::BadTag(ty << 4 | low)),
        }
    }
    let nt = r.varint()?;
    let mut tokens = Vec::with_capacity(cap(nt, r));
    for _ in 0..nt {
        let n = r.varint()?;
        tokens.push(take64(text.as_deref_mut().unwrap_or(r), n)?.to_vec());
    }
    Ok(Legend { keys, shapes, values, tokens })
}

/// Errore di fine dati dentro un blocco: il blocco è troncato o sfora i suoi dati.
fn bad_eof(e: Error) -> Error {
    if e == Error::Eof { Error::BadBlock } else { e }
}

/// Capacità di prealloc: mai più degli byte rimanenti (input corrotto).
fn cap(n: u64, r: &Reader) -> usize {
    n.min(r.remaining() as u64) as usize
}

fn take64<'a>(r: &mut Reader<'a>, n: u64) -> Result<&'a [u8], Error> {
    let n = usize::try_from(n).map_err(|_| Error::Eof)?;
    r.take(n)
}

#[cfg(test)]
mod limiti {
    #[test]
    fn annidamento_eccessivo_rifiutato() {
        use crate::{encode, EncodeOptions, Value};
        let mut v = Value::Null;
        for _ in 0..600 { v = Value::List(vec![v]); }
        let bytes = encode(&[v], &EncodeOptions::default());
        assert!(super::decode(&bytes).is_err());
        let mut ok = Value::Null;
        for _ in 0..500 { ok = Value::List(vec![ok]); }
        let bytes = encode(&[ok.clone()], &EncodeOptions::default());
        assert_eq!(super::decode(&bytes).unwrap(), vec![ok]);
    }
}
