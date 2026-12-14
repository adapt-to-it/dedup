//! Comparison on a single JSON file: format sizes and deDUP bytes.
//! Usage: `cargo run --release --example show -- examples/small.json [output_dir]`
//! With the directory, also writes one file per format.
use dedup::{encode, EncodeOptions, Value};
use serde_json::Value as Json;
use std::io::Write;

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


fn gzip(raw: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(6));
    e.write_all(raw).unwrap();
    e.finish().unwrap()
}

/// Hex dump with an ASCII column, 16 bytes per row.
fn hexdump(b: &[u8]) {
    for (i, row) in b.chunks(16).enumerate() {
        let hex: Vec<String> = row.iter().map(|x| format!("{x:02x}")).collect();
        let asc: String = row.iter().map(|&x| if (0x20..0x7f).contains(&x) { x as char } else { '.' }).collect();
        println!("  {:04x}  {:<47}  {}", i * 16, hex.join(" "), asc);
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("path of the JSON file");
    let pretty = std::fs::read(&path).unwrap();
    let doc: Json = serde_json::from_slice(&pretty).unwrap();
    let compact = serde_json::to_vec(&doc).unwrap();
    let root = [to_dedup(&doc)];
    let base = encode(&root, &EncodeOptions::default()).unwrap();
    let l4 = encode(&root, &EncodeOptions { entropy: true, value_refs: false, tokens: false, ..EncodeOptions::default() }).unwrap();
    for (b, name) in [(&base, "base"), (&l4, "L4")] {
        assert!(dedup::decode(b).unwrap() == root, "roundtrip {name}");
    }
    if let Some(dir) = std::env::args().nth(2) {
        let stem = std::path::Path::new(&path).file_stem().unwrap().to_string_lossy().into_owned();
        std::fs::create_dir_all(&dir).unwrap();
        let files: [(&str, Vec<u8>); 6] = [
            ("min.json", compact.clone()),
            ("json.gz", gzip(&compact)),
            ("json.zst", zstd::encode_all(&compact[..], 3).unwrap()),
            ("msgpack", rmp_serde::to_vec(&doc).unwrap()),
            ("ddup", base.clone()),
            ("l4.ddup", l4.clone()),
        ];
        for (ext, bytes) in files {
            std::fs::write(format!("{dir}/{stem}.{ext}"), bytes).unwrap();
        }
    }
    let rows: [(&str, usize); 7] = [
        ("JSON pretty", pretty.len()),
        ("JSON compact", compact.len()),
        ("JSON + gzip", gzip(&compact).len()),
        ("JSON + zstd", zstd::encode_all(&compact[..], 3).unwrap().len()),
        ("MessagePack", rmp_serde::to_vec(&doc).unwrap().len()),
        ("deDUP base", base.len()),
        ("deDUP L4", l4.len()),
    ];
    println!("{:16} {:>6}  {:>9}", "format", "bytes", "vs compact");
    for (n, s) in rows {
        println!("{:16} {:>6}  {:>8.1}%", n, s, 100.0 * s as f64 / compact.len() as f64);
    }
    println!("\nJSON compact ({} bytes):\n  {}", compact.len(), String::from_utf8_lossy(&compact));
    println!("\ndeDUP base ({} bytes):", base.len());
    hexdump(&base);
    println!("\ndeDUP L4 ({} bytes):", l4.len());
    hexdump(&l4);
}
