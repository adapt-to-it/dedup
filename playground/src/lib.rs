//! Browser playground: one JSON document encoded in each format of the benchmark (JSON, MessagePack,
//! JSON behind gzip-6, brotli-11 and, with the `zstd` feature, zstd-3 and zstd-19; and deDUP at
//! level 4), decoded back and checked against the original.
//!
//! The logic is in plain functions over bytes, returning `Result<_, String>`, so that it runs
//! natively in the tests; the `#[wasm_bindgen]` layer only converts types and errors.
use std::io::{Read, Write};

use dedup::{Date, EncodeOptions, Value};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use js_sys::Uint8Array;
use serde_json::Value as Json;
use wasm_bindgen::prelude::*;

/// A parsed document: its JSON tree, the deDUP roots built from it, and the size of its compact JSON.
pub struct Parsed {
    tree: Json,
    roots: Vec<Value>,
    json_len: usize,
}

/// What a message decodes to: a JSON tree, or the deDUP roots.
pub enum Decoded {
    Tree(Json),
    Roots(Vec<Value>),
}

/// Ids of the formats, in display order.
pub fn format_ids() -> Vec<&'static str> {
    let mut ids = vec!["json", "msgpack", "json+gzip-6", "json+brotli-11"];
    #[cfg(feature = "zstd")]
    ids.extend(["json+zstd-3", "json+zstd-19"]);
    ids.push("dedup-l4");
    ids
}

fn unknown(id: &str) -> String {
    format!("unknown format: {id}")
}

/// Parses a JSON document, keeping the key order.
pub fn parse(json: &[u8]) -> Result<Parsed, String> {
    let tree: Json = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    let roots = vec![to_dedup(&tree)];
    let json_len = serde_json::to_vec(&tree).map_err(|e| e.to_string())?.len();
    Ok(Parsed { tree, roots, json_len })
}

/// Encodes the tree in format `id`.
pub fn encode(tree: &Json, roots: &[Value], id: &str) -> Result<Vec<u8>, String> {
    if id == "dedup-l4" {
        return dedup::encode(roots, &EncodeOptions { entropy: true, ..Default::default() }).map_err(|e| format!("{e:?}"));
    }
    let raw = || serde_json::to_vec(tree).map_err(|e| e.to_string());
    match id {
        "msgpack" => rmp_serde::to_vec(tree).map_err(|e| e.to_string()),
        "json" => raw(),
        "json+gzip-6" => gzip(&raw()?),
        "json+brotli-11" => brotli11(&raw()?),
        #[cfg(feature = "zstd")]
        "json+zstd-3" => zstd::bulk::compress(&raw()?, 3).map_err(|e| e.to_string()),
        #[cfg(feature = "zstd")]
        "json+zstd-19" => zstd::bulk::compress(&raw()?, 19).map_err(|e| e.to_string()),
        _ => Err(unknown(id)),
    }
}

/// Decodes `bytes` of format `id`.
pub fn decode(bytes: &[u8], id: &str) -> Result<Decoded, String> {
    let tree = |raw: &[u8]| serde_json::from_slice::<Json>(raw).map(Decoded::Tree).map_err(|e| e.to_string());
    match id {
        "dedup-l4" => dedup::decode(bytes).map(Decoded::Roots).map_err(|e| format!("{e:?}")),
        "msgpack" => rmp_serde::from_slice::<Json>(bytes).map(Decoded::Tree).map_err(|e| e.to_string()),
        "json" => tree(bytes),
        "json+gzip-6" => tree(&gunzip(bytes)?),
        "json+brotli-11" => tree(&unbrotli(bytes)?),
        #[cfg(feature = "zstd")]
        "json+zstd-3" | "json+zstd-19" => tree(&zstd::decode_all(bytes).map_err(|e| e.to_string())?),
        _ => Err(unknown(id)),
    }
}

/// True if `bytes` of format `id` decode back to the document. Damaged bytes give false; an
/// unknown format id is an error.
pub fn verify(parsed: &Parsed, bytes: &[u8], id: &str) -> Result<bool, String> {
    if !format_ids().iter().any(|f| *f == id) {
        return Err(unknown(id));
    }
    Ok(match decode(bytes, id) {
        Ok(Decoded::Tree(t)) => t == parsed.tree,
        Ok(Decoded::Roots(r)) => r == parsed.roots,
        Err(_) => false,
    })
}

fn gzip(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = GzEncoder::new(Vec::new(), Compression::new(6));
    enc.write_all(raw).map_err(|e| e.to_string())?;
    enc.finish().map_err(|e| e.to_string())
}

