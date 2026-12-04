//! Profilo dell'encoder per livello: cargo run --release --example prof
#[allow(dead_code)]
#[path = "bench.rs"] mod b;
use dedup::{encode, EncodeOptions};
use std::time::Instant;

fn main() {
    let sets = [("users", b::users(10_000)), ("orders", b::orders(10_000)), ("logs", b::logs(10_000))];
    for (name, js) in &sets {
        let vals: Vec<_> = js.iter().map(b::to_dedup).collect();
        let combos = [("nessuno", false, false, false), ("forme", true, false, false),
                      ("forme+ref", true, true, false), ("forme+token", true, false, true), ("tutti", true, true, true)];
        for (label, s, r, t) in combos {
            let o = EncodeOptions { shapes: s, value_refs: r, tokens: t, ..Default::default() };
            let mut best = f64::MAX; let mut len = 0;
            for _ in 0..5 { let t0 = Instant::now(); len = encode(&vals, &o).len(); best = best.min(t0.elapsed().as_secs_f64() * 1e3); }
            println!("{name:7} {label:12} {len:>9} B {best:>8.2} ms");
        }
        tokens_only(&vals);
        if false {
        }
    }
}

/// Tempi del tokenizer da solo, sulle stringhe distinte di un dataset.
#[allow(dead_code)]
pub fn tokens_only(vals: &[dedup::Value]) {
    use ahash::AHashMap;
    fn walk<'a>(v: &'a dedup::Value, m: &mut AHashMap<&'a str, u32>) {
        match v {
            dedup::Value::Str(s) => *m.entry(s.as_str()).or_insert(0) += 1,
            dedup::Value::List(xs) => xs.iter().for_each(|x| walk(x, m)),
            dedup::Value::Map(ps) => ps.iter().for_each(|(_, x)| walk(x, m)),
            _ => {}
        }
    }
    let mut m = AHashMap::new();
    vals.iter().for_each(|v| walk(v, &mut m));
    let mut strs: Vec<(&str, u32)> = m.into_iter().collect();
    strs.sort();
    let t0 = Instant::now();
    let vocab = dedup::tokens::build_vocab(&strs);
    let tb = t0.elapsed().as_secs_f64() * 1e3;
    let t1 = Instant::now();
    let parts: usize = strs.iter().map(|(s, _)| vocab.tokenize(s).len()).sum();
    let tt = t1.elapsed().as_secs_f64() * 1e3;
    let t2 = Instant::now(); let _ac = aho_corasick::AhoCorasick::builder().match_kind(aho_corasick::MatchKind::LeftmostLongest).build(&vocab.tokens).unwrap(); println!("  solo build AC {:.2} ms", t2.elapsed().as_secs_f64()*1e3);
    let short = vocab.tokens.iter().filter(|t| t.len() <= 4).count(); let digits = vocab.tokens.iter().filter(|t| t.bytes().all(|b| b.is_ascii_digit())).count(); println!("  token <=4 byte {short}, solo cifre {digits}, esempi {:?}", &vocab.tokens[..12.min(vocab.tokens.len())]);
    let mut used = vec![0u64; vocab.tokens.len()]; for (s, c) in &strs { for p in vocab.tokenize(s) { if let dedup::tokens::Part::Token(i) = p { used[i as usize] += *c as u64; } } } let never = used.iter().filter(|&&u| u == 0).count(); let once = used.iter().filter(|&&u| u == 1).count(); let legend: usize = vocab.tokens.iter().map(|t| t.len() + 1).sum(); println!("  token mai usati {never}, usati una volta {once}, byte di legenda token ~{legend}");
    println!("  stringhe distinte {:>6}  token {:>5}  build_vocab {tb:>7.2} ms  tokenize {tt:>7.2} ms  parti {parts}", strs.len(), vocab.tokens.len());
}

#[test]
fn iso_conversione() {
    let d = |s: &str| match b::to_dedup(&serde_json::Value::String(s.into())) { dedup::Value::Date(dedup::Date::Timestamp(us)) => Some(us), _ => None };
    assert_eq!(d("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(d("2024-01-01T00:00:00Z"), Some(1_704_067_200_000_000));
    assert_eq!(d("2026-12-04T13:45:07Z"), Some(1_796_391_907_000_000));
    assert_eq!(d("2024-02-29T23:59:59Z"), Some(1_709_251_199_000_000));
    assert_eq!(d("ciao"), None);
}
