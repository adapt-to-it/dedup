# Vettori di conformità deDUP

Ogni implementazione del formato, in qualunque linguaggio, deve superare questi vettori.
I file `vectors.json` e `vectors.txt` sono **generati** dal core Rust di riferimento con:

    cargo run --release --example conformance

Non si modificano a mano: si cambiano i casi in `examples/conformance.rs` e si rigenerano.

## Regole

1. **Decodifica (obbligatoria).** Per ogni codifica valida, `decode(hex)` deve restituire esattamente le radici del caso.
   I float si confrontano per bit (quindi `-0.0` ≠ `0.0`, e un NaN deve restare il NaN con gli stessi bit).
2. **Rifiuto (obbligatorio).** Ogni vettore in `invalid` deve produrre un errore. Non conta quale errore,
   ma il decoder non deve mai andare in crash, entrare in un ciclo infinito o restituire dati.
3. **Codifica (facoltativa per altre implementazioni).** Un encoder diverso può scegliere byte diversi ed essere comunque corretto,
   purché il risultato rispetti la regola 1. I binding di riferimento verificano però che `encode(radici, opzioni)` produca
   esattamente `hex`, quando le opzioni sono raggiungibili dalla loro API e i valori si rappresentano senza perdita nel linguaggio.

## `vectors.json`

```json
{
  "format": 0,
  "cases": [
    {
      "name": "tipi-scalari",
      "roots": [ <valore>, ... ],
      "encodings": [
        { "opts": { "shapes": true, "value_refs": true, "tokens": true, "entropy": true,
                    "block_roots": 0, "index": false, "crc": false, "legend_copy_every": 0 },
          "hex": "..." }
      ]
    }
  ],
  "invalid": [ { "name": "tipi-scalari/tronco-12", "hex": "..." } ]
}
```

Le opzioni sono i campi di `EncodeOptions`. Le API dei binding espongono solo `level4` (= `entropy`); con
`level4` le altre opzioni hanno i valori predefiniti: `shapes`, `value_refs`, `tokens` veri, `block_roots` 0,
`index` e `crc` falsi, `legend_copy_every` 0.

### Valori tipizzati

Ogni valore è un array il cui primo elemento è il tipo. Gli interi a 64 bit sono stringhe decimali,
perché in JSON (e in JavaScript) un numero perde precisione oltre 2^53.

| tipo deDUP | forma | esempio |
|---|---|---|
| null | `["null"]` | |
| bool | `["bool", b]` | `["bool", true]` |
| int (i64) | `["int", "decimale"]` | `["int", "-9223372036854775808"]` |
| float (f64) | `["float", "16 cifre hex dei bit, big-endian"]` | `["float", "8000000000000000"]` = -0.0 |
| stringa | `["str", "testo"]` | |
| byte | `["bytes", "hex"]` | `["bytes", "00ff"]` |
| lista | `["list", [valori]]` | |
| mappa | `["map", [["chiave", valore], ...]]` | l'ordine delle coppie conta |
| timestamp UTC | `["ts", "microsecondi dall'epoch"]` | |
| timestamp con fuso | `["tstz", "microsecondi UTC", offset_minuti]` | |
| giorno | `["day", giorni_dal_1970_01_01]` | |
| ora | `["time", "microsecondi dalla mezzanotte"]` | |
| decimale | `["dec", "mantissa i128 decimale", scala]` | `["dec", "-12345", 2]` = -123,45 |

## `vectors.txt`

Gli stessi dati in forma piatta a eventi, una riga per evento, per i linguaggi senza un parser JSON (C).
Campi separati da uno spazio; stringhe, chiavi e byte in hex (`-` se vuoti).

```
case <nome>
null | bool 0|1 | int <i64> | float <16 hex> | str <hex> | bytes <hex>
list_begin | list_end | map_begin | key <hex> | map_end
ts <i64> | tstz <i64> <offset> | day <i32> | time <u64> | dec <hi i64> <lo u64> <scala>
enc <shapes> <value_refs> <tokens> <entropy> <block_roots> <index> <crc> <legend_copy_every> <hex>
end
invalid <nome> <hex>
```

Gli eventi tra `case` ed `enc` sono le radici in ordine (pre-ordine, come l'API C a eventi). I flag di `enc` sono `0`/`1`.
Il decimale è diviso come nell'API C: `mantissa = (hi << 64) | lo`, con `lo` senza segno.
