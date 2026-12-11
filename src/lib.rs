//! deDUP — v0 prototype of the format described in SPEC.md.
pub mod value;
pub mod wire;
pub mod tokens;
pub mod decode;
pub mod encode;
pub mod huffman;
pub mod lz;
pub mod lz_opt;
pub mod entropy;
mod limit;

pub use decode::{decode, decode_block, decode_block_with_limit, decode_with_limit, BlockReader};
pub use encode::{encode, EncodeOptions};
pub use value::{Date, Decimal, Error, Key, Legend, Value};
#[cfg(test)]
pub(crate) mod encode_ref;
#[cfg(test)]
pub(crate) mod tokens_ref;
