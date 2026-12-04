//! deDUP — prototipo v0 del formato descritto in SPEC.md.
pub mod value;
pub mod wire;
pub mod tokens;
pub mod decode;
pub mod encode;

pub use decode::{decode, decode_block};
pub use encode::{encode, EncodeOptions};
pub use value::{Date, Decimal, Error, Legend, Value};
