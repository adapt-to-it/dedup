# dedup-format (Python)

Binding Python di deDUP, un formato binario per il trasferimento di dati strutturati.
Chiavi, forme degli oggetti e valori ripetuti sono scritti una volta sola in una legenda;
il livello 4 aggiunge colonne per tipo e compressione entropica.

```python
import dedup

data = dedup.encode({"utenti": [{"id": 1, "nome": "Ada"}, {"id": 2, "nome": "Lin"}]})
assert dedup.decode(data)["utenti"][1]["nome"] == "Lin"

# più radici, una legenda condivisa
blob = dedup.encode_many([{"a": 1}, {"a": 2}])
assert dedup.decode_many(blob) == [{"a": 1}, {"a": 2}]
```

| deDUP | Python |
|---|---|
| null, bool, int (64 bit), float | `None`, `bool`, `int`, `float` |
| string, bytes | `str`, `bytes` |
| list, map (chiavi stringa) | `list` (anche `tuple` in ingresso), `dict` |
| istante, istante con fuso, data, ora | `datetime` (con fuso), `date`, `time` |
| decimal | `decimal.Decimal` |

Errori: `TypeError` per tipi non rappresentabili, `OverflowError` per interi oltre 64 bit,
`ValueError` per messaggi non validi.

Formato: versione 1. Specifica e vettori di conformità nel repository del progetto.
