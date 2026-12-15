//! Benchmark: deDUP against JSON and MessagePack, plain and behind gzip-6, zstd-3, zstd-19 and
//! brotli-11, on whole documents; and, on small messages (one record each), also against zstd
//! with a trained dictionary.
//!
//! Usage: `cargo run --release --example bench -- [--quick] [--corpus <dir>]`
//! Prints the tables to stdout and writes `bench_results.md` and `bench_results_small.md`
//! (`bench_corpus.md` and `bench_corpus_small.md` with `--corpus`) in the crate root.
use std::cell::RefCell;
use std::env;
use std::fs;
use std::hint::black_box;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Instant;

use dedup::{EncodeOptions, Value};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde_json::{json, Value as Json};
use zstd::bulk::{Compressor, Decompressor};

const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

const FIRST: &[&str] = &[
    "Marco", "Giulia", "Luca", "Sofia", "Andrea", "Chiara", "Matteo", "Francesca", "Lorenzo", "Elena", "Davide", "Valentina",
];
const LAST: &[&str] = &["Rossi", "Bianchi", "Ferrari", "Esposito", "Romano", "Colombo", "Ricci", "Marino", "Greco", "Bruno"];
const CITIES: &[&str] = &["Milano", "Roma", "Napoli", "Torino", "Palermo", "Bologna", "Firenze", "Bari"];
const STATUS: &[&str] = &["active", "suspended", "pending", "closed"];
const ROLES: &[&str] = &["admin", "editor", "viewer", "guest"];
const DOMAINS: &[&str] = &["example.com", "mail.test", "corp.example", "inbox.test", "web.example"];
const ORDER_STATUS: &[&str] = &["new", "paid", "shipped", "delivered", "returned"];
/// (singular, plural, feminine)
const NOUNS: &[(&str, &str, bool)] = &[
    ("prodotto", "prodotti", false),
    ("confezione", "confezioni", true),
    ("scatola", "scatole", true),
    ("pacco", "pacchi", false),
    ("set", "set", false),
    ("kit", "kit", false),
];
/// (masculine singular, feminine singular, masculine plural, feminine plural)
const ADJS: &[(&str, &str, &str, &str)] = &[
    ("attivo", "attiva", "attivi", "attive"),
    ("ecologico", "ecologica", "ecologici", "ecologiche"),
    ("compatto", "compatta", "compatti", "compatte"),
    ("robusto", "robusta", "robusti", "robuste"),
    ("standard", "standard", "standard", "standard"),
];
const LEVELS: &[&str] = &["DEBUG", "INFO", "INFO", "INFO", "WARN", "ERROR"];
const SERVICES: &[&str] = &["api", "auth", "billing", "worker", "scheduler", "web"];
const TEMPLATES: &[&str] = &[
    "User {user} logged in from session {id}",
    "User {user} logged out",
    "Request {id} completed in {ms} ms",
    "Request {id} timed out after {ms} ms",
    "Order {id} created for user {user}",
    "Order {id} shipped",
    "Payment {id} authorized",
    "Payment {id} declined: insufficient funds",
    "Cache miss for key user:{id}",
    "Cache hit for key user:{id}",
    "Connection pool size {n} reached",
    "Retrying job {id} (attempt {n})",
    "Job {id} finished in {ms} ms",
    "Job {id} failed with code {n}",
    "Health check ok in {ms} ms",
    "Disk usage at {n} percent",
    "Config reloaded from /etc/app/{id}.yaml",
    "Token refreshed for user {user}",
    "Rate limit exceeded for client {id}",
    "Email {id} queued for {user}",
    "Email {id} delivered",
    "Session {id} expired",
];

