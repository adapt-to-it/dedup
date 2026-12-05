//! Tipi condivisi e costanti del formato (SPEC.md §2, §4, §6).

/// Modello dei dati (SPEC §2). `Map` conserva l'ordine delle chiavi.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    List(Vec<Value>),
    Map(Vec<(String, Value)>),
    Date(Date),
    Decimal(Decimal),
}

/// SPEC §6.4: sottotipi 0..=3 nell'ordine delle varianti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Date {
    /// 0: microsecondi UTC dall'epoch.
    Timestamp(i64),
    /// 1: microsecondi UTC + offset del fuso in minuti.
    TimestampTz { micros: i64, offset_min: i32 },
    /// 2: giorni dal 1970-01-01.
    Day(i32),
    /// 3: microsecondi dalla mezzanotte.
    Time(u64),
}

/// SPEC §6.5: valore = mantissa × 10^(−scale).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    pub mantissa: i128,
    pub scale: u32,
}

/// Legenda (globale o Δ), SPEC §5. Gli indici delle forme puntano alle chiavi.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Legend {
    pub keys: Vec<String>,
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
}

pub const MAGIC: [u8; 4] = *b"DDUP";
pub const VERSION: u8 = 1;

// Flag dell'header (SPEC §4.1).
pub const F_SHAPES: u8 = 0x01;
pub const F_VALUES: u8 = 0x02;
pub const F_TOKENS: u8 = 0x04;
pub const F_ENTROPY: u8 = 0x08;
pub const F_INDEX: u8 = 0x10;
pub const F_CRC: u8 = 0x20;
/// Legenda globale nella forma impacchettata (SPEC §5.7).
pub const F_LEGEND_PACKED: u8 = 0x40;
pub const F_RESERVED: u8 = 0x80;

// Flag di blocco (SPEC §7).
pub const B_LEGEND_COPY: u8 = 0x01;
pub const B_DELTA: u8 = 0x02;
/// Le legende del blocco (copia e Δ) sono nella forma impacchettata (SPEC §5.7).
pub const B_LEGEND_PACKED: u8 = 0x04;

// Tipi del byte di tag (4 bit alti, SPEC §6).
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

/// Parametro 15 nei 4 bit bassi: segue un varint.
pub const PARAM_EXT: u8 = 15;
