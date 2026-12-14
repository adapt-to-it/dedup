//! Generator of the conformance vectors (conformance/README.md).
//! Usage: cargo run --release --example conformance
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use dedup::{decode, encode, Date, Decimal, EncodeOptions, Value};

/// Header flag of the message without legend (SPEC §4.2).
const F_PLAIN: u8 = 0x80;
use serde_json::{json, Value as Json};

/// Cases encoded with the extra options (blocks, index, CRC, legend copy, no shapes/refs/tokens).
const EXTRA: [&str; 3] = ["multiple-roots", "repeated-records", "repeated-strings"];

/// Valid encodings from which the rejected vectors are derived: (case, encoding index).
const PICKS: [(&str, usize); 6] = [
    ("int-limits", 0),
    ("str-unicode", 0),
    ("nesting-6", 1),
    ("repeated-records", 1),
    ("date-tstz", 0),
    ("multiple-roots", 1),
];

const COLORS: [&str; 4] = ["red", "green", "blue", "yellow"];
const TEXT: &str = "the cat sleeps on the sofa while the dog runs in the garden and the rain falls softly ";

struct Encoded {
    opts: EncodeOptions,
    bytes: Vec<u8>,
}

struct Case {
    name: &'static str,
    roots: Vec<Value>,
    encs: Vec<Encoded>,
}

fn base(entropy: bool) -> EncodeOptions {
    EncodeOptions { entropy, ..EncodeOptions::default() }
}

fn extras() -> Vec<EncodeOptions> {
    vec![
        EncodeOptions { block_roots: 2, index: true, crc: true, ..base(false) },
        EncodeOptions { block_roots: 1, legend_copy_every: 1, ..base(false) },
        EncodeOptions { shapes: false, value_refs: false, tokens: false, ..base(false) },
    ]
}

fn record(i: i64) -> Value {
    Value::Map(vec![
        ("id".into(), Value::Int(i)),
        ("name".into(), Value::Str(format!("user{}", i % 7))),
        ("active".into(), Value::Bool(i % 2 == 0)),
        ("score".into(), Value::Float(i as f64 / 4.0)),
    ])
}

fn nested() -> Value {
    let mut v = Value::Int(7);
    for i in 0..6 {
        v = if i % 2 == 0 {
            Value::List(vec![v, Value::Null])
        } else {
            Value::Map(vec![("k".into(), v)])
        };
    }
    v
}