fn gunzip(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    GzDecoder::new(bytes).read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Brotli at quality 11, with the window of the input size (as in the benchmark).
fn brotli11(raw: &[u8]) -> Result<Vec<u8>, String> {
    let lgwin = (usize::BITS - raw.len().leading_zeros()).clamp(16, 24);
    let mut enc = brotli::CompressorWriter::new(Vec::new(), 4096, 11, lgwin);
    enc.write_all(raw).map_err(|e| e.to_string())?;
    Ok(enc.into_inner())
}

fn unbrotli(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    brotli::Decompressor::new(bytes, 4096).read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Converts a JSON value to the deDUP model: integers to Int, other numbers to Float, objects keeping key order.
fn to_dedup(v: &Json) -> Value {
    match v {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => match n.as_i64() {
            Some(i) => Value::Int(i),
            None => Value::Float(n.as_f64().expect("finite JSON number")),
        },
        Json::String(s) => match iso_utc_micros(s) {
            Some(us) => Value::Date(Date::Timestamp(us)),
            None => Value::Str(s.clone()),
        },
        Json::Array(xs) => Value::List(xs.iter().map(to_dedup).collect()),
        Json::Object(m) => Value::Map(m.iter().map(|(k, x)| (k.as_str().into(), to_dedup(x))).collect()),
    }
}

/// "YYYY-MM-DDTHH:MM:SSZ" → UTC microseconds since the epoch; None if it is not exactly that form.
fn iso_utc_micros(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' || b[19] != b'Z' {
        return None;
    }
    let num = |r: std::ops::Range<usize>| -> Option<i64> {
        b[r].iter().try_fold(0i64, |acc, &c| c.is_ascii_digit().then(|| acc * 10 + (c - b'0') as i64))
    };
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, se) = (num(11..13)?, num(14..16)?, num(17..19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 59 {
        return None;
    }
    // Days since 1970-01-01 (H. Hinnant's days_from_civil algorithm).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if mo > 2 { mo - 3 } else { mo + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 86_400) + h * 3600 + mi * 60 + se) * 1_000_000)
}

fn js_err(msg: String) -> JsValue {
    js_sys::Error::new(&msg).into()
}

/// Ids of the formats available in this build, in display order.
#[wasm_bindgen]
pub fn formats() -> Vec<String> {
    format_ids().into_iter().map(String::from).collect()
}

/// A JSON document parsed once into a tree; every format encodes from that tree.
#[wasm_bindgen]
pub struct Doc {
    parsed: Parsed,
}

#[wasm_bindgen]
impl Doc {
    /// Throws an Error with the parser message if `json` is not valid JSON.
    #[wasm_bindgen(constructor)]
    pub fn new(json: &str) -> Result<Doc, JsValue> {
        parse(json.as_bytes()).map(|parsed| Doc { parsed }).map_err(js_err)
    }

    /// Size of the compact JSON (serde_json::to_vec), the 100% reference.
    #[wasm_bindgen(getter, js_name = jsonBytes)]
    pub fn json_bytes(&self) -> f64 {
        self.parsed.json_len as f64
    }

    /// The document in format `id`. Throws on an unknown id.
    pub fn encode(&self, id: &str) -> Result<Uint8Array, JsValue> {
        encode(&self.parsed.tree, &self.parsed.roots, id)
            .map(|bytes| Uint8Array::from(bytes.as_slice()))
            .map_err(js_err)
    }

    /// Decodes `bytes` of format `id` into a tree and drops it: the operation to time.
    pub fn decode(&self, id: &str, bytes: &[u8]) -> Result<(), JsValue> {
        decode(bytes, id).map(|_| ()).map_err(js_err)
    }

    /// True if `bytes` decode back to the same document. Throws on an unknown id.
    pub fn verify(&self, id: &str, bytes: &[u8]) -> Result<bool, JsValue> {
        verify(&self.parsed, bytes, id).map_err(js_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Fifty generated records, as one JSON array.
    fn records() -> Vec<u8> {
        let recs: Vec<Json> = (0..50)
            .map(|i| {
                json!({
                    "id": i,
                    "name": format!("record {i}"),
                    "created_at": "2025-03-04T05:06:07Z",
                    "score": i as f64 / 4.0,
                    "active": i % 2 == 0,
                    "tags": ["a", "b"]
                })
            })
            .collect();
        serde_json::to_vec(&recs).unwrap()
    }

    fn documents() -> Vec<Vec<u8>> {
        vec![include_str!("../../esempi/piccolo.json").as_bytes().to_vec(), records()]
    }

    #[test]
    fn every_format_verifies() {
        for json in documents() {
            let p = parse(&json).unwrap();
            for id in format_ids() {
                let bytes = encode(&p.tree, &p.roots, id).unwrap();
                assert_eq!(verify(&p, &bytes, id), Ok(true), "format {id}");
            }
        }
    }

    #[test]
    fn truncated_message_does_not_verify() {
        for json in documents() {
            let p = parse(&json).unwrap();
            for id in format_ids() {
                let bytes = encode(&p.tree, &p.roots, id).unwrap();
                let cut = &bytes[..bytes.len() / 2];
                assert_eq!(verify(&p, cut, id), Ok(false), "format {id}");
            }
        }
    }

    #[test]
    fn dedup_l4_bytes_match_direct_encode() {
        for json in documents() {
            let p = parse(&json).unwrap();
            let direct = dedup::encode(&p.roots, &EncodeOptions { entropy: true, ..Default::default() }).unwrap();
            assert_eq!(encode(&p.tree, &p.roots, "dedup-l4").unwrap(), direct);
        }
    }

    #[test]
    fn unknown_format_is_an_error() {
        let p = parse(&records()).unwrap();
        assert!(encode(&p.tree, &p.roots, "xml").is_err());
        assert!(decode(b"", "xml").is_err());
        assert!(verify(&p, b"", "xml").is_err());
    }
}
