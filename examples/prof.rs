//! Profiling helper: repeated encoding and decoding of one file (L4), with a round-trip check.
//! Usage: `cargo run --release --example prof -- FILE [repetitions] [--dump OUT] [--opt]`
//! A `.ndjson` or `.jsonl` FILE is read as JSON Lines, one root value per line. `--dump OUT`
//! writes the input as compact JSON (one line per root for JSON Lines), the text that external
//! compressors are given in `scripts/bench_jsonl.py`. The last line on stdout is
//! `json_bytes dedup_bytes encode_ms decode_ms` (medians).
use dedup::{decode, encode, EncodeOptions, Value};
use serde_json::Value as Json;
use std::time::Instant;

fn to_dedup(v: &Json) -> Value {
    match v {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => match n.as_i64() {
            Some(i) => Value::Int(i),
            None => Value::Float(n.as_f64().expect("finite JSON number")),
        },
        Json::String(s) => match iso_utc_micros(s) {
            Some(us) => Value::Date(dedup::Date::Timestamp(us)),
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


fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    xs[xs.len() / 2]
}

/// Profile: repeatedly encode and decode a file with the level-4 options.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p = std::path::PathBuf::from(args.get(1).expect("file"));
    let reps: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(5);
    let dump = args.iter().position(|a| a == "--dump").map(|i| args.get(i + 1).expect("--dump OUT"));
    let text = std::fs::read_to_string(&p).unwrap();
    let lines = p.extension().map_or(false, |e| e == "ndjson" || e == "jsonl");
    let docs: Vec<Json> = if lines {
        text.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).unwrap()).collect()
    } else {
        vec![serde_json::from_str(&text).unwrap()]
    };
    drop(text);
    // Compact JSON: one line per root for JSON Lines (newlines counted), the document as is otherwise.
    let mut json = Vec::new();
    for d in &docs {
        serde_json::to_writer(&mut json, d).unwrap();
        if lines {
            json.push(b'\n');
        }
    }
    if let Some(out) = dump {
        std::fs::write(out, &json).unwrap();
    }
    let roots: Vec<Value> = docs.iter().map(to_dedup).collect();
    drop(docs);
    let o = EncodeOptions { entropy: true, optimal: args.iter().any(|a| a == "--opt"), ..EncodeOptions::default() };
    let (mut enc, mut dec, mut bytes) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..reps {
        let t = Instant::now();
        bytes = encode(&roots, &o).unwrap();
        enc.push(t.elapsed().as_secs_f64() * 1e3);
        let t = Instant::now();
        let back = decode(&bytes).expect("decode");
        dec.push(t.elapsed().as_secs_f64() * 1e3);
        assert!(back == roots, "round trip differs");
        eprintln!("{} bytes, encode {:.0} ms, decode {:.0} ms", bytes.len(), enc.last().unwrap(), dec.last().unwrap());
    }
    println!("{} {} {:.1} {:.1}", json.len(), bytes.len(), median(enc), median(dec));
}