fn case_list() -> Vec<(&'static str, Vec<Value>)> {
    vec![
        ("null", vec![Value::Null]),
        ("bool", vec![Value::Bool(true), Value::Bool(false)]),
        ("int", vec![Value::Int(0), Value::Int(1), Value::Int(-1)]),
        ("int-limits", vec![Value::Int(i64::MIN), Value::Int(i64::MAX)]),
        ("int-2e53", vec![Value::Int(9_007_199_254_740_993), Value::Int(-9_007_199_254_740_993)]),
        (
            "special-floats",
            vec![
                Value::Float(-0.0),
                Value::Float(f64::NAN),
                Value::Float(f64::INFINITY),
                Value::Float(f64::NEG_INFINITY),
            ],
        ),
        ("float", vec![Value::Float(0.1), Value::Float(1e300), Value::Float(3.0)]),
        (
            "float-offset",
            vec![Value::Float(0.1 + 0.2), Value::Float(-65.61361699999998), Value::Float(43.42027300000001), Value::Float(5e-324)],
        ),
        (
            "float-pairs",
            vec![Value::List(
                (0..40i64)
                    .map(|i| {
                        let x = -65.5 - i as f64 * 0.000137;
                        let y = (43.25 + i as f64 * 0.000011) * 1.0000000000000002;
                        Value::List(vec![Value::Float(x), Value::Float(y)])
                    })
                    .collect(),
            )],
        ),
        ("empty-values", vec![Value::Str(String::new()), Value::Bytes(Vec::new())]),
        ("str-unicode", vec![Value::Str("città 🦀 — naïve 日本".to_string())]),
        (
            "str-runs",
            vec![Value::List(vec![
                Value::Str("alpha".into()),
                Value::Str(String::new()),
                Value::Str("città".into()),
                Value::Int(7),
                Value::Str("beta".into()),
                Value::Bytes(vec![0xFF, 0xFE]),
                Value::Null,
                Value::Str("gamma".into()),
            ])],
        ),
        (
            "str-derived",
            vec![Value::List(
                (0..12i64)
                    .map(|i| {
                        let name = format!("job-{}", i * 37 + 5);
                        Value::Map(vec![
                            ("id".into(), Value::Int(100_000 + i * 991)),
                            ("id_str".into(), Value::Str((100_000 + i * 991).to_string())),
                            ("name".into(), Value::Str(name.clone())),
                            ("url".into(), Value::Str(format!("https://example.org/job/{name}/"))),
                        ])
                    })
                    .collect(),
            )],
        ),
        ("str-nul", vec![Value::Str("a\0b".to_string())]),
        ("bytes", vec![Value::Bytes(vec![0x00, 0xff, 0x10])]),
        ("empty-list-map", vec![Value::List(Vec::new()), Value::Map(Vec::new())]),
        ("nesting-6", vec![nested()]),
        (
            "key-order",
            vec![Value::Map(vec![
                ("z".into(), Value::Int(1)),
                ("a".into(), Value::Int(2)),
                ("m".into(), Value::Int(3)),
            ])],
        ),
        ("repeated-records", vec![Value::List((0..100i64).map(record).collect())]),
        (
            "repeated-strings",
            vec![Value::List((0..60).map(|i| Value::Str(COLORS[i % 4].to_string())).collect())],
        ),
        ("long-text", vec![Value::Str(TEXT.repeat(40))]),
        (
            "date-ts",
            vec![
                Value::Date(Date::Timestamp(-86_400_000_000)),
                Value::Date(Date::Timestamp(1_700_000_000_123_456)),
            ],
        ),
        (
            "date-tstz",
            vec![
                Value::Date(Date::TimestampTz { micros: 1_000_000, offset_min: -330 }),
                Value::Date(Date::TimestampTz { micros: -5, offset_min: 60 }),
            ],
        ),
        (
            "date-day-time",
            vec![
                Value::Date(Date::Day(-1)),
                Value::Date(Date::Day(0)),
                Value::Date(Date::Day(20_000)),
                Value::Date(Date::Time(0)),
                Value::Date(Date::Time(86_399_999_999)),
            ],
        ),
        (
            "dec-zero-negative",
            vec![
                Value::Decimal(Decimal { mantissa: 0, scale: 0 }),
                Value::Decimal(Decimal { mantissa: -12345, scale: 2 }),
            ],
        ),
        (
            "dec-i128",
            vec![
                Value::Decimal(Decimal { mantissa: i128::MAX, scale: 0 }),
                Value::Decimal(Decimal { mantissa: i128::MIN, scale: 0 }),
            ],
        ),
        (
            "multiple-roots",
            vec![
                Value::Int(1),
                Value::Str("two".to_string()),
                Value::Bool(true),
                Value::Float(2.5),
                Value::Map(vec![("five".into(), Value::List(vec![Value::Null]))]),
            ],
        ),
    ]
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Like `hex`, but `-` for empty bytes (event format).
fn hex_or_dash(bytes: &[u8]) -> String {
    if bytes.is_empty() { "-".to_string() } else { hex(bytes) }
}

/// JSON form of the README "Typed values". Floats are their bits in hex.
fn to_json(v: &Value) -> Json {
    match v {
        Value::Null => json!(["null"]),
        Value::Bool(b) => json!(["bool", b]),
        Value::Int(i) => json!(["int", i.to_string()]),
        Value::Float(f) => json!(["float", format!("{:016x}", f.to_bits())]),
        Value::Str(s) => json!(["str", s]),
        Value::Bytes(b) => json!(["bytes", hex(b)]),
        Value::List(xs) => json!(["list", xs.iter().map(to_json).collect::<Vec<Json>>()]),
        Value::Map(kv) => json!([
            "map",
            kv.iter().map(|(k, x)| json!([&**k, to_json(x)])).collect::<Vec<Json>>()
        ]),
        Value::Date(Date::Timestamp(us)) => json!(["ts", us.to_string()]),
        Value::Date(Date::TimestampTz { micros, offset_min }) => {
            json!(["tstz", micros.to_string(), offset_min])
        }
        Value::Date(Date::Day(d)) => json!(["day", d]),
        Value::Date(Date::Time(us)) => json!(["time", us.to_string()]),
        Value::Decimal(d) => {
            let (mantissa, scale) = (d.mantissa, d.scale);
            json!(["dec", mantissa.to_string(), scale])
        }
    }
}

fn opts_json(o: &EncodeOptions) -> Json {
    json!({
        "shapes": o.shapes,
        "value_refs": o.value_refs,
        "tokens": o.tokens,
        "entropy": o.entropy,
        "block_roots": o.block_roots,
        "index": o.index,
        "crc": o.crc,
        "legend_copy_every": o.legend_copy_every,
        "plain": o.plain,
    })
}

/// Line-per-event output for `vectors.txt`, in pre-order.
fn events(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null\n"),
        Value::Bool(b) => writeln!(out, "bool {}", *b as u8).unwrap(),
        Value::Int(i) => writeln!(out, "int {i}").unwrap(),
        Value::Float(f) => writeln!(out, "float {:016x}", f.to_bits()).unwrap(),
        Value::Str(s) => writeln!(out, "str {}", hex_or_dash(s.as_bytes())).unwrap(),
        Value::Bytes(b) => writeln!(out, "bytes {}", hex_or_dash(b)).unwrap(),
        Value::List(xs) => {
            out.push_str("list_begin\n");
            for x in xs {
                events(x, out);
            }
            out.push_str("list_end\n");
        }
        Value::Map(kv) => {
            out.push_str("map_begin\n");
            for (k, x) in kv {
                writeln!(out, "key {}", hex_or_dash(k.as_bytes())).unwrap();
                events(x, out);
            }
            out.push_str("map_end\n");
        }
        Value::Date(Date::Timestamp(us)) => writeln!(out, "ts {us}").unwrap(),
        Value::Date(Date::TimestampTz { micros, offset_min }) => {
            writeln!(out, "tstz {micros} {offset_min}").unwrap()
        }
        Value::Date(Date::Day(d)) => writeln!(out, "day {d}").unwrap(),
        Value::Date(Date::Time(us)) => writeln!(out, "time {us}").unwrap(),
        Value::Decimal(d) => {
            // mantissa = (hi << 64) | lo, lo unsigned
            writeln!(out, "dec {} {} {}", (d.mantissa >> 64) as i64, d.mantissa as u64, d.scale)
                .unwrap()
        }
    }
}

