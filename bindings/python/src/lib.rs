//! Python binding for the deDUP format (SPEC.md §2, §6): encode and decode Python values.
use pyo3::conversion::IntoPyObjectExt;
use pyo3::exceptions::{PyOverflowError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyModule, PyString, PyTuple};

use ::dedup::{Date, Decimal, EncodeOptions, Value};
use ::dedup::decode::MAX_DEPTH;

/// The only encode error: a value inside more than MAX_DEPTH containers, which no decoder accepts.
const TOO_DEEP: &str = "nesting deeper than 512 levels";

/// Days from the proleptic ordinal of `date` (0001-01-01) to 1970-01-01.
const ORD_EPOCH: i64 = 719_163;
const MICROS_DAY: i64 = 86_400_000_000;

/// Python classes used in conversions, imported once per call.
struct Ctx<'py> {
    datetime: Bound<'py, PyAny>,
    date: Bound<'py, PyAny>,
    time: Bound<'py, PyAny>,
    timedelta: Bound<'py, PyAny>,
    timezone: Bound<'py, PyAny>,
    decimal: Bound<'py, PyAny>,
    epoch: Bound<'py, PyAny>,
}

impl<'py> Ctx<'py> {
    fn new(py: Python<'py>) -> PyResult<Self> {
        let dt = PyModule::import(py, "datetime")?;
        let timezone = dt.getattr("timezone")?;
        let datetime = dt.getattr("datetime")?;
        let utc = timezone.getattr("utc")?;
        let epoch = datetime.call1((1970, 1, 1, 0, 0, 0, 0, utc))?;
        Ok(Self {
            date: dt.getattr("date")?,
            time: dt.getattr("time")?,
            timedelta: dt.getattr("timedelta")?,
            decimal: PyModule::import(py, "decimal")?.getattr("Decimal")?,
            epoch,
            datetime,
            timezone,
        })
    }
}

/// `optimal` (smaller, slower to write) applies only with level 4.
fn opts(level4: bool, optimal: bool) -> EncodeOptions {
    EncodeOptions {
        entropy: level4,
        optimal: level4 && optimal,
        ..Default::default()
    }
}

/// Python -> Value. Lists and tuples become list; dicts with str keys keep their order.
/// `depth` is the nesting of `obj` (roots at 0): beyond `MAX_DEPTH` the value is refused before
/// recursing further, so a deep input can neither overflow the stack nor give an unreadable message.
fn to_value(obj: &Bound<'_, PyAny>, cx: &Ctx<'_>, depth: usize) -> PyResult<Value> {
    if depth > MAX_DEPTH {
        return Err(PyValueError::new_err(TOO_DEEP));
    }
    // bool before int (bool is a subclass of int), datetime before date.
    if obj.is_none() {
        Ok(Value::Null)
    } else if obj.is_instance_of::<PyBool>() {
        Ok(Value::Bool(obj.extract()?))
    } else if obj.is_instance_of::<PyInt>() {
        // Outside i64, extraction raises OverflowError.
        Ok(Value::Int(obj.extract()?))
    } else if obj.is_instance_of::<PyFloat>() {
        Ok(Value::Float(obj.extract()?))
    } else if obj.is_instance_of::<PyString>() {
        Ok(Value::Str(obj.extract()?))
    } else if let Ok(b) = obj.cast::<PyBytes>() {
        Ok(Value::Bytes(b.as_bytes().to_vec()))
    } else if obj.is_instance_of::<PyList>() || obj.is_instance_of::<PyTuple>() {
        let items = obj
            .try_iter()?
            .map(|x| to_value(&x?, cx, depth + 1))
            .collect::<PyResult<Vec<_>>>()?;
        Ok(Value::List(items))
    } else if let Ok(d) = obj.cast::<PyDict>() {
        let mut entries = Vec::with_capacity(d.len());
        for (k, v) in d.iter() {
            if !k.is_instance_of::<PyString>() {
                return Err(PyTypeError::new_err("dict keys must be str"));
            }
            entries.push((k.extract::<String>()?.into(), to_value(&v, cx, depth + 1)?));
        }
        Ok(Value::Map(entries))
    } else if obj.is_instance(&cx.datetime)? {
        datetime_value(obj)
    } else if obj.is_instance(&cx.date)? {
        let ord: i64 = obj.call_method0("toordinal")?.extract()?;
        Ok(Value::Date(Date::Day((ord - ORD_EPOCH) as i32)))
    } else if obj.is_instance(&cx.time)? {
        time_value(obj)
    } else if obj.is_instance(&cx.decimal)? {
        decimal_value(obj)
    } else {
        Err(PyTypeError::new_err("unsupported type"))
    }
}

