//! Equality of decoded values for the targets: like `==`, but floats compare by bits, so a NaN
//! equals itself (and `-0.0` differs from `0.0`).
use dedup::{Error, Value};

pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => x.to_bits() == y.to_bits(),
        (Value::List(x), Value::List(y)) => same_all(x, y),
        (Value::Map(x), Value::Map(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|((k, p), (l, q))| k == l && same(p, q))
        }
        _ => a == b,
    }
}

pub fn same_all(a: &[Value], b: &[Value]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| same(p, q))
}

#[allow(dead_code)]
pub fn same_result(a: &Result<Vec<Value>, Error>, b: &Result<Vec<Value>, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => same_all(x, y),
        _ => a == b,
    }
}
