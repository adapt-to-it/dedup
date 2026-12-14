//! napi binding (Node.js): same API and same mapping as the WebAssembly binding (see bindings/js_cases.mjs).
use dedup::{Date, Decimal, EncodeOptions, Value};
use dedup::decode::MAX_DEPTH;

/// The only encode error: a value inside more than MAX_DEPTH containers, which no decoder accepts.
const TOO_DEEP: &str = "nesting deeper than 512 levels";
use napi::{Env, Error, JsBigInt, JsBoolean, JsBuffer, JsFunction, JsNumber, JsObject, JsUnknown, NapiRaw, NapiValue, Result, ValueType};
use napi_derive::napi;

/// Safe integers in JS: outside this range an integer comes out as a BigInt.
const MAX_SAFE: f64 = 9007199254740991.0;
const MAX_SAFE_I: i64 = 9007199254740991;

fn bad(msg: &str) -> Error {
    Error::from_reason(msg.to_string())
}

/// Options `{ level4?: boolean, optimal?: boolean }`: level 4 unless `level4` is false; optimal
/// LZ parsing (smaller, slower to write) only when `optimal` is true, and only with level 4.
fn encode_opts(opts: JsUnknown) -> Result<EncodeOptions> {
    match opts.get_type()? {
        ValueType::Undefined | ValueType::Null => return Ok(EncodeOptions { entropy: true, ..Default::default() }),
        ValueType::Object => {}
        _ => return Err(bad("opts must be an object")),
    }
    let obj = opts.coerce_to_object()?;
    let flag = |name: &str, absent: bool| -> Result<bool> {
        let v = obj.get_named_property::<JsUnknown>(name)?;
        match v.get_type()? {
            ValueType::Undefined => Ok(absent),
            ValueType::Boolean => Ok(v.coerce_to_bool()?.get_value()?),
            _ => Err(bad(&format!("{name} must be a boolean"))),
        }
    };
    let entropy = flag("level4", true)?;
    let optimal = entropy && flag("optimal", false)?;
    Ok(EncodeOptions { entropy, optimal, ..Default::default() })
}

/// `maxBytes` of the decode options: `None` without options or without the field.
fn decode_limit(opts: JsUnknown) -> Result<Option<u64>> {
    match opts.get_type()? {
        ValueType::Undefined | ValueType::Null => return Ok(None),
        ValueType::Object => {}
        _ => return Err(bad("opts must be an object")),
    }
    let v = opts.coerce_to_object()?.get_named_property::<JsUnknown>("maxBytes")?;
    match v.get_type()? {
        ValueType::Undefined => Ok(None),
        ValueType::Number => {
            let n = v.coerce_to_number()?.get_double()?;
            if !(n >= 0.0 && n <= 9007199254740991.0 && n.fract() == 0.0) {
                return Err(bad("maxBytes must be a non-negative safe integer"));
            }
            Ok(Some(n as u64))
        }
        _ => Err(bad("maxBytes must be a number")),
    }
}

fn is_map(env: &Env, obj: &JsObject) -> Result<bool> {
    let ctor: JsFunction = env.get_global()?.get_named_property("Map")?;
    obj.instanceof(ctor)
}

/// `depth` is the nesting of `v` (roots at 0): beyond `MAX_DEPTH` the value is refused before
/// recursing further, so a deep input can neither overflow the stack nor give an unreadable message.
fn to_value(env: &Env, v: JsUnknown, depth: usize) -> Result<Value> {
    if depth > MAX_DEPTH {
        return Err(bad(TOO_DEEP));
    }
    Ok(match v.get_type()? {
        ValueType::Undefined | ValueType::Null => Value::Null,
        ValueType::Boolean => Value::Bool(v.coerce_to_bool()?.get_value()?),
        ValueType::Number => {
            let n = v.coerce_to_number()?.get_double()?;
            // Safe integers other than -0 become Int; everything else (fractions, NaN, infinities, -0) becomes Float.
            let int = n.fract() == 0.0 && n.abs() <= MAX_SAFE && !(n == 0.0 && n.is_sign_negative());
            if int {
                Value::Int(n as i64)
            } else {
                Value::Float(n)
            }
        }
        ValueType::String => Value::Str(v.coerce_to_string()?.into_utf8()?.into_owned()?),
        ValueType::BigInt => {
            let big = unsafe { JsBigInt::from_raw(env.raw(), v.raw())? };
            let (i, lossless) = big.get_i64()?;
            if !lossless {
                return Err(bad("BigInt out of i64 range"));
            }
            Value::Int(i)
        }
        ValueType::Object => return object_to_value(env, v, depth),
        _ => return Err(bad("unsupported type: functions and symbols")),
    })
}

