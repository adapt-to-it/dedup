//! Encoder: data → bytes → identical data, with various options.
use dedup::{decode, decode_block, encode, BlockReader, Date, Decimal, EncodeOptions, Error, Value};

fn s(x: &str) -> Value { Value::Str(x.into()) }

fn sample() -> Vec<Value> {
    let statuses = ["attivo", "attiva", "attivi", "attività", "sospeso"];
    let cities = ["Milano", "Roma", "Torino", "Bari"];
    let mut roots = Vec::new();
    for i in 0..40i64 {
        roots.push(Value::Map(vec![
            ("id".into(), Value::Int(i * 37 - 500)),
            ("nome".into(), s(&format!("utente_{i}"))),
            ("email".into(), s(&format!("utente{i}@esempio.it"))),
            ("stato".into(), s(statuses[i as usize % 5])),
            ("citta".into(), s(cities[i as usize % 4])),
            ("tag".into(), Value::List(vec![s("cliente"), s(if i % 2 == 0 { "premium" } else { "base" })])),
            ("saldo".into(), Value::Decimal(Decimal { mantissa: (i as i128) * 1999 - 7, scale: 2 })),
            ("creato".into(), Value::Date(Date::Timestamp(1_700_000_000_000_000 + i * 1_000_000))),
        ]));
    }
    roots.push(Value::List(vec![
        Value::Null, Value::Bool(false), Value::Bool(true),
        Value::Int(0), Value::Int(14), Value::Int(15), Value::Int(16), Value::Int(-1), Value::Int(-15), Value::Int(-16),
        Value::Int(i64::MAX), Value::Int(i64::MIN),
        Value::Float(1.5), Value::Float(0.1), Value::Float(-1e300), Value::Float(f64::INFINITY),
        s(""), s("é"), s("😀 emoji"), s(&"lungo".repeat(50)),
        Value::Bytes(vec![]), Value::Bytes((0..=255).collect()),
        Value::List(vec![]), Value::Map(vec![]),
        Value::Date(Date::TimestampTz { micros: -86_400_000_000, offset_min: 60 }),
        Value::Date(Date::Day(-3)), Value::Date(Date::Time(43_200_000_000)),
        Value::Decimal(Decimal { mantissa: i128::MAX, scale: 30 }),
        Value::Decimal(Decimal { mantissa: -(1i128 << 80), scale: 0 }),
        Value::Map(vec![("a".into(), Value::Map(vec![("b".into(), Value::List(vec![Value::Map(vec![("c".into(), s("attivo"))])]))]))]),
    ]));
    roots.push(s("attivo"));
    roots
}

fn off() -> EncodeOptions {
    EncodeOptions { shapes: false, value_refs: false, tokens: false, ..Default::default() }
}

fn blocks() -> EncodeOptions {
    EncodeOptions { block_roots: 3, index: true, crc: true, legend_copy_every: 2, ..Default::default() }
}

#[test]
fn default_options() {
    let r = sample();
    assert_eq!(decode(&encode(&r, &EncodeOptions::default()).unwrap()).unwrap(), r);
}

#[test]
fn all_levels_off() {
    let r = sample();
    assert_eq!(decode(&encode(&r, &off()).unwrap()).unwrap(), r);
}

#[test]
fn each_level_alone() {
    let r = sample();
    for o in [
        EncodeOptions { shapes: true, ..off() },
        EncodeOptions { value_refs: true, ..off() },
        EncodeOptions { tokens: true, ..off() },
    ] {
        assert_eq!(decode(&encode(&r, &o).unwrap()).unwrap(), r, "{o:?}");
    }
}

#[test]
fn empty_and_single() {
    for r in [vec![], vec![Value::Null], vec![s("x")]] {
        assert_eq!(decode(&encode(&r, &EncodeOptions::default()).unwrap()).unwrap(), r);
        assert_eq!(decode(&encode(&r, &blocks()).unwrap()).unwrap(), r);
    }
}

#[test]
fn blocks_index_crc_copy() {
    let r = sample();
    let b = encode(&r, &blocks()).unwrap();
    assert_eq!(decode(&b).unwrap(), r);
    assert_eq!(decode_block(&b, 0).unwrap(), r[0..3].to_vec());
    assert_eq!(decode_block(&b, 5).unwrap(), r[15..18].to_vec());
    let last = (r.len() - 1) / 3;
    assert_eq!(decode_block(&b, last).unwrap(), r[last * 3..].to_vec());
    assert_eq!(decode_block(&b, last + 1), Err(Error::BadBlock));
}

#[test]
fn block_reader_matches_decode_block() {
    let r = sample();
    // legend copies every 2 blocks: a block read alone must not keep an earlier block's copy
    for o in [blocks(), EncodeOptions { entropy: true, ..blocks() }] {
        let b = encode(&r, &o).unwrap();
        let reader = BlockReader::new(&b).unwrap();
        assert_eq!(reader.len(), r.len().div_ceil(3));
        assert!(!reader.is_empty());
        // out of order, and each block twice
        for i in (0..reader.len()).rev().chain(0..reader.len()) {
            assert_eq!(reader.block(i), decode_block(&b, i));
        }
        assert_eq!(reader.block(reader.len()).unwrap_err(), Error::BadBlock);
    }
    let plain = encode(&r, &EncodeOptions::default()).unwrap();
    assert_eq!(BlockReader::new(&plain).err(), Some(Error::BadBlock));
}

