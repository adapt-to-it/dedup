//! Encoding primitives (SPEC §3): LEB128 varint, zigzag, tag byte.
use crate::value::{Error, PARAM_EXT, T_FLOAT};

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

/// Exact powers of 10 in f64 (10^0 … 10^22).
pub const POW10: [f64; 23] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];

/// Maximum mantissa of a decimal float (SPEC §6.6): 2^53, exactly representable.
pub const DEC_FLOAT_MAX_M: u64 = 1 << 53;

/// Value of a decimal float (SPEC §6.6). Exact because m and 10^s are exact in f64.
pub fn dec_float_value(m: i64, s: u8) -> Option<f64> {
    if m.unsigned_abs() > DEC_FLOAT_MAX_M || s as usize >= POW10.len() {
        return None;
    }
    Some(m as f64 / POW10[s as usize])
}

/// Value of a decimal float with offset (SPEC §6.6): the float64 whose bit pattern is that of
/// `m / 10^s` plus `k`, modulo 2^64. None if the base is not a valid `32` or the result is not finite.
pub fn dec_float_off_value(m: i64, s: u8, k: i64) -> Option<f64> {
    let f = f64::from_bits(dec_float_value(m, s)?.to_bits().wrapping_add(k as u64));
    f.is_finite().then_some(f)
}

/// Largest offset the encoder uses: with its sign it fits one zvarint byte.
const DEC_OFF_MAX: u64 = 63;

/// Shortest decimal at most `DEC_OFF_MAX` bit patterns away from `f`: (mantissa, scale, offset).
/// Offset `0` is the decimal that reads back exactly as `f`. None if it does not fit §6.6.
pub fn dec_float(f: f64) -> Option<(i64, u8, i64)> {
    if !f.is_finite() || (f == 0.0 && f.is_sign_negative()) {
        return None;
    }
    // minimum scale s with m = round(f·10^s) exact or close. For |f·10^s| < 2^41 the error of
    // the product is < 2^-11, so m is the only candidate integer; beyond that, the decimal form
    // is no shorter than the 8 binary bytes and is abandoned. Below 2^41 two decimals of
    // different scale are more than 2^11 bit patterns apart, so a close one is never preferred
    // to an exact one.
    // a decimal within DEC_OFF_MAX bit patterns is closer than this: a cheap test before the exact one.
    // It is 0 for the smallest subnormals, which then take only an exact decimal
    let near = f.abs() * (2.0 * (DEC_OFF_MAX + 1) as f64 * f64::EPSILON);
    for (s, &p) in POW10.iter().enumerate() {
        let x = f * p;
        if !(x.abs() < (1u64 << 41) as f64) {
            return None;
        }
        let m = x.round();
        let g = m / p;
        // exact (k = 0) or close. With m = 0 only the exact +0.0 passes: |g - f| = |f| > near
        if (g - f).abs() <= near {
            let k = (f.to_bits() as i64).wrapping_sub(g.to_bits() as i64);
            if k.unsigned_abs() <= DEC_OFF_MAX {
                return Some((m as i64, s as u8, k));
            }
        }
    }
    None
}

/// Writes a float (§6): decimal (§6.6) if shorter, then f32 when the value does not change,
/// otherwise f64.
pub fn put_float(out: &mut Vec<u8>, f: f64) {
    let narrow = f as f32;
    let bin_len = if f64::from(narrow) == f { 5 } else { 9 };
    let dec = dec_float(f)
        .filter(|&(m, _, k)| 2 + varint_len(((m << 1) ^ (m >> 63)) as u64) + usize::from(k != 0) < bin_len);
    if let Some((m, s, k)) = dec {
        put_tag(out, T_FLOAT, if k == 0 { 2 } else { 3 });
        put_zvarint(out, m);
        out.push(s);
        if k != 0 {
            put_zvarint(out, k);
        }
    } else if f64::from(narrow) == f {
        put_tag(out, T_FLOAT, 0);
        out.extend_from_slice(&narrow.to_le_bytes());
    } else {
        put_tag(out, T_FLOAT, 1);
        out.extend_from_slice(&f.to_le_bytes());
    }
}