fn object_to_value(env: &Env, v: JsUnknown, depth: usize) -> Result<Value> {
    if v.is_date()? {
        let ms = v.coerce_to_number()?.get_double()?;
        if ms.is_nan() {
            return Err(bad("invalid Date"));
        }
        return Ok(Value::Date(Date::Timestamp((ms as i64) * 1000)));
    }
    if v.is_buffer()? {
        let buf: JsBuffer = v.try_into()?;
        let data = buf.into_value()?;
        let bytes: &[u8] = data.as_ref();
        return Ok(Value::Bytes(bytes.to_vec()));
    }
    let is_array = v.is_array()?;
    let obj = v.coerce_to_object()?;
    if is_array {
        let len = obj.get_array_length()?;
        let mut out = Vec::with_capacity(len as usize);
        for i in 0..len {
            out.push(to_value(env, obj.get_element::<JsUnknown>(i)?, depth + 1)?);
        }
        return Ok(Value::List(out));
    }
    if is_map(env, &obj)? {
        // Map: iterate with entries(); keys must be strings.
        let entries_fn: JsFunction = obj.get_named_property("entries")?;
        let no_this: Option<&JsObject> = Some(&obj);
        let iter = entries_fn.call_without_args(no_this)?.coerce_to_object()?;
        let next: JsFunction = iter.get_named_property("next")?;
        let mut out = Vec::new();
        loop {
            let res = next.call_without_args(Some(&iter))?.coerce_to_object()?;
            if res.get_named_property::<JsBoolean>("done")?.get_value()? {
                break;
            }
            let pair = res.get_named_property::<JsUnknown>("value")?.coerce_to_object()?;
            let key = pair.get_element::<JsUnknown>(0)?;
            if key.get_type()? != ValueType::String {
                return Err(bad("Map key is not a string"));
            }
            let key = key.coerce_to_string()?.into_utf8()?.into_owned()?;
            let val = to_value(env, pair.get_element::<JsUnknown>(1)?, depth + 1)?;
            out.push((key.into(), val));
        }
        return Ok(Value::Map(out));
    }
    // Object: own enumerable properties, like Object.entries.
    let names = obj.get_property_names()?;
    let n = names.get_array_length()?;
    let mut fields: Vec<(String, JsUnknown)> = Vec::with_capacity(n as usize);
    for i in 0..n {
        let k = names.get_element::<JsUnknown>(i)?.coerce_to_string()?.into_utf8()?.into_owned()?;
        let val = obj.get_named_property::<JsUnknown>(&k)?;
        fields.push((k, val));
    }
    // Decimal: exactly the keys mantissa (bigint) and scale (number).
    if fields.len() == 2 {
        let mi = fields.iter().position(|(k, _)| k == "mantissa");
        let si = fields.iter().position(|(k, _)| k == "scale");
        if let (Some(mi), Some(si)) = (mi, si) {
            let mv = &fields[mi].1;
            let sv = &fields[si].1;
            if mv.get_type()? == ValueType::BigInt && sv.get_type()? == ValueType::Number {
                let scale = unsafe { JsNumber::from_raw(env.raw(), sv.raw())? }.get_double()?;
                if scale.fract() != 0.0 || scale < 0.0 || scale > u32::MAX as f64 {
                    return Err(bad("invalid decimal scale"));
                }
                let mut big = unsafe { JsBigInt::from_raw(env.raw(), mv.raw())? };
                // Manual conversion from sign + words: napi 2's get_i128 reports
                // overflow on i128::MIN because it negates after building the value.
                let (neg, words) = big.get_words()?;
                let range = || bad("decimal mantissa out of i128 range");
                if words.iter().skip(2).any(|&w| w != 0) {
                    return Err(range());
                }
                let mag = u128::from(words.first().copied().unwrap_or(0))
                    | (u128::from(words.get(1).copied().unwrap_or(0)) << 64);
                let mantissa = if neg {
                    if mag > 1u128 << 127 {
                        return Err(range());
                    }
                    (mag as i128).wrapping_neg()
                } else {
                    i128::try_from(mag).map_err(|_| range())?
                };
                return Ok(Value::Decimal(Decimal {
                    mantissa,
                    scale: scale as u32,
                }));
            }
        }
    }
    let mut out = Vec::with_capacity(fields.len());
    for (k, val) in fields {
        out.push((k.into(), to_value(env, val, depth + 1)?));
    }
    Ok(Value::Map(out))
}

/// Own enumerable property via defineProperty, so "__proto__" stays a normal key.
/// Object.defineProperty returns the object, which goes back to the caller.
fn put(env: &Env, obj: JsObject, key: &str, val: JsUnknown) -> Result<JsObject> {
    let object_ctor = env.get_global()?.get_named_property::<JsUnknown>("Object")?.coerce_to_object()?;
    let define: JsFunction = object_ctor.get_named_property("defineProperty")?;
    let mut desc = env.create_object()?;
    desc.set_named_property("value", val)?;
    desc.set_named_property("writable", env.get_boolean(true)?)?;
    desc.set_named_property("enumerable", env.get_boolean(true)?)?;
    desc.set_named_property("configurable", env.get_boolean(true)?)?;
    let args = [
        obj.into_unknown(),
        env.create_string(key)?.into_unknown(),
        desc.into_unknown(),
    ];
    let no_this: Option<&JsObject> = None;
    define.call(no_this, &args[..])?.coerce_to_object()
}

