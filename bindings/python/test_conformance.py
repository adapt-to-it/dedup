"""Test di conformità del binding Python sui vettori in conformance/vectors.json.

Uso: python test_conformance.py <percorso di vectors.json>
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
# Opzioni predefinite delle API Python: si verificano solo le codifiche che le usano (level4 a parte).
DEFAULT_OPTS = {"shapes": True, "value_refs": True, "tokens": True, "block_roots": 0,
                "index": False, "crc": False, "legend_copy_every": 0}


class Mismatch(Exception):
    pass


def fail(name, msg):
    print(f"python conformance: FAIL {name}: {msg}")
    sys.exit(1)


def native(v):
    """Valore tipizzato del vettore -> oggetto Python."""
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
        # Stringa esatta: mantissa × 10^(−scala), senza arrotondamenti del contesto decimal.
        return decimal.Decimal(f"{int(v[1])}E{-v[2]}")
    raise ValueError(f"tag sconosciuto: {tag}")


def same(exp, got, path):
    """Confronto profondo: float per bit, tipi esatti, datetime per valore e fuso, ordine delle chiavi."""
    if type(exp) is not type(got):
        raise Mismatch(f"{path}: tipo {type(exp).__name__} atteso, {type(got).__name__} ottenuto")
    if isinstance(exp, float):
        if struct.pack(">d", exp) != struct.pack(">d", got):
            raise Mismatch(f"{path}: float {exp!r} diverso per bit da {got!r}")
    elif isinstance(exp, list):
        if len(exp) != len(got):
            raise Mismatch(f"{path}: lunghezza {len(exp)} atteso, {len(got)} ottenuta")
        for i, (e, g) in enumerate(zip(exp, got)):
            same(e, g, f"{path}[{i}]")
    elif isinstance(exp, dict):
        if list(exp) != list(got):
            raise Mismatch(f"{path}: chiavi {list(exp)} attese, {list(got)} ottenute")
        for k in exp:
            same(exp[k], got[k], f"{path}.{k}")
    elif isinstance(exp, dt.datetime):
        if exp != got or exp.utcoffset() != got.utcoffset():
            raise Mismatch(f"{path}: datetime {exp!r} diverso da {got!r}")
    elif exp != got:
        raise Mismatch(f"{path}: {exp!r} atteso, {got!r} ottenuto")


def is_default(opts):
    return all(type(opts[k]) is type(v) and opts[k] == v for k, v in DEFAULT_OPTS.items())


def main():
    if len(sys.argv) != 2:
        print("uso: python test_conformance.py <vectors.json>")
        sys.exit(2)
    with open(sys.argv[1], encoding="utf-8") as f:
        doc = json.load(f)
    if doc["format"] != 0:
        fail("vectors.json", f"formato {doc['format']}, atteso 0")

    n_cases = n_dec = n_enc = n_inv = 0
    for case in doc["cases"]:
        name = case["name"]
        try:
            roots = [native(r) for r in case["roots"]]
        except Exception as exc:
            fail(name, f"radici non costruibili: {exc!r}")
        for enc in case["encodings"]:
            hex_ = enc["hex"]
            try:
                got = dedup.decode_many(bytes.fromhex(hex_))
            except Exception as exc:
                fail(name, f"decode {hex_}: {exc!r}")
            try:
                same(roots, got, "radici")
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
                    fail(name, f"encode level4={level4}: {out} invece di {hex_}")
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
            fail(inv["name"], f"errore non ValueError: {exc!r}")
        fail(inv["name"], "decodificato senza errore")

    print(f"casi {n_cases}, decodifiche {n_dec}, codifiche {n_enc}, invalidi {n_inv}")
    print("python conformance: ok")


if __name__ == "__main__":
    main()
