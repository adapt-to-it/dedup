//! Conformance vectors (conformance/README.md): decoding, encoding and rejection.
//! Reads `conformance/vectors.json` without using the generator.
use std::fs;
use std::path::Path;

use dedup::{decode, encode, Date, Decimal, EncodeOptions, Value};
use serde_json::Value as Json;

fn load() -> Json {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance").join("vectors.json");
    let text = fs::read_to_string(&path).expect("read conformance/vectors.json");
    serde_json::from_str(&text).expect("JSON of conformance/vectors.json")
}

fn text(j: &Json) -> &str {
    j.as_str().expect("string")
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex"))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn parse(j: &Json) -> Value {
    let a = j.as_array().expect("typed value");
    match text(&a[0]) {
        "null" => Value::Null,
        "bool" => Value::Bool(a[1].as_bool().expect("bool")),
        "int" => Value::Int(text(&a[1]).parse().expect("int")),
        "float" => {
            let bits = u64::from_str_radix(text(&a[1]), 16).expect("float bits");
            Value::Float(f64::from_bits(bits))
        }
        "str" => Value::Str(text(&a[1]).to_string()),
        "bytes" => Value::Bytes(unhex(text(&a[1]))),
        "list" => Value::List(a[1].as_array().expect("list").iter().map(parse).collect()),
        "map" => Value::Map(
            a[1].as_array()
                .expect("map")
                .iter()
                .map(|p| (text(&p[0]).into(), parse(&p[1])))
                .collect(),
        ),
        "ts" => Value::Date(Date::Timestamp(text(&a[1]).parse().expect("ts"))),
        "tstz" => Value::Date(Date::TimestampTz {
            micros: text(&a[1]).parse().expect("tstz"),
            offset_min: a[2].as_i64().expect("offset") as i32,
        }),
        "day" => Value::Date(Date::Day(a[1].as_i64().expect("day") as i32)),
        "time" => Value::Date(Date::Time(text(&a[1]).parse().expect("time"))),
        "dec" => Value::Decimal(Decimal {
            mantissa: text(&a[1]).parse().expect("mantissa"),
            scale: a[2].as_u64().expect("scale") as u32,
        }),
        t => panic!("unknown type: {t}"),
    }
}

fn options(o: &Json) -> EncodeOptions {
    let flag = |k: &str| o[k].as_bool().expect(k);
    let num = |k: &str| o[k].as_u64().expect(k) as usize;
    EncodeOptions {
        shapes: flag("shapes"),
        value_refs: flag("value_refs"),
        tokens: flag("tokens"),
        entropy: flag("entropy"),
        block_roots: num("block_roots"),
        index: flag("index"),
        crc: flag("crc"),
        legend_copy_every: num("legend_copy_every"),
        plain: flag("plain"),
        optimal: false,
    }
}

/// Equality with floats compared by bits (-0.0 != 0.0, NaN equals itself with the same bits).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => x.to_bits() == y.to_bits(),
        (Value::List(x), Value::List(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q))
        }
        (Value::Map(x), Value::Map(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|((k, p), (l, q))| k == l && same(p, q))
        }
        _ => a == b,
    }
}

#[test]
fn decode_and_encode() {
    let doc = load();
    assert_eq!(doc["format"].as_u64(), Some(0));
    for case in doc["cases"].as_array().expect("cases") {
        let name = text(&case["name"]);
        let roots: Vec<Value> = case["roots"].as_array().expect("roots").iter().map(parse).collect();
        for enc in case["encodings"].as_array().expect("encodings") {
            let opts = options(&enc["opts"]);
            let hex_s = text(&enc["hex"]);
            let bytes = unhex(hex_s);

            let got = decode(&bytes).unwrap_or_else(|e| panic!("{name}: decode {e:?}"));
            assert!(
                got.len() == roots.len() && got.iter().zip(&roots).all(|(a, b)| same(a, b)),
                "{name} {opts:?}: decode differs from the roots"
            );

            assert_eq!(hex(&encode(&roots, &opts).unwrap()), hex_s, "{name} {opts:?}: encode differs");
        }
    }
}

#[test]
fn rejection() {
    let doc = load();
    let invalid = doc["invalid"].as_array().expect("invalid");
    assert!(!invalid.is_empty());
    for v in invalid {
        let name = text(&v["name"]);
        assert!(decode(&unhex(text(&v["hex"]))).is_err(), "{name}: must be rejected");
    }
}
