//! Writes the seed corpus of the fuzz targets: the valid and rejected messages of the conformance
//! suite (`conformance/vectors.json`) and the hand-written messages of `tests/golden.rs`.
//! Usage, from `fuzz/`: cargo run --example seed
use std::fs;
use std::path::Path;

#[allow(dead_code, unused_imports)]
#[path = "../../tests/golden.rs"]
mod golden;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex")).collect()
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("../conformance/vectors.json")).expect("vectors.json");
    let j: serde_json::Value = serde_json::from_str(&text).expect("json");
    let mut msgs = vec![golden::example(), golden::blocks(), golden::scalars()];
    for case in j["cases"].as_array().expect("cases") {
        for enc in case["encodings"].as_array().expect("encodings") {
            msgs.push(unhex(enc["hex"].as_str().expect("hex")));
        }
    }
    for v in j["invalid"].as_array().expect("invalid") {
        msgs.push(unhex(v["hex"].as_str().expect("hex")));
    }
    let (dec, blk) = (root.join("corpus/decode"), root.join("corpus/decode_block"));
    fs::create_dir_all(&dec).unwrap();
    fs::create_dir_all(&blk).unwrap();
    for (i, m) in msgs.iter().enumerate() {
        fs::write(dec.join(format!("seed-{i:04}")), m).unwrap();
        // decode_block: first byte = block number
        for b in 0..3u8 {
            let mut x = vec![b];
            x.extend_from_slice(m);
            fs::write(blk.join(format!("seed-{i:04}-{b}")), x).unwrap();
        }
    }
    println!("{} messages → corpus/decode, corpus/decode_block", msgs.len());
}