/// Check that the encoding decodes back to the roots (floats compared by bits).
fn check(name: &str, roots: &[Value], bytes: &[u8]) {
    let back = decode(bytes).unwrap_or_else(|e| panic!("{name}: decode failed: {e:?}"));
    let got: Vec<Json> = back.iter().map(to_json).collect();
    let want: Vec<Json> = roots.iter().map(to_json).collect();
    assert_eq!(got, want, "{name}: decode differs from the roots");
}

fn invalid_list(cases: &[Case]) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for (name, idx) in PICKS {
        let case = cases.iter().find(|c| c.name == name).expect("case");
        let full = &case.encs[idx].bytes;
        let n = full.len();
        assert!(n > 12, "encoding too short: {name}");
        let mut cand: Vec<(String, Vec<u8>)> = Vec::new();
        for len in [4, n / 2, n - 1] {
            cand.push((format!("{name}/truncated-{len}"), full[..len].to_vec()));
        }
        for pos in [4, 5, n / 2] {
            let mut b = full.clone();
            b[pos] ^= 0xFF;
            cand.push((format!("{name}/byte-{pos}"), b));
        }
        // Keep only the vectors the decoder really rejects.
        for (label, bytes) in cand {
            if decode(&bytes).is_err() {
                out.push((label, bytes));
            }
        }
    }

    let null = &cases.iter().find(|c| c.name == "null").expect("null").encs[0].bytes;
    let mut bad_magic = null.clone();
    bad_magic[0] = b'X';
    // Message without legend: the flag with another one, bytes after the stream, a free map.
    let plain = &cases.iter().find(|c| c.name == "null").expect("null").encs[1].bytes;
    assert_eq!(plain[5], F_PLAIN, "null at level 4 has no legend");
    let mut plain_flag = plain.clone();
    plain_flag[5] |= 0x08;
    let mut plain_tail = plain.clone();
    plain_tail.push(0);
    let mut plain_map = plain.clone();
    let last = plain_map.len() - 1;
    plain_map[last] = 0x80;
    let fixed = [
        ("null/bad-magic".into(), bad_magic),
        ("empty".into(), Vec::new()),
        ("null/plain-with-flag".into(), plain_flag),
        ("null/plain-trailing-byte".into(), plain_tail),
        ("null/plain-free-map".into(), plain_map),
    ];
    for (label, bytes) in fixed {
        assert!(decode(&bytes).is_err(), "{label} must be rejected");
        out.push((label, bytes));
    }
    out
}

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance");

    let mut cases = Vec::new();
    for (name, roots) in case_list() {
        let mut sets = vec![base(false), base(true)];
        // Where level 4 chooses the message without legend (§4.2), the columns are kept as well.
        if encode(&roots, &base(true)).unwrap()[5] == F_PLAIN {
            sets.push(EncodeOptions { plain: false, ..base(true) });
        }
        if EXTRA.contains(&name) {
            sets.extend(extras());
        }
        let encs: Vec<Encoded> = sets
            .into_iter()
            .map(|opts| {
                let bytes = encode(&roots, &opts).unwrap();
                check(name, &roots, &bytes);
                Encoded { opts, bytes }
            })
            .collect();
        cases.push(Case { name, roots, encs });
    }

    let invalid = invalid_list(&cases);

    let doc = json!({
        "format": 0,
        "cases": cases.iter().map(|c| json!({
            "name": c.name,
            "roots": c.roots.iter().map(to_json).collect::<Vec<Json>>(),
            "encodings": c.encs.iter().map(|e| json!({
                "opts": opts_json(&e.opts),
                "hex": hex(&e.bytes),
            })).collect::<Vec<Json>>(),
        })).collect::<Vec<Json>>(),
        "invalid": invalid.iter().map(|(n, b)| json!({"name": n, "hex": hex(b)})).collect::<Vec<Json>>(),
    });
    let json_text = format!("{}\n", serde_json::to_string_pretty(&doc).expect("json"));

    let mut txt = String::new();
    for c in &cases {
        writeln!(txt, "case {}", c.name).unwrap();
        for r in &c.roots {
            events(r, &mut txt);
        }
        for e in &c.encs {
            let o = &e.opts;
            writeln!(
                txt,
                "enc {} {} {} {} {} {} {} {} {} {}",
                o.shapes as u8,
                o.value_refs as u8,
                o.tokens as u8,
                o.entropy as u8,
                o.block_roots,
                o.index as u8,
                o.crc as u8,
                o.legend_copy_every,
                o.plain as u8,
                hex_or_dash(&e.bytes),
            )
            .unwrap();
        }
        txt.push_str("end\n");
    }
    for (name, bytes) in &invalid {
        writeln!(txt, "invalid {name} {}", hex_or_dash(bytes)).unwrap();
    }

    fs::write(dir.join("vectors.json"), json_text).expect("write vectors.json");
    fs::write(dir.join("vectors.txt"), txt).expect("write vectors.txt");
    println!("{} cases, {} invalid vectors", cases.len(), invalid.len());
}
