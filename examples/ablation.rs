//! What each part of deDUP contributes, per corpus file, relative to compact JSON: the legend sections one
//! at a time, level 4, and level 3 followed by zstd. Writes bench_ablation.md.
//! Usage: `cargo run --release --example ablation -- corpus [--runs N]`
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


fn median_ms(runs: usize, mut f: impl FnMut()) -> f64 {
    let mut t: Vec<f64> = (0..runs).map(|_| { let s = Instant::now(); f(); s.elapsed().as_secs_f64() * 1e3 }).collect();
    t.sort_by(|a, b| a.total_cmp(b));
    t[runs / 2]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = args.first().cloned().unwrap_or("corpus".into());
    let runs = args.iter().position(|a| a == "--runs").and_then(|i| args.get(i + 1)?.parse().ok()).unwrap_or(5usize).max(1);
    let mut files: Vec<_> = std::fs::read_dir(&dir).expect("corpus directory").map(|e| e.unwrap().path()).collect();
    files.sort();

    let off = EncodeOptions { shapes: false, value_refs: false, tokens: false, ..EncodeOptions::default() };
    let l3 = EncodeOptions::default();
    let l4 = EncodeOptions { entropy: true, ..EncodeOptions::default() };
    let steps = [
        ("keys in the legend", off.clone()),
        ("+ shapes", EncodeOptions { shapes: true, ..off.clone() }),
        ("+ value references", EncodeOptions { shapes: true, value_refs: true, ..off.clone() }),
        ("+ tokens (L3)", l3.clone()),
        ("+ columns and entropy (L4)", l4.clone()),
    ];
    // L4 drops value references and tokens (src/encode.rs): its legend is keys and shapes, as in `l1`.
    let l1 = EncodeOptions { shapes: true, ..off.clone() };
    let names = ["shapes + zstd-3", "shapes + zstd-19", "L3 + zstd-3", "L3 + zstd-19"];

    let mut md = format!("# deDUP ablation on the simdjson-data corpus\n\nSizes relative to compact JSON. Level 4 drops value references and tokens: its legend holds keys and shapes only, like the \"+ shapes\" column, which is therefore the fair input for a byte compressor. Timings are encode times, the median of {runs} run(s), summed over the documents; the zstd rows include the deDUP encoding.\n\n");
    md += "| document | JSON bytes |";
    for (n, _) in &steps { md += &format!(" {n} |"); }
    for n in names { md += &format!(" {n} |"); }
    md += "\n|---|--:|"; md += &"--:|".repeat(steps.len() + names.len()); md += "\n";

    let mut json_total = 0usize;
    let mut tot = vec![0usize; steps.len() + names.len()];
    let mut ms = [0f64; 7]; // as `timed` below
    for p in files {
        let text = std::fs::read_to_string(&p).unwrap();
        let docs: Vec<Json> = if p.extension().map_or(false, |e| e == "ndjson") {
            text.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).unwrap()).collect()
        } else {
            vec![serde_json::from_str(&text).unwrap()]
        };
        let jl: usize = docs.iter().map(|j| serde_json::to_vec(j).unwrap().len()).sum();
        let roots: Vec<Value> = docs.iter().map(to_dedup).collect();
        let mut sizes: Vec<usize> = steps.iter().map(|(_, o)| encode(&roots, o).unwrap().len()).collect();
        for (o, level) in [(&l1, 3), (&l1, 19), (&l3, 3), (&l3, 19)] {
            sizes.push(zstd::bulk::compress(&encode(&roots, o).unwrap(), level).unwrap().len());
        }
        let timed: [(&EncodeOptions, i32); 7] = [(&l1, 0), (&l3, 0), (&l4, 0), (&l1, 3), (&l1, 19), (&l3, 3), (&l3, 19)];
        for (t, (o, level)) in ms.iter_mut().zip(timed) {
            *t += median_ms(runs, || { let b = encode(&roots, o).unwrap(); if level > 0 { zstd::bulk::compress(&b, level).unwrap(); } });
        }

        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        md += &format!("| {name} | {jl} |");
        for (i, n) in sizes.iter().enumerate() { tot[i] += n; md += &format!(" {:.1}% |", 100.0 * *n as f64 / jl as f64); }
        md += "\n";
        json_total += jl;
        println!("{name} done");
    }
    md += &format!("| **whole corpus** | **{json_total}** |");
    for n in &tot { md += &format!(" **{:.1}%** |", 100.0 * *n as f64 / json_total as f64); }
    md += "\n\n| encoding | encode ms |\n|---|--:|\n";
    let timed = ["shapes (keys and shapes)", "L3", "L4", "shapes + zstd-3", "shapes + zstd-19", "L3 + zstd-3", "L3 + zstd-19"];
    for (n, t) in timed.iter().zip(ms) { md += &format!("| {n} | {t:.1} |\n"); }

    print!("\n{md}");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bench_ablation.md");
    std::fs::write(&path, md).expect("write bench_ablation.md");
    println!("wrote {}", path.display());
}
