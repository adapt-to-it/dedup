//! Binding napi (Node.js): stessa API e stessa mappatura del binding WebAssembly (vedi bindings/js_cases.mjs).
use dedup::{Date, Decimal, EncodeOptions, Value};
use napi::{Env, Error, JsBigInt, JsBoolean, JsBuffer, JsFunction, JsNumber, JsObject, JsUnknown, NapiRaw, NapiValue, Result, ValueType};
use napi_derive::napi;

/// Interi sicuri in JS: fuori da questo intervallo un intero esce come BigInt.
const MAX_SAFE: f64 = 9007199254740991.0;
const MAX_SAFE_I: i64 = 9007199254740991;

fn bad(msg: &str) -> Error {
    Error::from_reason(msg.to_string())
}

/// Opzioni `{ level4?: boolean }`; assenti o `undefined` significano livello 4 (predefinito).
fn entropy_opt(opts: JsUnknown) -> Result<bool> {
    match opts.get_type()? {
        ValueType::Undefined | ValueType::Null => return Ok(true),
        ValueType::Object => {}
        _ => return Err(bad("opts deve essere un oggetto")),
    }
    let obj = opts.coerce_to_object()?;
    let v = obj.get_named_property::<JsUnknown>("level4")?;
    match v.get_type()? {
        ValueType::Undefined => Ok(true),
        ValueType::Boolean => Ok(v.coerce_to_bool()?.get_value()?),
        _ => Err(bad("level4 deve essere un booleano")),
    }
}

fn is_map(env: &Env, obj: &JsObject) -> Result<bool> {
    let ctor: JsFunction = env.get_global()?.get_named_property("Map")?;
    obj.instanceof(ctor)
}

fn to_value(env: &Env, v: JsUnknown) -> Result<Value> {
    Ok(match v.get_type()? {
        ValueType::Undefined | ValueType::Null => Value::Null,
        ValueType::Boolean => Value::Bool(v.coerce_to_bool()?.get_value()?),
        ValueType::Number => {
            let n = v.coerce_to_number()?.get_double()?;
            // Interi sicuri e non -0 diventano Int; il resto (frazioni, NaN, infiniti, -0) Float.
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
                return Err(bad("BigInt fuori dall'intervallo i64"));
            }
            Value::Int(i)
        }
        ValueType::Object => return object_to_value(env, v),
        _ => return Err(bad("tipo non supportato: funzioni e simboli")),
    })
}

fn object_to_value(env: &Env, v: JsUnknown) -> Result<Value> {
    if v.is_date()? {
        let ms = v.coerce_to_number()?.get_double()?;
        if ms.is_nan() {
            return Err(bad("Date non valida"));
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
            out.push(to_value(env, obj.get_element::<JsUnknown>(i)?)?);
        }
        return Ok(Value::List(out));
    }
    if is_map(env, &obj)? {
        // Map: si itera con entries(); le chiavi devono essere stringhe.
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
                return Err(bad("chiave di Map non stringa"));
            }
            let key = key.coerce_to_string()?.into_utf8()?.into_owned()?;
            let val = to_value(env, pair.get_element::<JsUnknown>(1)?)?;
            out.push((key, val));
        }
        return Ok(Value::Map(out));
    }
    // Oggetto: proprietà proprie enumerabili, come Object.entries.
    let names = obj.get_property_names()?;
    let n = names.get_array_length()?;
    let mut fields: Vec<(String, JsUnknown)> = Vec::with_capacity(n as usize);
    for i in 0..n {
        let k = names.get_element::<JsUnknown>(i)?.coerce_to_string()?.into_utf8()?.into_owned()?;
        let val = obj.get_named_property::<JsUnknown>(&k)?;
        fields.push((k, val));
    }
    // Decimale: esattamente le chiavi mantissa (bigint) e scale (number).
    if fields.len() == 2 {
        let mi = fields.iter().position(|(k, _)| k == "mantissa");
        let si = fields.iter().position(|(k, _)| k == "scale");
        if let (Some(mi), Some(si)) = (mi, si) {
            let mv = &fields[mi].1;
            let sv = &fields[si].1;
            if mv.get_type()? == ValueType::BigInt && sv.get_type()? == ValueType::Number {
                let scale = unsafe { JsNumber::from_raw(env.raw(), sv.raw())? }.get_double()?;
                if scale.fract() != 0.0 || scale < 0.0 || scale > u32::MAX as f64 {
                    return Err(bad("scale del decimale non valida"));
                }
                let mut big = unsafe { JsBigInt::from_raw(env.raw(), mv.raw())? };
                // Conversione a mano da segno + parole: get_i128 di napi 2 segnala
                // overflow su i128::MIN perché nega dopo aver costruito il valore.
                let (neg, words) = big.get_words()?;
                let range = || bad("mantissa del decimale fuori dall'intervallo i128");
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
        out.push((k, to_value(env, val)?));
    }
    Ok(Value::Map(out))
}

/// Proprietà propria enumerabile: defineProperty, così "__proto__" resta una chiave normale.
/// Object.defineProperty restituisce l'oggetto, che torna al chiamante.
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

fn decode_roots(data: JsUnknown) -> Result<Vec<Value>> {
    if !data.is_buffer()? {
        return Err(bad("decode: atteso un Uint8Array"));
    }
    let buf: JsBuffer = data.try_into()?;
    let bytes = buf.into_value()?;
    let raw: &[u8] = bytes.as_ref();
    dedup::decode(raw).map_err(|e| bad(&format!("{:?}", e)))
}

fn encode_roots(env: &Env, roots: &[Value], opts: JsUnknown) -> Result<JsBuffer> {
    let entropy = entropy_opt(opts)?;
    let bytes = dedup::encode(roots, &EncodeOptions { entropy, ..Default::default() });
    Ok(env.create_buffer_with_data(bytes)?.into_raw())
}

/// Codifica un valore come messaggio con una sola radice.
#[napi(js_name = "encode")]
pub fn encode(env: Env, value: JsUnknown, opts: JsUnknown) -> Result<JsBuffer> {
    let v = to_value(&env, value)?;
    encode_roots(&env, std::slice::from_ref(&v), opts)
}

/// Codifica un array di valori come radici di un unico messaggio.
#[napi(js_name = "encodeMany")]
pub fn encode_many(env: Env, array: JsUnknown, opts: JsUnknown) -> Result<JsBuffer> {
    if !array.is_array()? {
        return Err(bad("encodeMany: atteso un array"));
    }
    let arr = array.coerce_to_object()?;
    let len = arr.get_array_length()?;
    let mut roots = Vec::with_capacity(len as usize);
    for i in 0..len {
        roots.push(to_value(&env, arr.get_element::<JsUnknown>(i)?)?);
    }
    encode_roots(&env, &roots, opts)
}

/// Decodifica un messaggio con una sola radice.
#[napi(js_name = "decode")]
pub fn decode(env: Env, data: JsUnknown) -> Result<JsUnknown> {
    let roots = decode_roots(data)?;
    if roots.len() != 1 {
        return Err(bad("decode: il messaggio deve avere una sola radice"));
    }
    to_js(&env, &roots[0])
}

/// Decodifica un messaggio in un array con tutte le radici.
#[napi(js_name = "decodeMany")]
pub fn decode_many(env: Env, data: JsUnknown) -> Result<JsObject> {
    let roots = decode_roots(data)?;
    let mut arr = env.create_array_with_length(roots.len())?;
    for (i, r) in roots.iter().enumerate() {
        arr.set_element(i as u32, to_js(&env, r)?)?;
    }
    Ok(arr)
}
