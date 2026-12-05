# deDUP

Formato binario per il trasferimento di dati strutturati. Parte dal dato, non dal testo:
chiavi, forme degli oggetti e valori ripetuti sono scritti una sola volta in una legenda
che viaggia nel messaggio, senza dizionari esterni. Il livello 4 aggiunge colonne per tipo
e compressione entropica.

*A compact binary format for structured data: keys, object shapes and repeated values are
written once in an in-message legend; level 4 adds typed columns and entropy coding.*

## Risultati

Dimensione rispetto al JSON compatto su 14 file JSON pubblici (più basso è meglio):

| file | deDUP L4 | JSON+gzip | JSON+zstd |
|---|--:|--:|--:|
| citm_catalog | **1,9%** | 3,2% | 2,5% |
| twitter | **8,5%** | 9,5% | 8,8% |
| gsoc-2018 | **13,2%** | 33,3% | 14,9% |
| marine_ik | **16,6%** | 22,4% | 23,7% |
| semanticscholar | **32,4%** | 40,9% | 39,6% |
| canada | 30,1% | **26,5%** | 27,3% |

deDUP L4 è più piccolo di JSON+gzip su 11 file su 14 e legge più velocemente di gzip e zstd
su 13 su 14. In scrittura è più veloce di gzip e 2–4 volte più lento di zstd -3.
Dettagli in [bench_corpus.md](bench_corpus.md).

## Implementazioni

| linguaggio | dove | pacchetto |
|---|---|---|
| Rust (riferimento) | [`src/`](src) | — |
| Python ≥ 3.9 | [`bindings/python`](bindings/python) | `dedup-format` |
| Node ≥ 18 | [`bindings/node`](bindings/node) | `dedup-format` |
| Browser e Node (WebAssembly) | [`bindings/wasm`](bindings/wasm) | `dedup-format-wasm` |
| C / C++ (API a eventi) | [`bindings/c`](bindings/c) | header `dedup.h` |

Tutte superano la stessa [suite di conformità](conformance/README.md).

```python
import dedup
data = dedup.encode({"utenti": [{"id": 1, "nome": "Ada"}, {"id": 2, "nome": "Lin"}]})
dedup.decode(data)
```

```js
const dedup = require("dedup-format");
dedup.decode(dedup.encode({ id: 1, tag: ["a", "b"] }));
```

## Sviluppo

```sh
cargo test --release          # core
sh conformance/all.sh         # conformità su tutte le implementazioni
sh scripts/build-packages.sh  # pacchetti in dist/
```

Servono Rust, Python 3 con un `.venv` contenente `maturin`, Node, il target
`wasm32-unknown-unknown` e `wasm-bindgen-cli` 0.2.130.

Specifica del formato: [SPEC.md](SPEC.md).

## Licenza

[PolyForm Noncommercial 1.0.0](LICENSE.md): gratuito per ogni uso non commerciale.
Per l'uso commerciale serve una licenza: vedi [COMMERCIAL.md](COMMERCIAL.md).