#[test]
fn crc_detects_corruption() {
    let r = sample();
    let o = EncodeOptions { crc: true, ..Default::default() };
    let mut b = encode(&r, &o).unwrap();
    let n = b.len();
    b[n - 5] ^= 0x01; // last data byte, before the 4 CRC bytes
    assert_eq!(decode(&b), Err(Error::Crc));
}

#[test]
fn dedup_pays_off() {
    let r = sample();
    let full = encode(&r, &EncodeOptions::default()).unwrap().len();
    let plain = encode(&r, &off()).unwrap().len();
    assert!(full * 10 < plain * 7, "full={full} plain={plain}");
}

#[test]
fn level4_entropy() {
    let r = sample();
    for o in [
        EncodeOptions { entropy: true, ..Default::default() },
        EncodeOptions { entropy: true, ..off() },
        EncodeOptions { entropy: true, ..blocks() },
    ] {
        assert_eq!(decode(&encode(&r, &o).unwrap()).unwrap(), r, "{o:?}");
    }
    let empty: Vec<dedup::Value> = Vec::new();
    let o = EncodeOptions { entropy: true, ..Default::default() };
    assert_eq!(decode(&encode(&empty, &o).unwrap()).unwrap(), empty);
}

#[test]
fn float_exact_decimals() {
    // Every float must come back with the same bits, whatever form the encoder picks.
    let mut xs = vec![-65.61, 0.1, 0.5, 1.0, -0.0, 0.0, 1e22, 1e23, 1e-7, 123456.789, 3.141592653589793,
        0.1 + 0.2, -65.61361699999998, 43.42027300000001, -5e-324, 1.1 * 3.0, 59.970000000000006,
        f64::MAX, f64::MIN_POSITIVE, 5e-324, 9007199254740993.0, -45.123456789012345, 2.5e-300, f64::NAN, f64::INFINITY];
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for i in 0..20_000 {
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        xs.push(match i % 3 {
            0 => f64::from_bits(x),
            1 => (x % 2_000_000) as f64 / 10f64.powi((x % 9) as i32) - 1000.0,
            // a decimal moved by a few bit patterns, as arithmetic leaves it
            _ => f64::from_bits((((x % 2_000_000) as f64 / 1e6 - 1.0).to_bits() as i64 + (x >> 40) as i64 % 80 - 40) as u64),
        });
    }
    let mut roots: Vec<Value> = xs.iter().map(|&f| Value::Float(f)).collect();
    // the same floats as coordinate pairs and triples: short lists inside a list
    for n in [2, 3] {
        roots.push(Value::List(xs.chunks_exact(n).map(|c| Value::List(c.iter().map(|&f| Value::Float(f)).collect())).collect()));
    }
    fn same(a: &Value, b: &Value) {
        match (a, b) {
            (Value::Float(p), Value::Float(q)) => assert_eq!(p.to_bits(), q.to_bits(), "{p} → {q}"),
            (Value::List(p), Value::List(q)) => {
                assert_eq!(p.len(), q.len());
                p.iter().zip(q).for_each(|(x, y)| same(x, y));
            }
            _ => panic!("type changed"),
        }
    }
    for o in [EncodeOptions::default(), EncodeOptions { entropy: true, ..EncodeOptions::default() }] {
        let back = decode(&encode(&roots, &o).unwrap()).expect("decode");
        assert_eq!(back.len(), roots.len());
        roots.iter().zip(&back).for_each(|(a, b)| same(a, b));
    }
    // -65.61 takes 4 bytes (tag, mantissa, scale) instead of 9
    let one = encode(&[Value::Float(-65.61)], &EncodeOptions { shapes: false, value_refs: false, tokens: false, ..EncodeOptions::default() }).unwrap();
    let wide = encode(&[Value::Float(std::f64::consts::PI)], &EncodeOptions { shapes: false, value_refs: false, tokens: false, ..EncodeOptions::default() }).unwrap();
    assert_eq!(wide.len() - one.len(), 5);
    // 43.42027300000001 is one bit pattern above 43.420273: 7 bytes instead of 9
    let off = encode(&[Value::Float(43.42027300000001)], &EncodeOptions { shapes: false, value_refs: false, tokens: false, ..EncodeOptions::default() }).unwrap();
    assert_eq!(wide.len() - off.len(), 2);
}

/// Level 4, decoding directly from the columns: no altered byte or truncation may panic.
#[test]
fn l4_corrupted_never_panics() {
    let mut r = sample();
    // coordinate pairs with offsets and nested short lists: tuple streams and the offset stream
    r.push(Value::List(
        (0..60)
            .map(|i| {
                let (x, y) = (-65.5 - i as f64 * 0.000137, (43.25 + i as f64 * 0.000011) * 1.0000000000000002);
                Value::List(vec![Value::Float(x), Value::Float(y), Value::List(vec![Value::Int(i), s("a")])])
            })
            .collect(),
    ));
    let o = EncodeOptions { entropy: true, value_refs: false, tokens: false, ..Default::default() };
    let b = encode(&r, &o).unwrap();
    assert_eq!(decode(&b).unwrap(), r);
    for i in 0..b.len() {
        for x in [0x01u8, 0x80, 0xFF] {
            let mut c = b.clone();
            c[i] ^= x;
            let _ = decode(&c);
        }
        let _ = decode(&b[..i]);
    }
}