/// xorshift64* PRNG with a fixed seed: datasets are reproducible without the `rand` crate.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Integer in `lo..=hi`.
    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.next() % (hi - lo + 1)
    }

    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.next() % xs.len() as u64) as usize]
    }

    fn flag(&mut self) -> bool {
        self.next() & 1 == 1
    }

    fn score(&mut self) -> f64 {
        self.range(0, 9999) as f64 / 100.0
    }

    fn price(&mut self) -> f64 {
        self.range(100, 20000) as f64 / 100.0
    }

    /// ISO 8601 UTC date-time, as a string.
    fn iso(&mut self) -> String {
        let year = self.pick(&[2024u32, 2025, 2026]);
        let month = self.range(1, 12);
        let day = self.range(1, 28);
        let h = self.range(0, 23);
        let m = self.range(0, 59);
        let s = self.range(0, 59);
        format!("{year}-{month:02}-{day:02}T{h:02}:{m:02}:{s:02}Z")
    }
}

pub fn users(n: usize) -> Vec<Json> {
    let mut rng = Rng(SEED ^ 1);
    (1..=n)
        .map(|id| {
            let name = rng.pick(FIRST);
            let surname = rng.pick(LAST);
            let domain = rng.pick(DOMAINS);
            let email = format!("{}.{}{id}@{domain}", name.to_lowercase(), surname.to_lowercase());
            let city = rng.pick(CITIES);
            let status = rng.pick(STATUS);
            let role = rng.pick(ROLES);
            let active = rng.flag();
            let created_at = rng.iso();
            let score = rng.score();
            json!({
                "id": id,
                "name": name,
                "surname": surname,
                "email": email,
                "city": city,
                "status": status,
                "role": role,
                "active": active,
                "created_at": created_at,
                "score": score
            })
        })
        .collect()
}

pub fn orders(n: usize) -> Vec<Json> {
    let mut rng = Rng(SEED ^ 2);
    (1..=n)
        .map(|id| {
            let cid = rng.range(1, 5000);
            let first = rng.pick(FIRST);
            let last = rng.pick(LAST);
            let city = rng.pick(CITIES);
            let customer = json!({"id": cid, "name": first, "surname": last, "city": city});
            let created_at = rng.iso();
            let status = rng.pick(ORDER_STATUS);
            let mut items = Vec::new();
            let mut total = 0.0;
            for _ in 0..rng.range(1, 5) {
                let (sg, pl, fem) = rng.pick(NOUNS);
                let (m_sg, f_sg, m_pl, f_pl) = rng.pick(ADJS);
                let qty = rng.range(1, 5);
                let price = rng.price();
                let sku = format!("SKU-{:05}", rng.range(0, 99999));
                let (noun, adj) = match (qty > 1, fem) {
                    (false, false) => (sg, m_sg),
                    (false, true) => (sg, f_sg),
                    (true, false) => (pl, m_pl),
                    (true, true) => (pl, f_pl),
                };
                let description = if qty > 1 { format!("{qty} {noun} {adj}") } else { format!("{noun} {adj}") };
                total += price * qty as f64;
                items.push(json!({"sku": sku, "description": description, "qty": qty, "price": price}));
            }
            json!({
                "id": id,
                "created_at": created_at,
                "status": status,
                "customer": customer,
                "items": items,
                "total": (total * 100.0).round() / 100.0
            })
        })
        .collect()
}

pub fn logs(n: usize) -> Vec<Json> {
    let mut rng = Rng(SEED ^ 3);
    (0..n)
        .map(|_| {
            let ts = rng.iso();
            let level = rng.pick(LEVELS);
            let service = rng.pick(SERVICES);
            let tpl = rng.pick(TEMPLATES);
            let id = rng.range(1000, 99999).to_string();
            let num = rng.range(1, 50).to_string();
            let ms = rng.range(1, 5000).to_string();
            let user = rng.pick(FIRST).to_lowercase();
            let message = tpl
                .replace("{id}", &id)
                .replace("{n}", &num)
                .replace("{ms}", &ms)
                .replace("{user}", &user);
            json!({"ts": ts, "level": level, "service": service, "message": message})
        })
        .collect()
}

