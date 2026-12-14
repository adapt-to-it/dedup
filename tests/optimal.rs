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
        assert_eq!(decode(&encode(&roots, &opts).unwrap()).expect("decode"), roots, "seed {seed}");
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

/// Records with numbered ids, as `T1411`, `T1412`: each match is short and pays off only through
/// the repeated distance after it, which the optimal parse never reaches. It must still write
/// no more than level 4, whose greedy parse it keeps on such streams.
#[test]
fn not_larger_than_level4_on_numbered_ids() {
    let roots: Vec<Value> = (0..20_000)
        .map(|i| {
            let tasks = (1..=2).map(|t| Value::Map(vec![("task_id".into(), Value::Str(format!("T{i}{t}")))])).collect();
            Value::Map(vec![("employee_id".into(), Value::Int(i)), ("tasks".into(), Value::List(tasks))])
        })
        .collect();
    let l4 = encode(&roots, &EncodeOptions { entropy: true, ..Default::default() }).unwrap();
    let max = encode(&roots, &EncodeOptions { entropy: true, optimal: true, ..Default::default() }).unwrap();
    assert_eq!(decode(&max).expect("decode"), roots);
    assert!(max.len() <= l4.len(), "max {} > level 4 {}", max.len(), l4.len());
}