/// datetime, naive (treated as UTC) or aware: offset 0 -> Timestamp, otherwise -> TimestampTz.
fn datetime_value(obj: &Bound<'_, PyAny>) -> PyResult<Value> {
    let field = |name: &str| -> PyResult<i64> { obj.getattr(name)?.extract() };
    let ord: i64 = obj.call_method0("toordinal")?.extract()?;
    let wall = (ord - ORD_EPOCH) * MICROS_DAY
        + (field("hour")? * 3600 + field("minute")? * 60 + field("second")?) * 1_000_000
        + field("microsecond")?;
    let offset = obj.call_method0("utcoffset")?;
    if offset.is_none() {
        return Ok(Value::Date(Date::Timestamp(wall)));
    }
    let secs: f64 = offset.call_method0("total_seconds")?.extract()?;
    if secs % 60.0 != 0.0 {
        return Err(PyValueError::new_err("timezone with seconds is not supported"));
    }
    let offset_min = (secs / 60.0) as i32;
    let micros = wall - i64::from(offset_min) * 60_000_000;
    Ok(Value::Date(if offset_min == 0 {
        Date::Timestamp(micros)
    } else {
        Date::TimestampTz {
            micros,
            offset_min,
        }
    }))
}

/// time -> micros since midnight. A time with a timezone has no encoding: error.
fn time_value(obj: &Bound<'_, PyAny>) -> PyResult<Value> {
    if !obj.getattr("tzinfo")?.is_none() {
        return Err(PyValueError::new_err("time with timezone is not supported"));
    }
    let field = |name: &str| -> PyResult<u64> { obj.getattr(name)?.extract() };
    let micros = ((field("hour")? * 60 + field("minute")?) * 60 + field("second")?) * 1_000_000
        + field("microsecond")?;
    Ok(Value::Date(Date::Time(micros)))
}

/// Finite Decimal -> mantissa × 10^(−scale). Positive exponent: multiply the mantissa.
fn decimal_value(obj: &Bound<'_, PyAny>) -> PyResult<Value> {
    if !obj.call_method0("is_finite")?.extract::<bool>()? {
        return Err(PyValueError::new_err("Decimal is not finite"));
    }
    let overflow = || PyOverflowError::new_err("Decimal out of i128 range");
    let tup = obj.call_method0("as_tuple")?;
    let sign: u8 = tup.get_item(0)?.extract()?;
    let digits: Vec<u8> = tup.get_item(1)?.extract()?;
    let exp: i64 = tup.get_item(2)?.extract()?;
    // Accumulate with the sign already applied: i128::MIN has no positive counterpart.
    let neg = sign != 0;
    let mut m: i128 = 0;
    for d in digits {
        let d = i128::from(d);
        m = m
            .checked_mul(10)
            .and_then(|m| if neg { m.checked_sub(d) } else { m.checked_add(d) })
            .ok_or_else(overflow)?;
    }
    let (mantissa, scale) = if exp <= 0 {
        let scale = exp
            .checked_neg()
            .and_then(|e| u32::try_from(e).ok())
            .ok_or_else(overflow)?;
        (m, scale)
    } else {
        let p = u32::try_from(exp)
            .ok()
            .and_then(|e| 10i128.checked_pow(e))
            .and_then(|p| m.checked_mul(p))
            .ok_or_else(overflow)?;
        (p, 0)
    };
    Ok(Value::Decimal(Decimal { mantissa, scale }))
}

/// Value -> Python. Construction errors are propagated to the caller.
fn to_py<'py>(py: Python<'py>, v: &Value, cx: &Ctx<'py>) -> PyResult<Bound<'py, PyAny>> {
    match v {
        Value::Null => Ok(py.None().into_bound(py)),
        Value::Bool(b) => b.into_bound_py_any(py),
        Value::Int(i) => i.into_bound_py_any(py),
        Value::Float(f) => f.into_bound_py_any(py),
        Value::Str(s) => s.as_str().into_bound_py_any(py),
        Value::Bytes(b) => Ok(PyBytes::new(py, b).into_any()),
        Value::List(items) => {
            let items = items
                .iter()
                .map(|x| to_py(py, x, cx))
                .collect::<PyResult<Vec<_>>>()?;
            Ok(PyList::new(py, items)?.into_any())
        }
        Value::Map(entries) => {
            let dict = PyDict::new(py);
            for (k, x) in entries {
                dict.set_item(&**k, to_py(py, x, cx)?)?;
            }
            Ok(dict.into_any())
        }
        Value::Date(d) => date_py(d, cx),
        Value::Decimal(d) => {
            let (mantissa, scale) = (d.mantissa, d.scale);
            cx.decimal.call1((format!("{mantissa}E-{scale}"),))
        }
    }
}

