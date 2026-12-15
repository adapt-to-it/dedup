//! Memory budget of `decode_with_limit` (SPEC §14), with inputs found by the fuzzer (`fuzz/`).
//! A counting allocator measures the peak of each decode: the budget must stop a bomb before
//! it allocates, not after.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

use dedup::{decode, decode_block_with_limit, decode_with_limit, encode, BlockReader, EncodeOptions, Error, Value};

struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// The tests measure one at a time: the counters are global.
static SERIAL: Mutex<()> = Mutex::new(());

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            PEAK.fetch_max(NOW.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
        NOW.fetch_sub(l.size(), Relaxed);
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

/// Result of `f` and the bytes it allocated at its peak, above what was live before.
fn peak<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let base = NOW.load(Relaxed);
    PEAK.store(base, Relaxed);
    let out = f();
    (out, PEAK.load(Relaxed) - base)
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

const MIB: u64 = 1 << 20;

/// Level 4, one root: a list of 10 million nulls in 38 bytes (LZ, one literal and one long match).
const NULLS_38: &str = "4444555001080000011c0285ade204030106007f80ade20400010206010236010200037b9618";

#[test]
fn level4_bomb_is_stopped_before_allocating() {
    let _g = SERIAL.lock().unwrap();
    let m = unhex(NULLS_38);
    assert_eq!(m.len(), 38);
    let (r, used) = peak(|| decode_with_limit(&m, MIB));
    assert_eq!(r, Err(Error::Limit));
    assert!(used < 2 * MIB as usize, "{used} bytes allocated with a 1 MiB budget");
    // it is a valid message: with enough budget it decodes
    let (r, _) = peak(|| decode_with_limit(&m, 1 << 30));
    match r.unwrap().as_slice() {
        [Value::List(items)] => assert!(items.len() == 10_000_000 && items.iter().all(|v| *v == Value::Null)),
        other => panic!("unexpected roots: {}", other.len()),
    }
}

/// Found by the fuzzer: message without legend whose single stream is in mode 2 (one byte repeated),
/// 52 405 806 null tags in 12 bytes. `decode` takes them all: 1.7 GB of `Value`.
#[test]
fn rle_bomb_is_stopped_before_allocating() {
    let _g = SERIAL.lock().unwrap();
    let m = unhex("444455500180aeccfe180200");
    let (r, used) = peak(|| decode_with_limit(&m, MIB));
    assert_eq!(r, Err(Error::Limit));
    assert!(used < 2 * MIB as usize, "{used} bytes allocated with a 1 MiB budget");
    // the stream alone is over the budget: rejected before it is expanded
    let (r, used) = peak(|| decode_with_limit(&m, 16 * MIB));
    assert_eq!(r, Err(Error::Limit));
    assert!(used < 64 * MIB as usize, "{used} bytes allocated with a 16 MiB budget");
}

/// Level 2: a 10 kB string referenced 1000 times takes 10 MB once decoded.
#[test]
fn value_references_are_charged() {
    let _g = SERIAL.lock().unwrap();
    let s = Value::Str("x".repeat(10_000));
    let m = encode(&[Value::List(vec![s; 1000])], &EncodeOptions::default()).unwrap();
    assert!(m.len() < 20_000, "the string should be shared: {} bytes", m.len());
    let (r, used) = peak(|| decode_with_limit(&m, MIB));
    assert_eq!(r, Err(Error::Limit));
    assert!(used < 2 * MIB as usize, "{used} bytes allocated with a 1 MiB budget");
    assert_eq!(decode_with_limit(&m, 64 * MIB), decode(&m));
}

/// Blocks read one by one have the budget too, both through `decode_block` and `BlockReader`.
#[test]
fn block_access_is_limited() {
    let _g = SERIAL.lock().unwrap();
    let roots = vec![Value::List(vec![Value::Null; 1_000_000]); 3];
    let opts = EncodeOptions { entropy: true, block_roots: 1, index: true, ..Default::default() };
    let m = encode(&roots, &opts).unwrap();
    assert!(m.len() < 1000, "{} bytes", m.len());
    let reader = BlockReader::with_limit(&m, MIB).unwrap();
    assert_eq!(reader.len(), 3);
    for i in 0..3 {
        let (r, used) = peak(|| reader.block(i));
        assert_eq!(r, Err(Error::Limit));
        assert!(used < 2 * MIB as usize, "{used} bytes allocated with a 1 MiB budget");
        assert_eq!(decode_block_with_limit(&m, i, MIB), Err(Error::Limit));
        assert_eq!(decode_block_with_limit(&m, i, 64 * MIB).unwrap(), roots[i..i + 1].to_vec());
    }
    assert_eq!(BlockReader::with_limit(&m, 64 * MIB).unwrap().block(2).unwrap(), roots[2..].to_vec());
}

/// Real data decodes the same with a budget, at every level; a tiny budget stops it; after a
/// decode with a budget, `decode` has none.
#[test]
fn ordinary_messages_are_unchanged() {
    let _g = SERIAL.lock().unwrap();
    let rec = |i: i64| {
        Value::Map(vec![
            ("id".into(), Value::Int(i)),
            ("name".into(), Value::Str(format!("user-{}", i % 7))),
            ("tags".into(), Value::List(vec![Value::Str("a".into()), Value::Bytes(vec![1, 2, 3])])),
        ])
    };
    let roots: Vec<Value> = (0..300).map(rec).collect();
    let levels = [
        EncodeOptions { shapes: false, value_refs: false, tokens: false, ..Default::default() },
        EncodeOptions::default(),
        EncodeOptions { entropy: true, ..Default::default() },
        EncodeOptions { entropy: true, block_roots: 50, index: true, crc: true, legend_copy_every: 2, ..Default::default() },
    ];
    for opts in &levels {
        let m = encode(&roots, opts).unwrap();
        assert_eq!(decode_with_limit(&m, 64 * MIB).as_ref(), Ok(&roots), "{opts:?}");
        assert_eq!(decode_with_limit(&m, 1000), Err(Error::Limit), "{opts:?}");
        assert_eq!(decode(&m).as_ref(), Ok(&roots), "{opts:?}");
    }
}