/// Converts a JSON value to the deDUP model: integers to Int, other numbers to Float, objects keeping key order.
pub fn to_dedup(v: &Json) -> Value {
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
    let mut enc = GzEncoder::new(Vec::new(), Compression::new(6));
    enc.write_all(raw).expect("gzip");
    enc.finish().expect("gzip")
}

fn gunzip(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    GzDecoder::new(bytes).read_to_end(&mut out).expect("gunzip");
    out
}

/// Brotli at quality 11 (the maximum). The window covers the whole input, up to 16 MiB (lgwin 24,
/// the largest of RFC 7932): a larger one changes nothing but the memory the encoder sets up.
fn brotli11(raw: &[u8]) -> Vec<u8> {
    let lgwin = (usize::BITS - raw.len().leading_zeros()).clamp(16, 24);
    let mut enc = brotli::CompressorWriter::new(Vec::new(), 4096, 11, lgwin);
    enc.write_all(raw).expect("brotli");
    enc.into_inner()
}

fn unbrotli(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    brotli::Decompressor::new(bytes, 4096).read_to_end(&mut out).expect("unbrotli");
    out
}

fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(|a, b| a.total_cmp(b));
    xs[xs.len() / 2]
}

/// Median in milliseconds over `runs` executions of `f`.
fn time<R>(runs: usize, mut f: impl FnMut() -> R) -> f64 {
    let mut ms = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t = Instant::now();
        let out = f();
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
        black_box(out);
    }
    median(ms)
}

/// Returns (encoded bytes, encode ms, decode ms).
fn measure<T>(runs: usize, enc: impl Fn() -> Vec<u8>, dec: impl Fn(&[u8]) -> T) -> (usize, f64, f64) {
    let bytes = enc();
    let enc_ms = time(runs, || enc());
    let dec_ms = time(runs, || dec(&bytes));
    (bytes.len(), enc_ms, dec_ms)
}

/// Like `measure`, over `n` messages each encoded on its own: totals of bytes and of times.
fn measure_each<T>(runs: usize, n: usize, enc: impl Fn(usize) -> Vec<u8>, dec: impl Fn(&[u8]) -> T) -> (usize, f64, f64) {
    let out: Vec<Vec<u8>> = (0..n).map(&enc).collect();
    let enc_ms = time(runs, || (0..n).map(|i| enc(i).len()).sum::<usize>());
    let dec_ms = time(runs, || out.iter().for_each(|b| drop(black_box(dec(b)))));
    (out.iter().map(Vec::len).sum(), enc_ms, dec_ms)
}

struct Row {
    dataset: &'static str,
    format: &'static str,
    bytes: usize,
    enc_ms: f64,
    dec_ms: f64,
}

fn row(dataset: &'static str, format: &'static str, m: (usize, f64, f64)) -> Row {
    Row { dataset, format, bytes: m.0, enc_ms: m.1, dec_ms: m.2 }
}

