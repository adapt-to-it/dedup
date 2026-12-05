//! Generatore dei vettori di conformità (conformance/README.md).
//! Uso: cargo run --release --example conformance
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use dedup::{decode, encode, Date, Decimal, EncodeOptions, Value};
use serde_json::{json, Value as Json};

/// Casi con le opzioni extra (blocchi, indice, CRC, copia legenda, niente forme/riferimenti/token).
const EXTRA: [&str; 3] = ["radici-multiple", "record-ripetuti", "stringhe-ripetute"];

/// Codifiche valide da cui derivare i vettori rifiutati: (caso, indice della codifica).
const PICKS: [(&str, usize); 6] = [
    ("int-limiti", 0),
    ("str-unicode", 0),
    ("annidamento-6", 1),
    ("record-ripetuti", 1),
    ("date-tstz", 0),
    ("radici-multiple", 1),
];

const COLORS: [&str; 4] = ["rosso", "verde", "blu", "giallo"];
const TEXT: &str = "il gatto dorme sul divano mentre il cane corre nel giardino e la pioggia cade piano ";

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
        ("id".to_string(), Value::Int(i)),
        ("nome".to_string(), Value::Str(format!("utente{}", i % 7))),
        ("attivo".to_string(), Value::Bool(i % 2 == 0)),
        ("punteggio".to_string(), Value::Float(i as f64 / 4.0)),
    ])
}

fn nested() -> Value {
    let mut v = Value::Int(7);
    for i in 0..6 {
        v = if i % 2 == 0 {
            Value::List(vec![v, Value::Null])
        } else {
            Value::Map(vec![("k".to_string(), v)])
        };
    }
    v
}

fn case_list() -> Vec<(&'static str, Vec<Value>)> {
    vec![
        ("null", vec![Value::Null]),
        ("bool", vec![Value::Bool(true), Value::Bool(false)]),
        ("int", vec![Value::Int(0), Value::Int(1), Value::Int(-1)]),
        ("int-limiti", vec![Value::Int(i64::MIN), Value::Int(i64::MAX)]),
        ("int-2e53", vec![Value::Int(9_007_199_254_740_993), Value::Int(-9_007_199_254_740_993)]),
        (
            "float-speciali",
            vec![
                Value::Float(-0.0),
                Value::Float(f64::NAN),
                Value::Float(f64::INFINITY),
                Value::Float(f64::NEG_INFINITY),
            ],
        ),
        ("float", vec![Value::Float(0.1), Value::Float(1e300), Value::Float(3.0)]),
        ("vuoti", vec![Value::Str(String::new()), Value::Bytes(Vec::new())]),
        ("str-unicode", vec![Value::Str("città 🦀 — naïve 日本".to_string())]),
        ("str-nul", vec![Value::Str("a\0b".to_string())]),
        ("bytes", vec![Value::Bytes(vec![0x00, 0xff, 0x10])]),
        ("lista-mappa-vuote", vec![Value::List(Vec::new()), Value::Map(Vec::new())]),
        ("annidamento-6", vec![nested()]),
        (
            "ordine-chiavi",
            vec![Value::Map(vec![
                ("z".to_string(), Value::Int(1)),
                ("a".to_string(), Value::Int(2)),
                ("m".to_string(), Value::Int(3)),
            ])],
        ),
        ("record-ripetuti", vec![Value::List((0..100i64).map(record).collect())]),
        (
            "stringhe-ripetute",
            vec![Value::List((0..60).map(|i| Value::Str(COLORS[i % 4].to_string())).collect())],
        ),
        ("testo-lungo", vec![Value::Str(TEXT.repeat(40))]),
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
            "date-giorno-ora",
            vec![
                Value::Date(Date::Day(-1)),
                Value::Date(Date::Day(0)),
                Value::Date(Date::Day(20_000)),
                Value::Date(Date::Time(0)),
                Value::Date(Date::Time(86_399_999_999)),
            ],
        ),
        (
            "dec-zero-negativo",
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
            "radici-multiple",
            vec![
                Value::Int(1),
                Value::Str("due".to_string()),
                Value::Bool(true),
                Value::Float(2.5),
                Value::Map(vec![("cinque".to_string(), Value::List(vec![Value::Null]))]),
            ],
        ),
    ]
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Come `hex`, ma `-` per i byte vuoti (formato a eventi).
fn hex_or_dash(bytes: &[u8]) -> String {
    if bytes.is_empty() { "-".to_string() } else { hex(bytes) }
}

