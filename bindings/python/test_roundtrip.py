"""Test di round-trip del binding Python."""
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
        [{"id": i, "nome": f"utente{i}", "attivo": i % 2 == 0, "punti": i / 4} for i in range(300)],
        dt.datetime(2026, 12, 5, 10, 30, 0, 123456, tzinfo=UTC),
        dt.datetime(2026, 12, 5, 10, 30, tzinfo=dt.timezone(dt.timedelta(hours=1, minutes=30))),
        dt.date(2026, 12, 5), dt.time(10, 30, 1, 5),
        decimal.Decimal("12.345"), decimal.Decimal("-0.001"), decimal.Decimal("0"),
    ]
    for v in same:
        out = rt(v, level4)
        assert out == v and type(out) is type(v), (v, out)
    assert list(rt({"z": 1, "a": 2}, level4)) == ["z", "a"]  # ordine delle chiavi conservato
    assert math.isnan(rt(math.nan, level4))
    assert math.copysign(1, rt(-0.0, level4)) == -1
    # bool resta bool, tuple diventa list.
    assert rt(True, level4) is True
    assert rt((1, 2), level4) == [1, 2]
    # Datetime aware in UTC esce con tzinfo=UTC; il fuso con offset esce con lo stesso offset.
    out = rt(dt.datetime(2026, 1, 1, tzinfo=dt.timezone(dt.timedelta(hours=-5))), level4)
    assert out.utcoffset() == dt.timedelta(hours=-5)
    # Datetime naive: trattato come UTC, esce aware UTC.
    assert rt(dt.datetime(2026, 1, 1, 12, 0), level4) == dt.datetime(2026, 1, 1, 12, 0, tzinfo=UTC)
    # Decimal con esponente positivo: stesso valore numerico.
    assert rt(decimal.Decimal("1E+3"), level4) == decimal.Decimal(1000)

# Errori.
for bad, exc in [(2**63, OverflowError), (-(2**63) - 1, OverflowError), ({1: 2}, TypeError),
                 (object(), TypeError), ({1, 2}, TypeError), (decimal.Decimal("NaN"), ValueError)]:
    try:
        dedup.encode(bad)
    except exc:
        pass
    else:
        raise AssertionError(f"nessun {exc.__name__} per {bad!r}")

# Più radici.
roots = [1, "due", {"tre": 3}]
assert dedup.decode_many(dedup.encode_many(roots)) == roots
assert dedup.decode_many(dedup.encode(5)) == [5]
try:
    dedup.decode(dedup.encode_many([1, 2]))
except ValueError:
    pass
else:
    raise AssertionError("decode con due radici deve dare ValueError")

# Ingresso corrotto: ValueError, mai crash. Accetta bytes, bytearray, memoryview.
ok = dedup.encode({"a": [1, 2, 3], "b": "testo ripetuto testo ripetuto"})
assert isinstance(ok, bytes)
assert dedup.decode(bytearray(ok)) == dedup.decode(memoryview(ok))
for i in range(len(ok)):
    bad = bytearray(ok)
    bad[i] ^= 0xFF
    try:
        dedup.decode(bytes(bad))
    except ValueError:
        pass

# Livello 4 predefinito.
big = [{"id": i, "s": "abc" * (i % 7)} for i in range(200)]
assert dedup.encode(big) == dedup.encode(big, level4=True) != dedup.encode(big, level4=False)
print("python: ok")
