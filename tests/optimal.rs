//! Optimal LZ parsing (`EncodeOptions::optimal`) on blocks of real size: the unit tests of the
//! library run with a 4 KB block cap, too small to reach the binary-tree match finder's limits.
use dedup::{decode, encode, EncodeOptions, Value};

/// Texts of one repeated byte around a single different one: many suffixes equal up to the
/// truncated maximum length, which breaks the tree order the match finder walks.
#[test]
fn long_runs_roundtrip() {
    // seeds whose data broke a match finder that trusted the tree order for match lengths
    for seed in [2, 3] {
        let roots = long_runs(seed);
        let opts = EncodeOptions { entropy: true, optimal: true, ..Default::default() };
        assert_eq!(decode(&encode(&roots, &opts)).expect("decode"), roots, "seed {seed}");
    }
}

fn long_runs(seed: u64) -> Vec<Value> {
    // splitmix64
    let mut x = seed;
    let mut next = move |m: u64| {
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % m
    };
    (0..5_000)
        .map(|i| {
            let text = format!("{}b{}", "a".repeat(next(601) as usize), "a".repeat(next(601) as usize));
            Value::Map(vec![("text".into(), Value::Str(text)), ("id".into(), Value::Int(i))])
        })
        .collect()
}
