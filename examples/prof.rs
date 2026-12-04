//! Contributo di riferimenti e token per file del corpus (L4). Uso: `cargo run --release --example ablation -- corpus`
use dedup::{encode, EncodeOptions, Value};
use serde_json::Value as Json;
use std::time::Instant;

fn to_dedup(v: &Json) -> Value {
    match v {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => match n.as_i64() {
            Some(i) => Value::Int(i),
            None => Value::Float(n.as_f64().expect("numero JSON finito")),
        },
        Json::String(s) => match iso_utc_micros(s) {
            Some(us) => Value::Date(dedup::Date::Timestamp(us)),
            None => Value::Str(s.clone()),
        },
        Json::Array(xs) => Value::List(xs.iter().map(to_dedup).collect()),
        Json::Object(m) => Value::Map(m.iter().map(|(k, x)| (k.clone(), to_dedup(x))).collect()),
    }
}

/// "YYYY-MM-DDTHH:MM:SSZ" → microsecondi UTC dall'epoch; None se non è esattamente quella forma.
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
    // Giorni dal 1970-01-01 (algoritmo days_from_civil di H. Hinnant).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if mo > 2 { mo - 3 } else { mo + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 86_400) + h * 3600 + mi * 60 + se) * 1_000_000)
}


/// Profilo: codifica ripetuta di un file con le opzioni del livello 4.
/// Uso: `cargo run --release --example prof -- corpus/semanticscholar-corpus.json [ripetizioni]`
fn main() {
    let p = std::path::PathBuf::from(std::env::args().nth(1).expect("file"));
    let reps: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(5);
    let text = std::fs::read_to_string(&p).unwrap();
    let roots: Vec<Value> = if p.extension().map_or(false, |e| e == "ndjson") {
        text.lines().filter(|l| !l.trim().is_empty()).map(|l| to_dedup(&serde_json::from_str::<Json>(l).unwrap())).collect()
    } else {
        vec![to_dedup(&serde_json::from_str::<Json>(&text).unwrap())]
    };
    let o = EncodeOptions { entropy: true, ..EncodeOptions::default() };
    for _ in 0..reps {
        let t = Instant::now();
        let b = encode(&roots, &o);
        eprintln!("{} byte in {:.0} ms", b.len(), t.elapsed().as_secs_f64() * 1e3);
    }
}
