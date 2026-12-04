//! Encoder: dati → byte → dati identici, con varie opzioni.
use dedup::{decode, decode_block, encode, Date, Decimal, EncodeOptions, Error, Value};

fn s(x: &str) -> Value { Value::Str(x.into()) }

fn sample() -> Vec<Value> {
    let stati = ["attivo", "attiva", "attivi", "attività", "sospeso"];
    let citta = ["Milano", "Roma", "Torino", "Bari"];
    let mut roots = Vec::new();
    for i in 0..40i64 {
        roots.push(Value::Map(vec![
            ("id".into(), Value::Int(i * 37 - 500)),
            ("nome".into(), s(&format!("utente_{i}"))),
            ("email".into(), s(&format!("utente{i}@esempio.it"))),
            ("stato".into(), s(stati[i as usize % 5])),
            ("citta".into(), s(citta[i as usize % 4])),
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
    assert_eq!(decode(&encode(&r, &EncodeOptions::default())).unwrap(), r);
}

#[test]
fn all_levels_off() {
    let r = sample();
    assert_eq!(decode(&encode(&r, &off())).unwrap(), r);
}

#[test]
fn each_level_alone() {
    let r = sample();
    for o in [
        EncodeOptions { shapes: true, ..off() },
        EncodeOptions { value_refs: true, ..off() },
        EncodeOptions { tokens: true, ..off() },
    ] {
        assert_eq!(decode(&encode(&r, &o)).unwrap(), r, "{o:?}");
    }
}

#[test]
fn empty_and_single() {
    for r in [vec![], vec![Value::Null], vec![s("x")]] {
        assert_eq!(decode(&encode(&r, &EncodeOptions::default())).unwrap(), r);
        assert_eq!(decode(&encode(&r, &blocks())).unwrap(), r);
    }
}

#[test]
fn blocks_index_crc_copy() {
    let r = sample();
    let b = encode(&r, &blocks());
    assert_eq!(decode(&b).unwrap(), r);
    assert_eq!(decode_block(&b, 0).unwrap(), r[0..3].to_vec());
    assert_eq!(decode_block(&b, 5).unwrap(), r[15..18].to_vec());
    let last = (r.len() - 1) / 3;
    assert_eq!(decode_block(&b, last).unwrap(), r[last * 3..].to_vec());
    assert_eq!(decode_block(&b, last + 1), Err(Error::BadBlock));
}

#[test]
fn crc_detects_corruption() {
    let r = sample();
    let o = EncodeOptions { crc: true, ..Default::default() };
    let mut b = encode(&r, &o);
    let n = b.len();
    b[n - 5] ^= 0x01; // ultimo byte di dati, prima dei 4 byte di CRC
    assert_eq!(decode(&b), Err(Error::Crc));
}

#[test]
fn dedup_pays_off() {
    let r = sample();
    let full = encode(&r, &EncodeOptions::default()).len();
    let plain = encode(&r, &off()).len();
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
        assert_eq!(decode(&encode(&r, &o)).unwrap(), r, "{o:?}");
    }
    let empty: Vec<dedup::Value> = Vec::new();
    let o = EncodeOptions { entropy: true, ..Default::default() };
    assert_eq!(decode(&encode(&empty, &o)).unwrap(), empty);
}
