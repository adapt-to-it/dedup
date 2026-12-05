//! Primitive di codifica (SPEC §3): varint LEB128, zigzag, byte di tag.
use crate::value::{Error, PARAM_EXT};

pub fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

pub fn put_zvarint(out: &mut Vec<u8>, v: i64) {
    put_varint(out, ((v << 1) ^ (v >> 63)) as u64);
}

/// Potenze di 10 esatte in f64 (10^0 … 10^22).
pub const POW10: [f64; 23] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];

/// Massima mantissa di un float decimale (SPEC §6.6): 2^53, rappresentabile esattamente.
pub const DEC_FLOAT_MAX_M: u64 = 1 << 53;

/// Valore di un float decimale (SPEC §6.6). Esatto perché m e 10^s sono esatti in f64.
pub fn dec_float_value(m: i64, s: u8) -> Option<f64> {
    if m.unsigned_abs() > DEC_FLOAT_MAX_M || s as usize >= POW10.len() {
        return None;
    }
    Some(m as f64 / POW10[s as usize])
}

/// Decimale più corto che rilegge esattamente `f`: (mantissa, scala). None se non rientra in §6.6.
pub fn dec_float(f: f64) -> Option<(i64, u8)> {
    if !f.is_finite() || (f == 0.0 && f.is_sign_negative()) {
        return None;
    }
    // scala minima s con m = round(f·10^s) esatto. Per |f·10^s| < 2^41 l'errore del
    // prodotto è < 2^-11, quindi m è l'unico intero candidato; oltre, la forma decimale
    // non è più corta degli 8 byte binari e si rinuncia.
    for (s, &p) in POW10.iter().enumerate() {
        let x = f * p;
        if !(x.abs() < (1u64 << 41) as f64) {
            return None;
        }
        let m = x.round();
        if m / p == f {
            return Some((m as i64, s as u8));
        }
    }
    None
}

pub fn varint_len(v: u64) -> usize {
    (64 - (v | 1).leading_zeros() as usize + 6) / 7
}

/// Scrive il tag `ty<<4 | param`, con varint se `param >= 15`.
pub fn put_tag(out: &mut Vec<u8>, ty: u8, param: u64) {
    if param < PARAM_EXT as u64 {
        out.push(ty << 4 | param as u8);
    } else {
        out.push(ty << 4 | PARAM_EXT);
        put_varint(out, param);
    }
}

/// Byte occupati da un tag con quel parametro.
pub fn tag_len(param: u64) -> usize {
    if param < PARAM_EXT as u64 { 1 } else { 1 + varint_len(param) }
}

pub struct Reader<'a> {
    pub buf: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Reader { buf, pos: 0 }
    }
    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }
    pub fn u8(&mut self) -> Result<u8, Error> {
        let b = *self.buf.get(self.pos).ok_or(Error::Eof)?;
        self.pos += 1;
        Ok(b)
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if n > self.remaining() {
            return Err(Error::Eof);
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    pub fn varint(&mut self) -> Result<u64, Error> {
        let mut v: u64 = 0;
        for i in 0..10 {
            let b = self.u8()?;
            v |= ((b & 0x7F) as u64) << (7 * i);
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(Error::BadVarint)
    }
    pub fn zvarint(&mut self) -> Result<i64, Error> {
        let u = self.varint()?;
        Ok(((u >> 1) as i64) ^ -((u & 1) as i64))
    }
    /// Legge un byte di tag: (tipo, 4 bit bassi).
    pub fn tag(&mut self) -> Result<(u8, u8), Error> {
        let b = self.u8()?;
        Ok((b >> 4, b & 0x0F))
    }
    /// Risolve il parametro: diretto se < 15, altrimenti varint.
    pub fn param(&mut self, low: u8) -> Result<u64, Error> {
        if low < PARAM_EXT { Ok(low as u64) } else { self.varint() }
    }
}

#[cfg(test)]
mod dec_float_tests {
    use super::*;

    /// Algoritmo precedente: cifre più corte via formattazione testuale.
    fn reference(f: f64) -> Option<(i64, u8)> {
        if !f.is_finite() || (f == 0.0 && f.is_sign_negative()) {
            return None;
        }
        let txt = format!("{:e}", f);
        let (mant, exp) = txt.split_once('e')?;
        let exp: i32 = exp.parse().ok()?;
        let (mut m, mut digits) = (0i64, 0i32);
        for c in mant.bytes().filter(u8::is_ascii_digit) {
            m = m.checked_mul(10)?.checked_add((c - b'0') as i64)?;
            digits += 1;
        }
        let mut scale = digits - 1 - exp;
        while scale < 0 {
            m = m.checked_mul(10)?;
            scale += 1;
        }
        if scale >= POW10.len() as i32 {
            return None;
        }
        let m = if mant.starts_with('-') { -m } else { m };
        (dec_float_value(m, scale as u8)?.to_bits() == f.to_bits()).then_some((m, scale as u8))
    }

    #[test]
    fn fast_path_matches_reference_below_2_41() {
        let mut seed = 3u64;
        let mut next = || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); seed };
        let mut vals = vec![0.0, 1.0, -1.0, 0.1, 0.3, 100.0, 1e22, 1e-22, 123.456, -65.61361699999998, 5e-324, f64::MAX];
        for _ in 0..200_000 {
            let r = next();
            vals.push(f64::from_bits(r)); // bit casuali
            let digits = (r % 9) as i32;
            let m = ((r >> 20) % 10i64.pow(1 + (r % 12) as u32) as u64) as f64;
            vals.push(if r & 1 == 0 { m } else { -m } / 10f64.powi(digits)); // decimali brevi
        }
        for f in vals {
            let got = dec_float(f);
            if let Some((m, s)) = got {
                assert_eq!(dec_float_value(m, s).unwrap().to_bits(), f.to_bits(), "{f}");
            }
            match reference(f) {
                Some((m, s)) if m.unsigned_abs() < 1 << 41 => assert_eq!(got, Some((m, s)), "{f:e}"),
                Some(_) => {}
                None => assert_eq!(got, None, "{f:e}"),
            }
        }
    }
}
