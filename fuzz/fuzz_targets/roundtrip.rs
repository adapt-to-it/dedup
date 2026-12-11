//! Arbitrary `Value`s and `EncodeOptions` → `encode` → `decode` must give back the same roots
//! (floats compared by bits). With an index, the blocks read one by one must give them back too.
#![no_main]
use arbitrary::{Result, Unstructured};
use dedup::{Date, Decimal, EncodeOptions, Value};
use libfuzzer_sys::fuzz_target;

/// Below the decoder's nesting limit (`MAX_DEPTH`), which a valid message never reaches.
const DEPTH: usize = 32;
/// Small pools, so that keys, shapes and strings repeat and every level finds something to share.
const KEYS: [&str; 6] = ["id", "name", "type", "value", "", "ключ"];
const STRS: [&str; 6] = ["red", "green", "the cat sleeps on the sofa", "", "日本語", "red green"];

fn text(u: &mut Unstructured, pool: &[&str]) -> Result<String> {
    Ok(if u.ratio(3, 4)? { (*u.choose(pool)?).to_string() } else { u.arbitrary()? })
}

fn value(u: &mut Unstructured, depth: usize) -> Result<Value> {
    let top = if depth >= DEPTH { 9 } else { 11 };
    Ok(match u.int_in_range(0..=top)? {
        0 => Value::Null,
        1 => Value::Bool(u.arbitrary()?),
        2 => Value::Int(if u.arbitrary()? { u.int_in_range(-300..=300)? } else { u.arbitrary()? }),
        3 => Value::Float(f64::from_bits(u.arbitrary()?)),
        4 | 5 => Value::Str(text(u, &STRS)?),
        6 => Value::Bytes(u.arbitrary()?),
        7 => Value::Date(match u.int_in_range(0..=3)? {
            0 => Date::Timestamp(u.arbitrary()?),
            1 => Date::TimestampTz { micros: u.arbitrary()?, offset_min: u.arbitrary()? },
            2 => Date::Day(u.arbitrary()?),
            _ => Date::Time(u.arbitrary()?),
        }),
        8 | 9 => Value::Decimal(Decimal { mantissa: u.arbitrary()?, scale: u.arbitrary()? }),
        10 => Value::List(items(u, |u| value(u, depth + 1))?),
        _ => Value::Map(items(u, |u| Ok((text(u, &KEYS)?.into(), value(u, depth + 1)?)))?),
    })
}

fn items<T>(u: &mut Unstructured, mut f: impl FnMut(&mut Unstructured) -> Result<T>) -> Result<Vec<T>> {
    let n = u.int_in_range(0..=12u8)?;
    (0..n).map(|_| f(u)).collect()
}

fn options(u: &mut Unstructured) -> Result<EncodeOptions> {
    Ok(EncodeOptions {
        shapes: u.arbitrary()?,
        value_refs: u.arbitrary()?,
        tokens: u.arbitrary()?,
        block_roots: u.int_in_range(0..=4)?,
        index: u.arbitrary()?,
        crc: u.arbitrary()?,
        legend_copy_every: u.int_in_range(0..=3)?,
        entropy: u.arbitrary()?,
        plain: u.arbitrary()?,
        optimal: u.arbitrary()?,
    })
}

/// Equality of the data model, with floats compared by bits (NaN payloads, -0.0).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => x.to_bits() == y.to_bits(),
        (Value::List(x), Value::List(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Map(x), Value::Map(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|((k, p), (l, q))| k == l && same(p, q))
        }
        _ => a == b,
    }
}

fn same_all(a: &[Value], b: &[Value]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| same(p, q))
}

fuzz_target!(|data: &[u8]| {
    let mut u = Unstructured::new(data);
    let Ok(opts) = options(&mut u) else { return };
    let Ok(roots) = items(&mut u, |u| value(u, 0)) else { return };
    let bytes = dedup::encode(&roots, &opts);
    let back = dedup::decode(&bytes).unwrap_or_else(|e| panic!("decode failed: {e:?}\n{opts:?}\n{roots:?}"));
    assert!(same_all(&roots, &back), "roundtrip differs\n{opts:?}\n{roots:?}\n{back:?}");
    // the budget's accounting must not change what is decoded
    let limited = dedup::decode_with_limit(&bytes, u64::MAX).expect("decode_with_limit");
    assert!(same_all(&back, &limited), "decode_with_limit differs");
    if opts.index {
        let reader = dedup::BlockReader::new(&bytes).expect("BlockReader");
        let mut blocks = Vec::new();
        for i in 0..reader.len() {
            let b = reader.block(i).expect("block");
            let one = dedup::decode_block(&bytes, i).expect("decode_block");
            assert!(same_all(&one, &b), "decode_block and BlockReader differ");
            blocks.extend(b);
        }
        assert!(same_all(&roots, &blocks), "blocks differ\n{opts:?}\n{roots:?}\n{blocks:?}");
    }
});
