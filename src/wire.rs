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