/// Date -> Python datetime/date/time.
fn date_py<'py>(d: &Date, cx: &Ctx<'py>) -> PyResult<Bound<'py, PyAny>> {
    match *d {
        Date::Timestamp(micros) => cx
            .epoch
            .add(cx.timedelta.call1((0, 0, micros))?),
        Date::TimestampTz {
            micros,
            offset_min,
        } => {
            let offset = cx.timedelta.call1((0, i64::from(offset_min) * 60))?;
            let tz = cx.timezone.call1((offset,))?;
            cx.epoch
                .add(cx.timedelta.call1((0, 0, micros))?)?
                .call_method1("astimezone", (tz,))
        }
        Date::Day(days) => cx
            .date
            .call_method1("fromordinal", (i64::from(days) + ORD_EPOCH,)),
        Date::Time(micros) => {
            if micros >= MICROS_DAY as u64 {
                return Err(PyValueError::new_err("time of day out of range"));
            }
            cx.time.call1((
                micros / 3_600_000_000,
                micros / 60_000_000 % 60,
                micros / 1_000_000 % 60,
                micros % 1_000_000,
            ))
        }
    }
}

/// Read bytes from bytes, bytearray or memoryview and decode them into roots, within
/// `max_bytes` of decoded data when given (`dedup::decode_with_limit`).
fn read_roots(py: Python<'_>, data: &Bound<'_, PyAny>, max_bytes: Option<u64>) -> PyResult<Vec<Value>> {
    let builtins = PyModule::import(py, "builtins")?;
    let mut accepted = false;
    for name in ["bytes", "bytearray", "memoryview"] {
        if data.is_instance(&builtins.getattr(name)?)? {
            accepted = true;
            break;
        }
    }
    if !accepted {
        return Err(PyTypeError::new_err("expected bytes, bytearray or memoryview"));
    }
    // bytes(x) copies from any buffer; on bytes it returns the same object.
    let raw = builtins.getattr("bytes")?.call1((data,))?;
    let raw = raw.cast::<PyBytes>()?;
    let bytes = raw.as_bytes();
    let roots = match max_bytes {
        Some(max) => ::dedup::decode_with_limit(bytes, max),
        None => ::dedup::decode(bytes),
    };
    roots.map_err(|e| PyValueError::new_err(format!("{:?}", e)))
}

fn encode_roots(roots: &[Value], level4: bool, optimal: bool) -> PyResult<Vec<u8>> {
    ::dedup::encode(roots, &opts(level4, optimal)).map_err(|_| PyValueError::new_err(TOO_DEEP))
}

#[pyfunction]
#[pyo3(signature = (obj, level4=true, optimal=false))]
fn encode<'py>(
    py: Python<'py>,
    obj: &Bound<'py, PyAny>,
    level4: bool,
    optimal: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let cx = Ctx::new(py)?;
    let roots = vec![to_value(obj, &cx, 0)?];
    Ok(PyBytes::new(py, &encode_roots(&roots, level4, optimal)?))
}

#[pyfunction]
#[pyo3(signature = (objs, level4=true, optimal=false))]
fn encode_many<'py>(
    py: Python<'py>,
    objs: &Bound<'py, PyAny>,
    level4: bool,
    optimal: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let cx = Ctx::new(py)?;
    let roots = objs
        .try_iter()?
        .map(|x| to_value(&x?, &cx, 0))
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyBytes::new(py, &encode_roots(&roots, level4, optimal)?))
}

#[pyfunction]
#[pyo3(signature = (data, max_bytes=None))]
fn decode<'py>(
    py: Python<'py>,
    data: &Bound<'py, PyAny>,
    max_bytes: Option<u64>,
) -> PyResult<Bound<'py, PyAny>> {
    let roots = read_roots(py, data, max_bytes)?;
    if roots.len() != 1 {
        return Err(PyValueError::new_err(format!(
            "expected 1 root, found {}",
            roots.len()
        )));
    }
    let cx = Ctx::new(py)?;
    to_py(py, &roots[0], &cx).map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pyfunction]
#[pyo3(signature = (data, max_bytes=None))]
fn decode_many<'py>(
    py: Python<'py>,
    data: &Bound<'py, PyAny>,
    max_bytes: Option<u64>,
) -> PyResult<Bound<'py, PyList>> {
    let roots = read_roots(py, data, max_bytes)?;
    let cx = Ctx::new(py)?;
    let items = roots
        .iter()
        .map(|v| to_py(py, v, &cx))
        .collect::<PyResult<Vec<_>>>()
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    PyList::new(py, items)
}

#[pymodule]
#[pyo3(name = "dedup")]
fn dedup_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(encode, m)?)?;
    m.add_function(wrap_pyfunction!(encode_many, m)?)?;
    m.add_function(wrap_pyfunction!(decode, m)?)?;
    m.add_function(wrap_pyfunction!(decode_many, m)?)?;
    Ok(())
}