pub fn varint_len(v: u64) -> usize {
    (64 - (v | 1).leading_zeros() as usize + 6) / 7
}

/// Writes the tag `ty<<4 | param`, with a varint if `param >= 15`.
pub fn put_tag(out: &mut Vec<u8>, ty: u8, param: u64) {
    if param < PARAM_EXT as u64 {
        out.push(ty << 4 | param as u8);
    } else {
        out.push(ty << 4 | PARAM_EXT);
        put_varint(out, param);
    }
}

/// Bytes taken by a tag with that parameter.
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
    /// Reads a tag byte: (type, low 4 bits).
    pub fn tag(&mut self) -> Result<(u8, u8), Error> {
        let b = self.u8()?;
        Ok((b >> 4, b & 0x0F))
    }
    /// Resolves the parameter: direct if < 15, otherwise a varint.
    pub fn param(&mut self, low: u8) -> Result<u64, Error> {
        if low < PARAM_EXT { Ok(low as u64) } else { self.varint() }
    }
}

#[cfg(test)]
mod dec_float_tests {
    use super::*;

    /// Previous algorithm: shortest digits via text formatting.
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
            vals.push(f64::from_bits(r)); // random bits
            let digits = (r % 9) as i32;
            let m = ((r >> 20) % 10i64.pow(1 + (r % 12) as u32) as u64) as f64;
            vals.push(if r & 1 == 0 { m } else { -m } / 10f64.powi(digits)); // short decimals
        }
        for f in vals {
            let got = dec_float(f);
            if let Some((m, s, k)) = got {
                assert_eq!(dec_float_off_value(m, s, k).unwrap().to_bits(), f.to_bits(), "{f}");
                assert!(k.unsigned_abs() <= DEC_OFF_MAX, "{f}");
            }
            match reference(f) {
                Some((m, s)) if m.unsigned_abs() < 1 << 41 => assert_eq!(got, Some((m, s, 0)), "{f:e}"),
                Some(_) => {}
                None => assert!(got.is_none_or(|(_, _, k)| k != 0), "{f:e}"),
            }
        }
    }

    #[test]
    fn offset_form() {
        // 0.1 + 0.2 is one bit pattern above 0.3; the two noisy coordinates are 2 below and 1 above
        assert_eq!(dec_float(0.1 + 0.2), Some((3, 1, 1)));
        assert_eq!(dec_float(-65.61361699999998), Some((-65613617, 6, -2)));
        assert_eq!(dec_float(43.42027300000001), Some((43420273, 6, 1)));
        // exact decimals keep offset 0, and no decimal is close to an arbitrary float
        assert_eq!(dec_float(-65.61), Some((-6561, 2, 0)));
        assert_eq!(dec_float(std::f64::consts::PI), None);
        // no offset from mantissa 0: the decoder would count it from +0.0
        assert_eq!(dec_float(-5e-324), None);
        assert_eq!(dec_float(5e-324), None);

        // 6 bytes instead of 9; an exact decimal stays `32`
        let mut out = Vec::new();
        put_float(&mut out, 43.42027300000001);
        assert_eq!(out, [0x33, 0xE2, 0xA9, 0xB4, 0x29, 0x06, 0x02]);
        out.clear();
        put_float(&mut out, 0.1 + 0.2);
        assert_eq!(out, [0x33, 0x06, 0x01, 0x02]);
        out.clear();
        put_float(&mut out, 0.3);
        assert_eq!(out, [0x32, 0x06, 0x01]);

        assert_eq!(dec_float_off_value(3, 1, 1), Some(0.1 + 0.2));
        assert_eq!(dec_float_off_value(3, 1, 0), Some(0.3));
        // the result must be finite (the sum of the bit patterns wraps), and the base a valid `32`
        assert_eq!(dec_float_off_value(1, 0, 0x4000_0000_0000_0000), None);
        assert_eq!(dec_float_off_value(0, 0, -1), None);
        assert_eq!(dec_float_off_value(1, 0, i64::MAX), Some(-0.9999999999999999));
        assert_eq!(dec_float_off_value(1, 23, 1), None);
        assert_eq!(dec_float_off_value((1 << 53) + 1, 0, 1), None);
    }
}