fn run_dataset(name: &'static str, doc: &Json, roots: &[Value], runs: usize) -> Vec<Row> {
    let opts = EncodeOptions::default();
    // deDUP roundtrip: decoding must return exactly the original data.
    let back = dedup::decode(&dedup::encode(roots, &opts).unwrap()).expect("decode deDUP");
    assert!(back == roots, "deDUP roundtrip differs on dataset {name}");
    let l4 = EncodeOptions { entropy: true, ..EncodeOptions::default() };
    let back = dedup::decode(&dedup::encode(roots, &l4).unwrap()).expect("decode deDUP L4");
    assert!(back == roots, "deDUP L4 roundtrip differs on dataset {name}");
    let raw = serde_json::to_vec(doc).unwrap();
    assert!(unbrotli(&brotli11(&raw)) == raw, "brotli roundtrip differs on dataset {name}");
    let json_zstd = |level: i32| {
        measure(
            runs,
            || zstd::encode_all(serde_json::to_vec(doc).unwrap().as_slice(), level).unwrap(),
            |b| serde_json::from_slice::<Json>(&zstd::decode_all(b).unwrap()).unwrap(),
        )
    };
    let msgpack_zstd = |level: i32| {
        measure(
            runs,
            || zstd::encode_all(rmp_serde::to_vec(doc).unwrap().as_slice(), level).unwrap(),
            |b| rmp_serde::from_slice::<Json>(&zstd::decode_all(b).unwrap()).unwrap(),
        )
    };

    vec![
        row(
            name,
            "JSON",
            measure(runs, || serde_json::to_vec(doc).unwrap(), |b| serde_json::from_slice::<Json>(b).unwrap()),
        ),
        row(
            name,
            "JSON+gzip",
            measure(
                runs,
                || gzip(&serde_json::to_vec(doc).unwrap()),
                |b| serde_json::from_slice::<Json>(&gunzip(b)).unwrap(),
            ),
        ),
        row(name, "JSON+zstd", json_zstd(3)),
        row(name, "JSON+zstd-19", json_zstd(19)),
        row(
            name,
            "JSON+brotli-11",
            measure(runs, || brotli11(&serde_json::to_vec(doc).unwrap()), |b| serde_json::from_slice::<Json>(&unbrotli(b)).unwrap()),
        ),
        row(
            name,
            "MessagePack",
            measure(runs, || rmp_serde::to_vec(doc).unwrap(), |b| rmp_serde::from_slice::<Json>(b).unwrap()),
        ),
        row(name, "MessagePack+zstd", msgpack_zstd(3)),
        row(name, "MessagePack+zstd-19", msgpack_zstd(19)),
        row(
            name,
            "deDUP",
            measure(runs, || dedup::encode(roots, &opts).unwrap(), |b| dedup::decode(b).unwrap()),
        ),
        row(
            name,
            "deDUP+zstd",
            measure(
                runs,
                || zstd::encode_all(dedup::encode(roots, &opts).unwrap().as_slice(), 3).unwrap(),
                |b| dedup::decode(&zstd::decode_all(b).unwrap()).unwrap(),
            ),
        ),
        row(name, "deDUP L4", measure(runs, || dedup::encode(roots, &l4).unwrap(), |b| dedup::decode(b).unwrap())),
        row(
            name,
            "deDUP L4+zstd",
            measure(
                runs,
                || zstd::encode_all(dedup::encode(roots, &l4).unwrap().as_slice(), 3).unwrap(),
                |b| dedup::decode(&zstd::decode_all(b).unwrap()).unwrap(),
            ),
        ),
    ]
}

/// Writes `dir/<name>.json` and, if the document has records, `dir/small/<name>/{train,test}/<i>.json`
/// with the same split as `run_records`: even records for training, odd ones (at most 1000) for tests.
fn dump_json(dir: &Path, name: &str, doc: &Json) {
    let write = |path: std::path::PathBuf, v: &Json| {
        fs::create_dir_all(path.parent().unwrap()).expect("create dump directory");
        fs::write(path, serde_json::to_vec(v).unwrap()).expect("write dump");
    };
    write(dir.join(format!("{name}.json")), doc);
    if let Some(recs) = records(doc) {
        let small = dir.join("small").join(name);
        for (i, r) in recs.iter().step_by(2).enumerate() {
            write(small.join("train").join(format!("{i:05}.json")), r);
        }
        for (i, r) in recs.iter().skip(1).step_by(2).take(1000).enumerate() {
            write(small.join("test").join(format!("{i:05}.json")), r);
        }
    }
}

/// Records of a document for the small-message benchmark: the top-level array, or the longest
/// array among the values of the top-level object. None below 100 records or if not all objects.
fn records(doc: &Json) -> Option<&Vec<Json>> {
    let best = match doc {
        Json::Array(xs) => Some(xs),
        Json::Object(m) => m.values().filter_map(Json::as_array).max_by_key(|xs| xs.len()),
        _ => None,
    }?;
    (best.len() >= 100 && best.iter().all(Json::is_object)).then_some(best)
}

