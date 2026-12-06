"""Conformance test for the Python binding against the vectors in conformance/vectors.json.

Usage: python test_conformance.py <path to vectors.json>
"""
import datetime as dt
import decimal
import json
import struct
import sys

import dedup

UTC = dt.timezone.utc
EPOCH = dt.datetime(1970, 1, 1, tzinfo=UTC)
DAY_EPOCH = dt.date(1970, 1, 1)
# Default options of the Python APIs: only encodings that use them are checked (level4 aside).
DEFAULT_OPTS = {"shapes": True, "value_refs": True, "tokens": True, "block_roots": 0,
                "index": False, "crc": False, "legend_copy_every": 0, "plain": True}


class Mismatch(Exception):
    pass


def fail(name, msg):
    print(f"python conformance: FAIL {name}: {msg}")
    sys.exit(1)


def native(v):
    """Typed vector value -> Python object."""
    tag = v[0]
    if tag == "null":
        return None
    if tag == "bool":
        return v[1]
    if tag == "str":
        return v[1]
    if tag == "int":
        return int(v[1])
    if tag == "float":
        return struct.unpack(">d", bytes.fromhex(v[1]))[0]
    if tag == "bytes":
        return bytes.fromhex(v[1])
    if tag == "list":
        return [native(x) for x in v[1]]
    if tag == "map":
        return {k: native(x) for k, x in v[1]}
    if tag == "ts":
        return EPOCH + dt.timedelta(microseconds=int(v[1]))
    if tag == "tstz":
        tz = dt.timezone(dt.timedelta(minutes=v[2]))
        return (EPOCH + dt.timedelta(microseconds=int(v[1]))).astimezone(tz)
    if tag == "day":
        return DAY_EPOCH + dt.timedelta(days=v[1])
    if tag == "time":
        us = int(v[1])
        return dt.time(us // 3_600_000_000, us // 60_000_000 % 60,
                       us // 1_000_000 % 60, us % 1_000_000)
    if tag == "dec":
        # Exact string: mantissa × 10^(−scale), with no rounding from the decimal context.
        return decimal.Decimal(f"{int(v[1])}E{-v[2]}")
    raise ValueError(f"unknown tag: {tag}")


def same(exp, got, path):
    """Deep comparison: floats by bits, exact types, datetimes by value and timezone, key order."""
    if type(exp) is not type(got):
        raise Mismatch(f"{path}: expected type {type(exp).__name__}, got {type(got).__name__}")
    if isinstance(exp, float):
        if struct.pack(">d", exp) != struct.pack(">d", got):
            raise Mismatch(f"{path}: float {exp!r} differs bitwise from {got!r}")
    elif isinstance(exp, list):
        if len(exp) != len(got):
            raise Mismatch(f"{path}: expected length {len(exp)}, got {len(got)}")
        for i, (e, g) in enumerate(zip(exp, got)):
            same(e, g, f"{path}[{i}]")
    elif isinstance(exp, dict):
        if list(exp) != list(got):
            raise Mismatch(f"{path}: expected keys {list(exp)}, got {list(got)}")
        for k in exp:
            same(exp[k], got[k], f"{path}.{k}")
    elif isinstance(exp, dt.datetime):
        if exp != got or exp.utcoffset() != got.utcoffset():
            raise Mismatch(f"{path}: datetime {exp!r} differs from {got!r}")
    elif exp != got:
        raise Mismatch(f"{path}: expected {exp!r}, got {got!r}")


def is_default(opts):
    return all(type(opts[k]) is type(v) and opts[k] == v for k, v in DEFAULT_OPTS.items())


def main():
    if len(sys.argv) != 2:
        print("usage: python test_conformance.py <vectors.json>")
        sys.exit(2)
    with open(sys.argv[1], encoding="utf-8") as f:
        doc = json.load(f)
    if doc["format"] != 0:
        fail("vectors.json", f"format {doc['format']}, expected 0")

    n_cases = n_dec = n_enc = n_inv = 0
    for case in doc["cases"]:
        name = case["name"]
        try:
            roots = [native(r) for r in case["roots"]]
        except Exception as exc:
            fail(name, f"cannot build roots: {exc!r}")
        for enc in case["encodings"]:
            hex_ = enc["hex"]
            try:
                got = dedup.decode_many(bytes.fromhex(hex_))
            except Exception as exc:
                fail(name, f"decode {hex_}: {exc!r}")
            try:
                same(roots, got, "roots")
            except Mismatch as exc:
                fail(name, f"decode {hex_}: {exc}")
            n_dec += 1
            if is_default(enc["opts"]):
                level4 = enc["opts"]["entropy"]
                try:
                    out = dedup.encode_many(roots, level4=level4).hex()
                except Exception as exc:
                    fail(name, f"encode level4={level4}: {exc!r}")
                if out != hex_:
                    fail(name, f"encode level4={level4}: {out} instead of {hex_}")
                n_enc += 1
        n_cases += 1

    for inv in doc["invalid"]:
        data = bytes.fromhex(inv["hex"])
        try:
            dedup.decode_many(data)
        except ValueError:
            n_inv += 1
            continue
        except Exception as exc:
            fail(inv["name"], f"error is not ValueError: {exc!r}")
        fail(inv["name"], "decoded without error")

    print(f"cases {n_cases}, decoded {n_dec}, encoded {n_enc}, invalid {n_inv}")
    print("python conformance: ok")


if __name__ == "__main__":
    main()