fn to_js(env: &Env, v: &Value) -> Result<JsUnknown> {
    Ok(match v {
        Value::Null => env.get_null()?.into_unknown(),
        Value::Bool(b) => env.get_boolean(*b)?.into_unknown(),
        Value::Int(i) => {
            if (-MAX_SAFE_I..=MAX_SAFE_I).contains(i) {
                env.create_int64(*i)?.into_unknown()
            } else {
                env.create_bigint_from_i64(*i)?.into_unknown()?
            }
        }
        Value::Float(f) => env.create_double(*f)?.into_unknown(),
        Value::Str(s) => env.create_string(s)?.into_unknown(),
        Value::Bytes(b) => env.create_buffer_copy(b.as_slice())?.into_raw().into_unknown(),
        Value::List(xs) => {
            let mut arr = env.create_array_with_length(xs.len())?;
            for (i, x) in xs.iter().enumerate() {
                arr.set_element(i as u32, to_js(env, x)?)?;
            }
            arr.into_unknown()
        }
        Value::Map(pairs) => {
            let mut obj = env.create_object()?;
            for (k, x) in pairs {
                obj = put(env, obj, k, to_js(env, x)?)?;
            }
            obj.into_unknown()
        }
        Value::Date(d) => {
            let ms = match d {
                Date::Timestamp(us) => *us as f64 / 1000.0,
                Date::TimestampTz { micros, .. } => *micros as f64 / 1000.0,
                Date::Day(days) => *days as f64 * 86_400_000.0,
                Date::Time(us) => *us as f64 / 1000.0,
            };
            env.create_date(ms)?.into_unknown()
        }
        Value::Decimal(d) => {
            let mut obj = env.create_object()?;
            obj = put(env, obj, "mantissa", { let m = d.mantissa.unsigned_abs(); env.create_bigint_from_words(d.mantissa < 0, vec![m as u64, (m >> 64) as u64])? }.into_unknown()?)?;
            obj = put(env, obj, "scale", env.create_double(d.scale as f64)?.into_unknown())?;
            obj.into_unknown()
        }
    })
}

fn decode_roots(data: JsUnknown, opts: JsUnknown) -> Result<Vec<Value>> {
    let limit = decode_limit(opts)?;
    if !data.is_buffer()? {
        return Err(bad("decode: expected a Uint8Array"));
    }
    let buf: JsBuffer = data.try_into()?;
    let bytes = buf.into_value()?;
    let raw: &[u8] = bytes.as_ref();
    match limit {
        Some(max) => dedup::decode_with_limit(raw, max),
        None => dedup::decode(raw),
    }
    .map_err(|e| bad(&format!("{:?}", e)))
}

fn encode_roots(env: &Env, roots: &[Value], opts: JsUnknown) -> Result<JsBuffer> {
    let bytes = dedup::encode(roots, &encode_opts(opts)?).map_err(|_| bad(TOO_DEEP))?;
    Ok(env.create_buffer_with_data(bytes)?.into_raw())
}

/// Encode a value as a message with a single root.
#[napi(js_name = "encode")]
pub fn encode(env: Env, value: JsUnknown, opts: JsUnknown) -> Result<JsBuffer> {
    let v = to_value(&env, value, 0)?;
    encode_roots(&env, std::slice::from_ref(&v), opts)
}

/// Encode an array of values as the roots of a single message.
#[napi(js_name = "encodeMany")]
pub fn encode_many(env: Env, array: JsUnknown, opts: JsUnknown) -> Result<JsBuffer> {
    if !array.is_array()? {
        return Err(bad("encodeMany: expected an array"));
    }
    let arr = array.coerce_to_object()?;
    let len = arr.get_array_length()?;
    let mut roots = Vec::with_capacity(len as usize);
    for i in 0..len {
        roots.push(to_value(&env, arr.get_element::<JsUnknown>(i)?, 0)?);
    }
    encode_roots(&env, &roots, opts)
}

/// Decode a message with a single root.
#[napi(js_name = "decode")]
pub fn decode(env: Env, data: JsUnknown, opts: JsUnknown) -> Result<JsUnknown> {
    let roots = decode_roots(data, opts)?;
    if roots.len() != 1 {
        return Err(bad("decode: the message must have a single root"));
    }
    to_js(&env, &roots[0])
}

/// Decode a message into an array of all its roots.
#[napi(js_name = "decodeMany")]
pub fn decode_many(env: Env, data: JsUnknown, opts: JsUnknown) -> Result<JsObject> {
    let roots = decode_roots(data, opts)?;
    let mut arr = env.create_array_with_length(roots.len())?;
    for (i, r) in roots.iter().enumerate() {
        arr.set_element(i as u32, to_js(&env, r)?)?;
    }
    Ok(arr)
}