/// Forma JSON di README "Valori tipizzati". I float sono i bit in hex.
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
            kv.iter().map(|(k, x)| json!([k, to_json(x)])).collect::<Vec<Json>>()
        ]),
        Value::Date(Date::Timestamp(us)) => json!(["ts", us.to_string()]),
        Value::Date(Date::TimestampTz { micros, offset_min }) => {
            json!(["tstz", micros.to_string(), offset_min])
        }
        Value::Date(Date::Day(d)) => json!(["day", d]),
        Value::Date(Date::Time(us)) => json!(["time", us.to_string()]),
        Value::Decimal(d) => json!(["dec", d.mantissa.to_string(), d.scale]),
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
    })
}

/// Eventi a riga per `vectors.txt`, in pre-ordine.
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
            // mantissa = (hi << 64) | lo, lo senza segno
            writeln!(out, "dec {} {} {}", (d.mantissa >> 64) as i64, d.mantissa as u64, d.scale)
                .unwrap()
        }
    }
}

/// Verifica che la codifica decodifichi nelle radici (float per bit).
fn check(name: &str, roots: &[Value], bytes: &[u8]) {
    let back = decode(bytes).unwrap_or_else(|e| panic!("{name}: decode fallita: {e:?}"));
    let got: Vec<Json> = back.iter().map(to_json).collect();
    let want: Vec<Json> = roots.iter().map(to_json).collect();
    assert_eq!(got, want, "{name}: decode diversa dalle radici");
}

fn invalid_list(cases: &[Case]) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for (name, idx) in PICKS {
        let case = cases.iter().find(|c| c.name == name).expect("caso");
        let full = &case.encs[idx].bytes;
        let n = full.len();
        assert!(n > 12, "codifica troppo corta: {name}");
        let mut cand: Vec<(String, Vec<u8>)> = Vec::new();
        for len in [4, n / 2, n - 1] {
            cand.push((format!("{name}/tronco-{len}"), full[..len].to_vec()));
        }
        for pos in [4, 5, n / 2] {
            let mut b = full.clone();
            b[pos] ^= 0xFF;
            cand.push((format!("{name}/byte-{pos}"), b));
        }
        // Tieni solo i vettori che il decoder rifiuta davvero.
        for (label, bytes) in cand {
            if decode(&bytes).is_err() {
                out.push((label, bytes));
            }
        }
    }

    let null = &cases.iter().find(|c| c.name == "null").expect("null").encs[0].bytes;
    let mut bad_magic = null.clone();
    bad_magic[0] = b'X';
    let fixed = [("null/magia-errata".to_string(), bad_magic), ("vuoto".to_string(), Vec::new())];
    for (label, bytes) in fixed {
        assert!(decode(&bytes).is_err(), "{label} deve essere rifiutato");
        out.push((label, bytes));
    }
    out
}

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance");

    let mut cases = Vec::new();
    for (name, roots) in case_list() {
        let mut sets = vec![base(false), base(true)];
        if EXTRA.contains(&name) {
            sets.extend(extras());
        }
        let encs: Vec<Encoded> = sets
            .into_iter()
            .map(|opts| {
                let bytes = encode(&roots, &opts);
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
                "enc {} {} {} {} {} {} {} {} {}",
                o.shapes as u8,
                o.value_refs as u8,
                o.tokens as u8,
                o.entropy as u8,
                o.block_roots,
                o.index as u8,
                o.crc as u8,
                o.legend_copy_every,
                hex_or_dash(&e.bytes),
            )
            .unwrap();
        }
        txt.push_str("end\n");
    }
    for (name, bytes) in &invalid {
        writeln!(txt, "invalid {name} {}", hex_or_dash(bytes)).unwrap();
    }

    fs::write(dir.join("vectors.json"), json_text).expect("scrittura vectors.json");
    fs::write(dir.join("vectors.txt"), txt).expect("scrittura vectors.txt");
    println!("{} casi, {} vettori invalidi", cases.len(), invalid.len());
}
