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
    }
}
