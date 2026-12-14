//! Level 4 (entropy) through the public API: strings, keys and mixed shapes.
use dedup::{decode, encode, EncodeOptions, Value};

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn l4() -> EncodeOptions {
    EncodeOptions { entropy: true, ..Default::default() }
}

fn l4_blocks() -> EncodeOptions {
    EncodeOptions { entropy: true, block_roots: 3, ..Default::default() }
}

fn check(roots: &[Value]) {
    for o in [l4(), l4_blocks()] {
        assert_eq!(decode(&encode(roots, &o).unwrap()).unwrap(), roots, "{o:?}");
    }
}

#[test]
fn records_name_url_color() {
    const COLORS: [&str; 5] = ["red", "green", "blue", "amber", "grey"];
    let roots: Vec<Value> = (0..200usize)
        .map(|i| {
            let name = format!("job-{i:03}");
            Value::Map(vec![
                ("name".into(), s(&name)),
                ("url".into(), s(&format!("https://example.org/job/{name}/"))),
                ("color".into(), s(COLORS[i % 5])),
            ])
        })
        .collect();
    check(&roots);
}

#[test]
fn records_int_and_its_text() {
    let mut ids: Vec<i64> = vec![0, 999, 1000, -99, -100, (1i64 << 53) + 1, i64::MAX, i64::MIN];
    ids.extend((1..=100i64).map(|i| i * i * 7919 + i));
    let roots: Vec<Value> = ids
        .iter()
        .map(|id| {
            Value::Map(vec![
                ("id".into(), Value::Int(*id)),
                ("id_str".into(), s(&id.to_string())),
            ])
        })
        .collect();
    check(&roots);
}

#[test]
fn strings_of_many_lengths() {
    let mut texts: Vec<String> = [0usize, 1, 3, 4, 255, 256, 5000]
        .iter()
        .map(|&n| (0..n).map(|i| char::from(b'a' + (i % 26) as u8)).collect())
        .collect();
    texts.extend(["ità", "日本語", "\u{10FFFF}", "\u{FFFD}"].iter().map(|t| t.to_string()));
    let list: Vec<Value> = texts.iter().map(|t| s(t)).collect();
    check(&list);
    let records: Vec<Value> = texts
        .iter()
        .map(|t| Value::Map(vec![("v".into(), s(t)), ("w".into(), s(t))]))
        .collect();
    check(&records);
}

#[test]
fn mixed_types_alternate() {
    let nested = Value::List(vec![s("in"), Value::Int(7)]);
    let map = Value::Map(vec![("k".into(), s("v")), ("n".into(), Value::Int(-3))]);
    let mut list = Vec::new();
    for round in 0..2usize {
        list.extend([
            s(&format!("str-{round}-a")),
            Value::Int(round as i64 - 5),
            s(&format!("str-{round}-b")),
            Value::Null,
            s("ccc"),
            Value::Bool(round == 0),
            s("ddd"),
            Value::Float(2.5 + round as f64),
            s("eee"),
            Value::Bytes(vec![0xFF, 0xFE, 0xFD, 0xD2]),
            s("fff"),
            nested.clone(),
            s("ggg"),
            map.clone(),
            s("hhh"),
        ]);
    }
    check(&list);
}

#[test]
fn maps_with_different_key_sets() {
    let roots = vec![
        Value::Map(vec![("alpha".into(), s("one")), ("beta".into(), Value::Int(2))]),
        Value::Map(vec![("gamma".into(), s("three"))]),
        Value::Map(vec![
            ("x".into(), Value::Int(4)),
            ("y".into(), s("five")),
            ("z".into(), Value::Int(6)),
        ]),
        Value::Map(vec![("beta".into(), Value::Int(7)), ("alpha".into(), s("eight"))]),
        Value::Map(vec![]),
        Value::Map(vec![
            ("delta".into(), s("nine")),
            ("epsilon".into(), s("ten")),
            ("zeta".into(), Value::Int(11)),
            ("eta".into(), Value::Int(12)),
        ]),
    ];
    check(&roots);
}

#[test]
fn lists_of_string_pairs() {
    let roots: Vec<Value> = (0..50usize)
        .map(|i| {
            let first = format!("item-{i}");
            let second = format!("{first} / {first} extended");
            Value::List(vec![s(&first), s(&second)])
        })
        .collect();
    check(&roots);
}

#[test]
fn repeated_and_numeric_text() {
    let roots = vec![
        s("token-7"),
        s("token-7/token-7"),
        Value::Map(vec![("k".into(), s("pre token-7 mid token-7 end"))]),
        Value::Int(12345),
        s("12345"),
        Value::Int(-99),
        Value::List(vec![s("-99"), Value::Int(-99), s("-99")]),
    ];
    check(&roots);
}

/// Level 4: no altered byte or truncation may panic.
#[test]
fn corrupted_and_truncated_never_panic() {
    let roots: Vec<Value> = (0..40usize)
        .map(|i| {
            let name = format!("job-{i:03}");
            Value::Map(vec![
                ("name".into(), s(&name)),
                ("url".into(), s(&format!("https://example.org/job/{name}/"))),
            ])
        })
        .collect();
    let b = encode(&roots, &l4()).unwrap();
    assert_eq!(decode(&b).unwrap(), roots);
    for i in 0..b.len() {
        for x in [0xFFu8, 0x01] {
            let mut c = b.clone();
            c[i] ^= x;
            let _ = decode(&c);
        }
    }
    for n in 0..b.len() {
        let _ = decode(&b[..n]);
    }
}
