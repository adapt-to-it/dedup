//! Decoder: hand-written bytes following SPEC.md → expected values.
use dedup::{decode, decode_block, Date, Decimal, Error, Value};

fn s(x: &str) -> Value { Value::Str(x.into()) }
fn map(p: &[(&str, Value)]) -> Value { Value::Map(p.iter().map(|(k, v)| ((*k).into(), v.clone())).collect()) }

/// SPEC §9: two records with shape F0 and reference V0.
/// The builders are `pub`: the fuzzer reads them for its seed corpus (`fuzz/examples/seed.rs`).
pub fn example() -> Vec<u8> {
    let mut m = b"DDUP".to_vec();
    m.extend_from_slice(&[0x01, 0x03, 0x1D]);
    m.extend_from_slice(b"\x03\x02id\x04nome\x05stato");
    m.extend_from_slice(&[0x01, 0x03, 0x00, 0x01, 0x02]);
    m.extend_from_slice(b"\x01\x46attivo");
    m.push(0x00);
    m.extend_from_slice(&[0x00, 0x01, 0x12, 0x72]);
    m.extend_from_slice(b"\x90\x11\x45Mario\xA0\x90\x12\x44Luca\xA0");
    assert_eq!(m.len(), 57);
    m
}

/// Global tokens, legend delta in block 2, index and trailer.
pub fn blocks() -> Vec<u8> {
    let mut m = b"DDUP".to_vec();
    m.extend_from_slice(&[0x01, 0x16, 0x10]);
    m.extend_from_slice(b"\x01\x05stato\x00\x00\x01\x05attiv");
    m.extend_from_slice(b"\x00\x02\x0A\x52\x00\x03o\x81\x00\x52\x00\x03a");
    m.extend_from_slice(b"\x02\x0D\x01\x04nota\x00\x01\x43xyz\x00");
    m.extend_from_slice(b"\x01\x08\x82\x01\xA0\x00\x52\x00\x03i");
    m.extend_from_slice(&[0x02, 0x17, 0x02, 0x24, 0x01]);
    m.extend_from_slice(&61u64.to_le_bytes());
    assert_eq!(m.len(), 74);
    m
}

#[test]
fn spec_example() {
    let want = vec![Value::List(vec![
        map(&[("id", Value::Int(1)), ("nome", s("Mario")), ("stato", s("attivo"))]),
        map(&[("id", Value::Int(2)), ("nome", s("Luca")), ("stato", s("attivo"))]),
    ])];
    assert_eq!(decode(&example()).unwrap(), want);
}

#[test]
fn tokens_delta_index() {
    let b2 = map(&[("nota", s("xyz")), ("stato", s("attivi"))]);
    let want = vec![s("attivo"), map(&[("stato", s("attiva"))]), b2.clone()];
    let m = blocks();
    assert_eq!(decode(&m).unwrap(), want);
    assert_eq!(decode_block(&m, 0).unwrap(), want[..2].to_vec());
    assert_eq!(decode_block(&m, 1).unwrap(), vec![b2]);
    assert_eq!(decode_block(&m, 2), Err(Error::BadBlock));
}

/// Scalars of every type in a message with an empty legend.
pub fn scalars() -> Vec<u8> {
    let mut m = b"DDUP".to_vec();
    m.extend_from_slice(&[0x01, 0x00, 0x00, 0x00, 0x01, 0x1C, 0x79]);
    m.extend_from_slice(&[0xB0, 0x80, 0x89, 0x7A, 0xC0, 0xF2, 0xC0, 0x01, 0x02, 0xB2, 0xF0, 0xA8, 0x02]);
    m.extend_from_slice(&[0x24, 0x1F, 0xAC, 0x02, 0x30, 0x00, 0x00, 0xC0, 0x3F, 0x02, 0x00, 0x62, 0x01, 0x02]);
    m
}

#[test]
fn scalars_without_legend() {
    let m = scalars();
    let want = vec![Value::List(vec![
        Value::Date(Date::Timestamp(1_000_000)),
        Value::Decimal(Decimal { mantissa: 12345, scale: 2 }),
        Value::Date(Date::Day(19000)),
        Value::Int(-5),
        Value::Int(300),
        Value::Float(1.5),
        Value::Bool(true),
        Value::Null,
        Value::Bytes(vec![1, 2]),
    ])];
    assert_eq!(decode(&m).unwrap(), want);
}

#[test]
fn rejects() {
    let mut m = example();
    m[0] = b'X';
    assert_eq!(decode(&m), Err(Error::BadMagic));

    for v in [0u8, 2] {
        let mut m = example();
        m[4] = v;
        assert_eq!(decode(&m), Err(Error::UnsupportedVersion(v)));
    }

    let mut m = example();
    m[5] |= 0x80;
    assert_eq!(decode(&m), Err(Error::ReservedFlag));

    let m = example();
    assert!(decode(&m[..m.len() - 1]).is_err());

    let mut m = example();
    m[56] = 0xA5;
    assert_eq!(decode(&m), Err(Error::BadIndex));

    assert_eq!(decode_block(&example(), 0), Err(Error::BadBlock));
}
