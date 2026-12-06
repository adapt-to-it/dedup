# deDUP conformance vectors

Every implementation of the format, in any language, must pass these vectors.
The files `vectors.json` and `vectors.txt` are **generated** by the Rust reference core with:

    cargo run --release --example conformance

They are not edited by hand: change the cases in `examples/conformance.rs` and regenerate them.

## Rules

1. **Decoding (mandatory).** For every valid encoding, `decode(hex)` must return exactly the roots of the case.
   Floats are compared bit by bit (so `-0.0` ≠ `0.0`, and a NaN must remain the NaN with the same bits).
2. **Rejection (mandatory).** Every vector in `invalid` must produce an error. Which error does not matter,
   but the decoder must never crash, enter an infinite loop or return data.
3. **Encoding (optional for other implementations).** A different encoder may choose different bytes and still be correct,
   as long as the result satisfies rule 1. The reference bindings, however, check that `encode(roots, options)` produces
   exactly `hex`, when the options are reachable from their API and the values can be represented without loss in the language.

## `vectors.json`

```json
{
  "format": 0,
  "cases": [
    {
      "name": "scalar-types",
      "roots": [ <value>, ... ],
      "encodings": [
        { "opts": { "shapes": true, "value_refs": true, "tokens": true, "entropy": true,
                    "block_roots": 0, "index": false, "crc": false, "legend_copy_every": 0,
                    "plain": true },
          "hex": "..." }
      ]
    }
  ],
  "invalid": [ { "name": "scalar-types/truncated-12", "hex": "..." } ]
}
```

The options are the fields of `EncodeOptions`. The binding APIs expose only `level4` (= `entropy`); with
`level4` the other options have their default values: `shapes`, `value_refs`, `tokens` true, `block_roots` 0,
`index` and `crc` false, `legend_copy_every` 0, `plain` true. Where level 4 with `plain` writes the message
without legend (SPEC §4.2), the case also has the encoding with `plain` false, in columns.

### Typed values

Every value is an array whose first element is the type. 64-bit integers are decimal strings,
because in JSON (and in JavaScript) a number loses precision beyond 2^53.

| deDUP type | form | example |
|---|---|---|
| null | `["null"]` | |
| bool | `["bool", b]` | `["bool", true]` |
| int (i64) | `["int", "decimal"]` | `["int", "-9223372036854775808"]` |
| float (f64) | `["float", "16 hex digits of the bits, big-endian"]` | `["float", "8000000000000000"]` = -0.0 |
| string | `["str", "text"]` | |
| bytes | `["bytes", "hex"]` | `["bytes", "00ff"]` |
| list | `["list", [values]]` | |
| map | `["map", [["key", value], ...]]` | the order of the pairs matters |
| UTC timestamp | `["ts", "microseconds since the epoch"]` | |
| timestamp with time zone | `["tstz", "UTC microseconds", offset_minutes]` | |
| day | `["day", days_since_1970_01_01]` | |
| time | `["time", "microseconds since midnight"]` | |
| decimal | `["dec", "i128 mantissa as decimal", scale]` | `["dec", "-12345", 2]` = -123.45 |

## `vectors.txt`

The same data in a flat, event-based form, one line per event, for languages without a JSON parser (C).
Fields are separated by a space; strings, keys and bytes are in hex (`-` if empty).

```
case <name>
null | bool 0|1 | int <i64> | float <16 hex> | str <hex> | bytes <hex>
list_begin | list_end | map_begin | key <hex> | map_end
ts <i64> | tstz <i64> <offset> | day <i32> | time <u64> | dec <hi i64> <lo u64> <scale>
enc <shapes> <value_refs> <tokens> <entropy> <block_roots> <index> <crc> <legend_copy_every> <plain> <hex>
end
invalid <name> <hex>
```

The events between `case` and `enc` are the roots in order (pre-order, like the C event-based API). The `enc` flags are `0`/`1`.
The decimal is split as in the C API: `mantissa = (hi << 64) | lo`, with `lo` unsigned.
