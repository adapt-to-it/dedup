//! WebAssembly binding: same API and same mapping as the napi binding (see bindings/js_cases.mjs).
use dedup::{EncodeOptions, Value};
use dedup::decode::MAX_DEPTH;

/// The only encode error: a value inside more than MAX_DEPTH containers, which no decoder accepts.
const TOO_DEEP: &str = "nesting deeper than 512 levels";
use js_sys::{Array, BigInt, Map, Object, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;

/// Safe integers in JS: outside this range an integer comes out as a BigInt.
const MAX_SAFE: f64 = 9007199254740991.0;
const MAX_SAFE_I: i64 = 9007199254740991;

fn err(msg: &str) -> JsValue {
    js_sys::Error::new(msg).into()
}

/// Options `{ level4?: boolean, optimal?: boolean }`: level 4 unless `level4` is false; optimal
/// LZ parsing (smaller, slower to write) only when `optimal` is true, and only with level 4.
fn encode_opts(opts: &JsValue) -> Result<EncodeOptions, JsValue> {
    if opts.is_undefined() || opts.is_null() {
        return Ok(EncodeOptions { entropy: true, ..Default::default() });
    }
    if !opts.is_object() {
        return Err(err("opts must be an object"));
    }
    let flag = |name: &str, absent: bool| -> Result<bool, JsValue> {
        let v = Reflect::get(opts, &JsValue::from_str(name))?;
        if v.is_undefined() {
            return Ok(absent);
        }
        v.as_bool().ok_or_else(|| err(&format!("{name} must be a boolean")))
    };
    let entropy = flag("level4", true)?;
    let optimal = entropy && flag("optimal", false)?;
    Ok(EncodeOptions { entropy, optimal, ..Default::default() })
}

/// `maxBytes` of the decode options: `None` without options or without the field.
fn decode_limit(opts: &JsValue) -> Result<Option<u64>, JsValue> {
    if opts.is_undefined() || opts.is_null() {
        return Ok(None);
    }
    if !opts.is_object() {
        return Err(err("opts must be an object"));
    }
    let v = Reflect::get(opts, &JsValue::from_str("maxBytes"))?;
    if v.is_undefined() {
        return Ok(None);
    }
    let n = v.as_f64().ok_or_else(|| err("maxBytes must be a number"))?;
    if !(n >= 0.0 && n <= 9007199254740991.0 && n.fract() == 0.0) {
        return Err(err("maxBytes must be a non-negative safe integer"));
    }
    Ok(Some(n as u64))
}

/// Decimal text of a JavaScript BigInt.
fn bigint_text(v: &JsValue) -> Result<String, JsValue> {
    let big = v.dyn_ref::<BigInt>().ok_or_else(|| err("expected a BigInt"))?;
    let text = big.to_string(10).map_err(|_| err("BigInt not convertible"))?;
    Ok(String::from(text))
}

/// `depth` is the nesting of `v` (roots at 0): beyond `MAX_DEPTH` the value is refused before
/// recursing further, so a deep input can neither overflow the stack nor give an unreadable message.
fn to_value(v: &JsValue, depth: usize) -> Result<Value, JsValue> {
    if depth > MAX_DEPTH {
        return Err(err(TOO_DEEP));
    }
    if v.is_undefined() || v.is_null() {
        return Ok(Value::Null);
    }
    if let Some(b) = v.as_bool() {
        return Ok(Value::Bool(b));
    }
    if let Some(n) = v.as_f64() {
        // Safe integers other than -0 become Int; everything else (fractions, NaN, infinities, -0) becomes Float.
        let int = n.fract() == 0.0 && n.abs() <= MAX_SAFE && !(n == 0.0 && n.is_sign_negative());
        return Ok(if int { Value::Int(n as i64) } else { Value::Float(n) });
    }
    if let Some(s) = v.as_string() {
        return Ok(Value::Str(s));
    }
    if v.is_bigint() {
        let i = bigint_text(v)?
            .parse::<i64>()
            .map_err(|_| err("BigInt out of i64 range"))?;
        return Ok(Value::Int(i));
    }
    if v.is_function() || v.is_symbol() {
        return Err(err("unsupported type: functions and symbols"));
    }
    if Array::is_array(v) {
        let arr = v.unchecked_ref::<Array>();
        let mut out = Vec::new();
        for i in 0..arr.length() {
            out.push(to_value(&arr.get(i), depth + 1)?);
        }
        return Ok(Value::List(out));
    }
    if let Some(u) = v.dyn_ref::<Uint8Array>() {
        return Ok(Value::Bytes(u.to_vec()));
    }
    if let Some(d) = v.dyn_ref::<js_sys::Date>() {
        let ms = d.get_time();
        if ms.is_nan() {
            return Err(err("invalid Date"));
        }
        return Ok(Value::Date(dedup::Date::Timestamp((ms as i64) * 1000)));
    }
    if let Some(m) = v.dyn_ref::<Map>() {
        let mut pairs: Vec<(JsValue, JsValue)> = Vec::new();
        m.for_each(&mut |val: JsValue, key: JsValue| pairs.push((key, val)));
        let mut out = Vec::new();
        for (k, val) in pairs {
            let key = k.as_string().ok_or_else(|| err("Map key is not a string"))?;
            out.push((key.into(), to_value(&val, depth + 1)?));
        }
        return Ok(Value::Map(out));
    }
    if v.is_object() {
        let obj: Object = v.clone().into();
        let entries = Object::entries(&obj);
        let mut fields: Vec<(String, JsValue)> = Vec::new();
        for i in 0..entries.length() {
            let pair: Array = entries.get(i).into();
            let key = pair
                .get(0)
                .as_string()
                .ok_or_else(|| err("object key is not a string"))?;
            fields.push((key, pair.get(1)));
        }
        // Decimal: exactly the keys mantissa (bigint) and scale (number).
        if fields.len() == 2 {
            let m = fields.iter().find(|(k, _)| k == "mantissa");
            let s = fields.iter().find(|(k, _)| k == "scale");
            if let (Some((_, mv)), Some((_, sv))) = (m, s) {
                if mv.is_bigint() {
                    if let Some(scale) = sv.as_f64() {
                        if scale.fract() != 0.0 || scale < 0.0 || scale > u32::MAX as f64 {
                            return Err(err("invalid decimal scale"));
                        }
                        let mantissa = bigint_text(mv)?
                            .parse::<i128>()
                            .map_err(|_| err("decimal mantissa out of i128 range"))?;
                        return Ok(Value::Decimal(dedup::Decimal {
                            mantissa,
                            scale: scale as u32,
                        }));
                    }
                }
            }
        }
        let mut out = Vec::new();
        for (k, val) in &fields {
            out.push((k.as_str().into(), to_value(val, depth + 1)?));
        }
        return Ok(Value::Map(out));
    }
    Err(err("unsupported type"))
}

fn big(text: &str) -> Result<JsValue, JsValue> {
    js_sys::BigInt::new(&JsValue::from_str(text))
        .map(JsValue::from)
        .map_err(JsValue::from)
}

fn js_date(ms: f64) -> JsValue {
    js_sys::Date::new(&JsValue::from_f64(ms)).into()
}

/// Own enumerable property via defineProperty, so "__proto__" stays a normal key.
fn put(obj: &Object, key: &str, val: &JsValue) -> Result<(), JsValue> {
    let desc = Object::new();
    Reflect::set(&desc, &JsValue::from_str("value"), val)?;
    Reflect::set(&desc, &JsValue::from_str("writable"), &JsValue::TRUE)?;
    Reflect::set(&desc, &JsValue::from_str("enumerable"), &JsValue::TRUE)?;
    Reflect::set(&desc, &JsValue::from_str("configurable"), &JsValue::TRUE)?;
    Object::define_property(obj, &JsValue::from_str(key), &desc);
    Ok(())
}

fn to_js(v: &Value) -> Result<JsValue, JsValue> {
    Ok(match v {
        Value::Null => JsValue::NULL,
        Value::Bool(b) => JsValue::from_bool(*b),
        Value::Int(i) => {
            if (-MAX_SAFE_I..=MAX_SAFE_I).contains(i) {
                JsValue::from_f64(*i as f64)
            } else {
                big(&i.to_string())?
            }
        }
        Value::Float(f) => JsValue::from_f64(*f),
        Value::Str(s) => JsValue::from_str(s),
        Value::Bytes(b) => JsValue::from(Uint8Array::from(b.as_slice())),
        Value::List(xs) => {
            let arr = Array::new();
            for x in xs {
                arr.push(&to_js(x)?);
            }
            JsValue::from(arr)
        }
        Value::Map(pairs) => {
            let obj = Object::new();
            for (k, x) in pairs {
                put(&obj, k, &to_js(x)?)?;
            }
            JsValue::from(obj)
        }
        Value::Date(d) => match d {
            dedup::Date::Timestamp(us) => js_date(*us as f64 / 1000.0),
            dedup::Date::TimestampTz { micros, .. } => js_date(*micros as f64 / 1000.0),
            dedup::Date::Day(days) => js_date(*days as f64 * 86_400_000.0),
            dedup::Date::Time(us) => js_date(*us as f64 / 1000.0),
        },
        Value::Decimal(d) => {
            let obj = Object::new();
            put(&obj, "mantissa", &big(&{ d.mantissa }.to_string())?)?;
            put(&obj, "scale", &JsValue::from_f64(d.scale as f64))?;
            JsValue::from(obj)
        }
    })
}

fn decode_roots(bytes: &JsValue, opts: &JsValue) -> Result<Vec<Value>, JsValue> {
    let limit = decode_limit(opts)?;
    let arr = bytes
        .dyn_ref::<Uint8Array>()
        .ok_or_else(|| err("decode: expected a Uint8Array"))?;
    let raw = arr.to_vec();
    match limit {
        Some(max) => dedup::decode_with_limit(&raw, max),
        None => dedup::decode(&raw),
    }
    .map_err(|e| err(&format!("{:?}", e)))
}

fn encode_roots(roots: &[Value], opts: &JsValue) -> Result<Uint8Array, JsValue> {
    let bytes = dedup::encode(roots, &encode_opts(opts)?).map_err(|_| err(TOO_DEEP))?;
    Ok(Uint8Array::from(bytes.as_slice()))
}

/// Encode a value as a message with a single root.
#[wasm_bindgen(js_name = encode)]
pub fn encode(value: JsValue, opts: JsValue) -> Result<Uint8Array, JsValue> {
    let v = to_value(&value, 0)?;
    encode_roots(std::slice::from_ref(&v), &opts)
}

/// Encode an array of values as the roots of a single message.
#[wasm_bindgen(js_name = encodeMany)]
pub fn encode_many(array: JsValue, opts: JsValue) -> Result<Uint8Array, JsValue> {
    if !Array::is_array(&array) {
        return Err(err("encodeMany: expected an array"));
    }
    let arr = array.unchecked_ref::<Array>();
    let mut roots = Vec::new();
    for i in 0..arr.length() {
        roots.push(to_value(&arr.get(i), 0)?);
    }
    encode_roots(&roots, &opts)
}

/// Decode a message with a single root.
#[wasm_bindgen(js_name = decode)]
pub fn decode(bytes: JsValue, opts: JsValue) -> Result<JsValue, JsValue> {
    let roots = decode_roots(&bytes, &opts)?;
    if roots.len() != 1 {
        return Err(err("decode: the message must have a single root"));
    }
    to_js(&roots[0])
}

/// Decode a message into an array of all its roots.
#[wasm_bindgen(js_name = decodeMany)]
pub fn decode_many(bytes: JsValue, opts: JsValue) -> Result<JsValue, JsValue> {
    let roots = decode_roots(&bytes, &opts)?;
    let arr = Array::new();
    for r in &roots {
        arr.push(&to_js(r)?);
    }
    Ok(JsValue::from(arr))
}
