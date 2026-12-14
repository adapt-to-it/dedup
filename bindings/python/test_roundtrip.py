"""Round-trip tests for the Python binding."""
import datetime as dt
import decimal
import math

import dedup


def rt(v, level4=None):
    return dedup.decode(dedup.encode(v) if level4 is None else dedup.encode(v, level4=level4))


UTC = dt.timezone.utc
for level4 in (None, True, False):
    same = [
        None, True, False, 0, -1, 2**63 - 1, -(2**63), 1.5, -2.25, math.inf, "", "ciao è 🚀",
        b"\x00\xff", [], [1, "a", None, [2, [3]]], {}, {"a": 1, "b": [{"c": 2.5}, {"c": 3.5}]},
        [{"id": i, "name": f"user{i}", "active": i % 2 == 0, "points": i / 4} for i in range(300)],
        dt.datetime(2026, 12, 5, 10, 30, 0, 123456, tzinfo=UTC),
        dt.datetime(2026, 12, 5, 10, 30, tzinfo=dt.timezone(dt.timedelta(hours=1, minutes=30))),
        dt.date(2026, 12, 5), dt.time(10, 30, 1, 5),
        decimal.Decimal("12.345"), decimal.Decimal("-0.001"), decimal.Decimal("0"),
    ]
    for v in same:
        out = rt(v, level4)
        assert out == v and type(out) is type(v), (v, out)
    assert list(rt({"z": 1, "a": 2}, level4)) == ["z", "a"]  # key order preserved
    assert math.isnan(rt(math.nan, level4))
    assert math.copysign(1, rt(-0.0, level4)) == -1
    # bool stays bool, tuple becomes list.
    assert rt(True, level4) is True
    assert rt((1, 2), level4) == [1, 2]
    # An aware datetime in UTC comes back with tzinfo=UTC; a timezone with an offset comes back with the same offset.
    out = rt(dt.datetime(2026, 1, 1, tzinfo=dt.timezone(dt.timedelta(hours=-5))), level4)
    assert out.utcoffset() == dt.timedelta(hours=-5)
    # Naive datetime: treated as UTC, comes back as aware UTC.
    assert rt(dt.datetime(2026, 1, 1, 12, 0), level4) == dt.datetime(2026, 1, 1, 12, 0, tzinfo=UTC)
    # Decimal with a positive exponent: same numeric value.
    assert rt(decimal.Decimal("1E+3"), level4) == decimal.Decimal(1000)

# Errors.
for bad, exc in [(2**63, OverflowError), (-(2**63) - 1, OverflowError), ({1: 2}, TypeError),
                 (object(), TypeError), ({1, 2}, TypeError), (decimal.Decimal("NaN"), ValueError)]:
    try:
        dedup.encode(bad)
    except exc:
        pass
    else:
        raise AssertionError(f"no {exc.__name__} for {bad!r}")

# Multiple roots.
roots = [1, "two", {"three": 3}]
assert dedup.decode_many(dedup.encode_many(roots)) == roots
assert dedup.decode_many(dedup.encode(5)) == [5]
try:
    dedup.decode(dedup.encode_many([1, 2]))
except ValueError:
    pass
else:
    raise AssertionError("decode with two roots must raise ValueError")

# Corrupt input: ValueError, never a crash. Accepts bytes, bytearray, memoryview.
ok = dedup.encode({"a": [1, 2, 3], "b": "repeated text repeated text"})
assert isinstance(ok, bytes)
assert dedup.decode(bytearray(ok)) == dedup.decode(memoryview(ok))
for i in range(len(ok)):
    bad = bytearray(ok)
    bad[i] ^= 0xFF
    try:
        dedup.decode(bytes(bad))
    except ValueError:
        pass

# Level 4 is the default.
big = [{"id": i, "s": "abc" * (i % 7)} for i in range(200)]
assert dedup.encode(big) == dedup.encode(big, level4=True) != dedup.encode(big, level4=False)

# Optimal parsing: same format, never larger here; ignored without level 4.
texts = [{"id": i, "t": "lorem ipsum dolor " * (i % 13) + str(i)} for i in range(3000)]
opt = dedup.encode_many(texts, optimal=True)
assert dedup.decode_many(opt) == texts and len(opt) <= len(dedup.encode_many(texts))
assert dedup.encode_many(texts, level4=False, optimal=True) == dedup.encode_many(texts, level4=False)
# Memory budget for untrusted input: these 12 bytes are 52 million nulls (about 1.7 GB).
bomb = bytes.fromhex("444455500180aeccfe180200")
for f in (dedup.decode, dedup.decode_many):
    try:
        f(bomb, max_bytes=1 << 20)
    except ValueError as e:
        assert str(e) == "Limit", e
    else:
        raise AssertionError("the budget must stop the bomb")
assert dedup.decode(ok, max_bytes=1 << 20) == dedup.decode(ok)
assert dedup.decode_many(opt, max_bytes=None) == texts
for bad_limit in (-1, "1"):
    try:
        dedup.decode(ok, max_bytes=bad_limit)
    except (TypeError, OverflowError):
        pass
    else:
        raise AssertionError("max_bytes must be a non-negative int")
# Nesting: a value at depth 512 (roots at depth 0) round-trips, one deeper is refused, since
# no decoder would read it back.
def nest(n, inner):
    for _ in range(n):
        inner = [inner]
    return inner
for level4 in (True, False):
    for v in (nest(512, 1), nest(512, [])):
        assert dedup.decode(dedup.encode(v, level4=level4)) == v
    deep = ((dedup.encode, nest(513, 1)), (dedup.encode, nest(100000, 1)), (dedup.encode_many, [1, {"k": nest(512, 1)}]))
    for f, v in deep:  # 100000 levels: refused, no stack overflow
        try:
            f(v, level4=level4)
        except ValueError as e:
            assert str(e) == "nesting deeper than 512 levels", e
        else:
            raise AssertionError("encode must refuse nesting beyond 512")
print("python: ok")
