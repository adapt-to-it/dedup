//! Shared types and constants of the format (SPEC.md §2, §4, §6).
use std::sync::Arc;

/// Key of a `Map`: shared text. The decoder creates each legend key once and every
/// occurrence clones the pointer; build one with `"name".into()`.
pub type Key = Arc<str>;

/// Data model (SPEC §2). `Map` preserves key order.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    List(Vec<Value>),
    Map(Vec<(Key, Value)>),
    Date(Date),
    Decimal(Decimal),
}

/// SPEC §6.4: subtypes 0..=3 in variant order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Date {
    /// 0: UTC microseconds since the epoch.
    Timestamp(i64),
    /// 1: UTC microseconds + timezone offset in minutes.
    TimestampTz { micros: i64, offset_min: i32 },
    /// 2: days since 1970-01-01.
    Day(i32),
    /// 3: microseconds since midnight.
    Time(u64),
}

/// SPEC §6.5: value = mantissa × 10^(−scale).
/// Packed to alignment 8 so that `Value` takes 32 bytes instead of 48: the fields are read
/// and written as usual, but borrowing `mantissa` needs a copy first (`{ d.mantissa }`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(packed(8))]
pub struct Decimal {
    pub mantissa: i128,
    pub scale: u32,
}

/// Legend (global or Δ), SPEC §5. Shape indices point into the keys.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Legend {
    pub keys: Vec<Key>,
    pub shapes: Vec<Vec<u32>>,
    pub values: Vec<Value>,
    pub tokens: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    BadMagic,
    UnsupportedVersion(u8),
    ReservedFlag,
    Eof,
    BadVarint,
    BadTag(u8),
    BadIndex,
    BadUtf8,
    Crc,
    BadBlock,
    /// The decoded data would exceed the budget given to `decode_with_limit`.
    Limit,
    /// `encode`: a value lies inside more than `decode::MAX_DEPTH` containers, which no decoder
    /// accepts (SPEC §7.1).
    Depth,
}

pub const MAGIC: [u8; 4] = *b"DDUP";
pub const VERSION: u8 = 1;

// Header flags (SPEC §4.1).
pub const F_SHAPES: u8 = 0x01;
pub const F_VALUES: u8 = 0x02;
pub const F_TOKENS: u8 = 0x04;
pub const F_ENTROPY: u8 = 0x08;
pub const F_INDEX: u8 = 0x10;
pub const F_CRC: u8 = 0x20;
/// Global legend in packed form (SPEC §5.7).
pub const F_LEGEND_PACKED: u8 = 0x40;
/// Message without legend (SPEC §4.2): the header is followed by a single stream with the root
/// values one after the other, every map written as `T_KMAP`. No other flag may be set.
pub const F_PLAIN: u8 = 0x80;

// Block flags (SPEC §7).
pub const B_LEGEND_COPY: u8 = 0x01;
pub const B_DELTA: u8 = 0x02;
/// The block legends (copy and Δ) are in packed form (SPEC §5.7).
pub const B_LEGEND_PACKED: u8 = 0x04;

// Tag byte types (high 4 bits, SPEC §6).
pub const T_CONST: u8 = 0x0;
pub const T_UINT: u8 = 0x1;
pub const T_NINT: u8 = 0x2;
pub const T_FLOAT: u8 = 0x3;
pub const T_STR: u8 = 0x4;
pub const T_TSTR: u8 = 0x5;
pub const T_BYTES: u8 = 0x6;
pub const T_LIST: u8 = 0x7;
pub const T_MAP: u8 = 0x8;
pub const T_SHAPE: u8 = 0x9;
pub const T_REF: u8 = 0xA;
pub const T_DATE: u8 = 0xB;
pub const T_DEC: u8 = 0xC;
/// Map with the keys written in full (SPEC §6.7), only in a message without legend. Parameter:
/// number of pairs; for each pair `key length (varint)` + UTF-8 bytes + value.
pub const T_KMAP: u8 = 0xD;

/// Parameter 15 in the low 4 bits: a varint follows.
pub const PARAM_EXT: u8 = 15;

#[cfg(all(test, target_pointer_width = "64"))]
mod tests {
    use super::*;

    /// The decoder allocates one `Value` per node and one pair per field: their size is a cost.
    #[test]
    fn value_and_pair_stay_compact() {
        assert_eq!(std::mem::size_of::<Value>(), 32);
        assert_eq!(std::mem::size_of::<(Key, Value)>(), 48);
    }
}
