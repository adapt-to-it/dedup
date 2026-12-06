//! Contribution of references and tokens per corpus file (L4). Usage: `cargo run --release --example ablation -- corpus`
use dedup::{encode, EncodeOptions, Value};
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


fn main() {
    let dir = std::env::args().nth(1).unwrap_or("corpus".into()); let only = std::env::var("ONLY").ok();
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    println!("{:24} {:>8} {:>8} {:>8} {:>8}   ms all/no-tok", "file", "all", "no-tok", "no-ref", "none");
    for p in files { if let Some(o) = &only { if !p.to_string_lossy().contains(o.as_str()) { continue; } }
        let text = std::fs::read_to_string(&p).unwrap();
        let roots: Vec<Value> = if p.extension().map_or(false, |e| e == "ndjson") {
            text.lines().filter(|l| !l.trim().is_empty()).map(|l| to_dedup(&serde_json::from_str::<Json>(l).unwrap())).collect()
        } else {
            vec![to_dedup(&serde_json::from_str::<Json>(&text).unwrap())]
        };
        let base = EncodeOptions { entropy: true, ..EncodeOptions::default() };
        let run = |o: EncodeOptions| { let t = Instant::now(); let n = encode(&roots, &o).len(); (n, t.elapsed().as_secs_f64() * 1e3) };
        let pct = |n: usize| 100.0 * n as f64 / text.len() as f64;
        let a = run(base.clone());
        let b = run(EncodeOptions { tokens: false, ..base.clone() });
        let c = run(EncodeOptions { value_refs: false, ..base.clone() });
        let d = run(EncodeOptions { tokens: false, value_refs: false, ..base.clone() });
        println!("{:24} {:7.1}% {:7.1}% {:7.1}% {:7.1}%   {:6.0} / {:6.0}", p.file_stem().unwrap().to_string_lossy(), pct(a.0), pct(b.0), pct(c.0), pct(d.0), a.1, b.1);
    }
}