/// Small messages: every record is a message of its own, so nothing is shared between records
/// except the zstd dictionary, trained on the even records. Every format is measured on the odd
/// ones (at most 1000); sizes and times are totals. Returns the rows and a note on the dictionary.
fn run_records(name: &'static str, recs: &[Json], runs: usize) -> (Vec<Row>, String) {
    let train: Vec<Vec<u8>> = recs.iter().step_by(2).map(|r| serde_json::to_vec(r).unwrap()).collect();
    let test: Vec<&Json> = recs.iter().skip(1).step_by(2).take(1000).collect();
    let roots: Vec<[Value; 1]> = test.iter().map(|r| [to_dedup(r)]).collect();
    let n = test.len();
    // 112640 bytes is the default of `zstd --train`; smaller only if the samples are too few
    let dict = [112_640, 32_768, 8_192, 2_048]
        .iter()
        .find_map(|&size| zstd::dict::from_samples(&train, size).ok())
        .expect("zstd dictionary");
    let cap = test.iter().map(|r| serde_json::to_vec(r).unwrap().len()).max().unwrap();
    let json = |i: usize| serde_json::to_vec(test[i]).unwrap();
    let parse = |b: &[u8]| serde_json::from_slice::<Json>(b).unwrap();
    let with_dict = |level: i32| {
        let c = RefCell::new(Compressor::with_dictionary(level, &dict).unwrap());
        let d = RefCell::new(Decompressor::with_dictionary(&dict).unwrap());
        measure_each(runs, n, |i| c.borrow_mut().compress(&json(i)).unwrap(), |b| parse(&d.borrow_mut().decompress(b, cap).unwrap()))
    };
    let l3 = EncodeOptions::default();
    let l4 = EncodeOptions { entropy: true, ..EncodeOptions::default() };
    for r in &roots {
        assert!(dedup::decode(&dedup::encode(r, &l4).unwrap()).expect("decode deDUP L4") == r, "deDUP L4 roundtrip differs on a record of {name}");
    }
    let rows = vec![
        row(name, "JSON", measure_each(runs, n, json, parse)),
        row(name, "MessagePack", measure_each(runs, n, |i| rmp_serde::to_vec(test[i]).unwrap(), |b| rmp_serde::from_slice::<Json>(b).unwrap())),
        row(name, "JSON+zstd-19", measure_each(runs, n, |i| zstd::bulk::compress(&json(i), 19).unwrap(), |b| parse(&zstd::bulk::decompress(b, cap).unwrap()))),
        row(name, "JSON+brotli-11", measure_each(runs, n, |i| brotli11(&json(i)), |b| parse(&unbrotli(b)))),
        row(name, "JSON+zstd-3+dict", with_dict(3)),
        row(name, "JSON+zstd-19+dict", with_dict(19)),
        row(name, "deDUP", measure_each(runs, n, |i| dedup::encode(&roots[i], &l3).unwrap(), |b| dedup::decode(b).unwrap())),
        row(name, "deDUP L4", measure_each(runs, n, |i| dedup::encode(&roots[i], &l4).unwrap(), |b| dedup::decode(b).unwrap())),
    ];
    let note = format!("- `{name}`: {n} records measured; dictionary of {} bytes trained on {} other records\n", dict.len(), train.len());
    (rows, note)
}

/// The rows as a Markdown table.
fn table(rows: &[Row]) -> String {
    let mut md = String::from("| dataset | format | bytes | % vs JSON | encode ms | decode ms |\n|---|---|--:|--:|--:|--:|\n");
    for r in rows {
        md.push_str(&format!("| {} | {} | {} | {:.1}% | {:.2} | {:.2} |\n", r.dataset, r.format, r.bytes, pct_vs_json(rows, r), r.enc_ms, r.dec_ms));
    }
    md
}

/// Prints the rows to stdout.
fn show(rows: &[Row]) {
    println!("{:<22} {:<20} {:>10} {:>10} {:>11} {:>11}", "dataset", "format", "bytes", "% vs JSON", "encode ms", "decode ms");
    for r in rows {
        println!("{:<22} {:<20} {:>10} {:>9.1}% {:>11.2} {:>11.2}", r.dataset, r.format, r.bytes, pct_vs_json(rows, r), r.enc_ms, r.dec_ms);
    }
}

/// Size as a percentage of the JSON of the same dataset.
fn pct_vs_json(rows: &[Row], r: &Row) -> f64 {
    let base = rows
        .iter()
        .find(|x| x.dataset == r.dataset && x.format == "JSON")
        .map(|x| x.bytes)
        .expect("JSON row present");
    r.bytes as f64 * 100.0 / base as f64
}

fn main() {
    let quick = env::args().any(|a| a == "--quick");
    let (n, runs) = if quick { (500, 1) } else { (10_000, 5) };

    let corpus = env::args().skip_while(|a| a != "--corpus").nth(1);
    // --dump-json DIR: write the compact JSON that the baselines compress, for external tools
    // (scripts/bench_openzl.py), and measure nothing.
    let dump = env::args().skip_while(|a| a != "--dump-json").nth(1).map(std::path::PathBuf::from);
    let mut rows = Vec::new();
    let (mut small, mut notes) = (Vec::new(), String::new());
    let mut each_record = |name: &'static str, doc: &Json| {
        if let Some(recs) = records(doc) {
            let (r, note) = run_records(name, recs, runs);
            small.extend(r);
            notes.push_str(&note);
        }
    };
    if let Some(dir) = &corpus {
        // Each corpus file is a dataset; .ndjson = one root per line.
        let mut files: Vec<_> = fs::read_dir(dir).expect("corpus directory").filter_map(|e| e.ok()).map(|e| e.path()).collect();
        files.sort();
        for path in files {
            let name: &'static str = Box::leak(path.file_stem().unwrap().to_string_lossy().into_owned().into_boxed_str());
            let text = fs::read_to_string(&path).expect("read corpus file");
            let (doc, roots) = if path.extension().is_some_and(|e| e == "ndjson") {
                let recs: Vec<Json> = text.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).expect("NDJSON line")).collect();
                let roots = recs.iter().map(to_dedup).collect();
                (Json::Array(recs), roots)
            } else {
                let doc: Json = serde_json::from_str(&text).expect("JSON");
                let roots = vec![to_dedup(&doc)];
                (doc, roots)
            };
            if let Some(dir) = &dump {
                dump_json(dir, name, &doc);
                continue;
            }
            rows.extend(run_dataset(name, &doc, &roots, runs));
            each_record(name, &doc);
        }
        if dump.is_some() {
            return;
        }
    } else {
        for (name, recs) in [("users", users(n)), ("orders", orders(n)), ("logs", logs(n))] {
            let roots: Vec<Value> = recs.iter().map(to_dedup).collect();
            let doc = Json::Array(recs);
            rows.extend(run_dataset(name, &doc, &roots, runs));
            each_record(name, &doc);
        }
    }

    show(&rows);
    println!("\nsmall messages (one record each)");
    show(&small);

    let mode = if quick { " (--quick)" } else { "" };
    let (title, out) = if corpus.is_some() {
        (format!("# deDUP benchmark on the simdjson-data corpus\n\nTimings are the median of {runs} run(s).\n\n"), "bench_corpus")
    } else {
        (format!("# deDUP benchmark\n\nN = {n} records per dataset, timings are the median of {runs} run(s){mode}.\n\n"), "bench_results")
    };
    let small_title = format!(
        "# deDUP benchmark, small messages\n\nEvery record is encoded as a message of its own: bytes and times are totals over the records \
         measured, timings the median of {runs} run(s){mode}. The zstd dictionary is trained on the even records, every format is \
         measured on the odd ones (at most 1000), and the dictionary bytes are not counted in the sizes.\n\n{notes}\n"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (name, md) in [(out.to_string(), title + &table(&rows)), (format!("{out}_small"), small_title + &table(&small))] {
        let path = root.join(format!("{name}.md"));
        fs::write(&path, md).expect("write benchmark results");
        println!("wrote {}", path.display());
    }
}
