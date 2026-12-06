# deDUP — a compact binary serialization format with in-message deduplication

[![CI](https://github.com/adapt-to-it/dedup/actions/workflows/ci.yml/badge.svg)](https://github.com/adapt-to-it/dedup/actions/workflows/ci.yml)
[![License: PolyForm Noncommercial](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue)](LICENSE.md)
[![Format: v1](https://img.shields.io/badge/format-v1-informational)](SPEC.md)

**deDUP** is a self-describing binary serialization format for structured data and a
schema-free alternative to JSON, MessagePack and CBOR. Keys, object shapes and repeated
values are stored once in a legend that travels inside the message; an optional level adds
typed columns, LZ matching and Huffman entropy coding. The reference implementation is in
Rust, with bindings for Python, Node.js, WebAssembly (browser) and C.

## Abstract

Text formats such as JSON spend most of their bytes repeating the same keys, the same object
layouts and the same values across records. General-purpose compressors (gzip, zstd) recover
part of that redundancy, but they see bytes, not structure, and add a second pass on both ends.
deDUP removes the redundancy at the data-model level: an encoder collects keys, shapes (ordered
key sets), repeated values and frequent substrings into a per-message legend and replaces each
occurrence with a small index. A second level (L4) splits the remaining values into typed
columns and compresses each column with LZ77-style matching and canonical Huffman codes.
Messages remain self-contained: no external dictionary or schema is needed to decode them.
On the 14 documents of the public simdjson-data corpus, deDUP L4 is **22.1%** of compact JSON
in aggregate, against 32.2% for JSON+gzip and 28.7% for JSON+zstd; it is smaller than
JSON+gzip and JSON+zstd on all 14 files, and decodes faster than both pipelines on all 14.

## 1. Motivation

API payloads, event streams and data exports are dominated by arrays of similar objects.
In such data:

- the **same keys** repeat in every record;
- the **same shape** (the ordered set of keys) repeats in every element of an array;
- **categorical values** (status codes, country names, enum strings) repeat across records;
- **long strings** share prefixes and fragments (URLs, paths, identifiers).

Binary JSON encodings such as MessagePack or CBOR remove syntax but keep all of this
repetition (MessagePack is 85.9% of JSON on the corpus below). Schema-based formats such as
Protocol Buffers or Avro remove keys, but require a schema shared in advance. deDUP targets the
space in between: no schema, with the redundancy removed inside each message.

## 2. Design

The full, normative description is in [SPEC.md](SPEC.md). In short:

**Data model.** null, bool, 64-bit int, float (32/64-bit), UTF-8 string, bytes, list,
map with string keys (insertion order preserved), SQL-style dates (timestamp, timestamp with
offset, date, time) and exact decimals (128-bit mantissa plus scale).

**Legend.** Each message carries a legend with four sections — keys, shapes, values and
tokens — referenced by varint indices. An object whose keys match a shape is written as the
shape index followed by its values only. A legend entry is emitted only when it pays for
itself (convenience rule, SPEC §10); an encoder that deduplicates nothing still produces a
valid message.

**Tokens.** Frequent substrings (for example URL prefixes) are stored once; strings are
written as sequences of token references and literal fragments.

**Blocks.** A message can be split into blocks with a block index and optional CRC32C, so a
reader can locate any root without decoding the previous blocks. Each block depends only on the
global legend, never on other blocks.

**Level 4 (columns and entropy).** Values are routed into typed streams (integers with delta
coding, floats, strings, dates, decimals, structure). Each stream is coded with an LZ77-style
match finder and canonical Huffman codes, and falls back to a plain encoding whenever that is
smaller. Strings are delimited rather than length-prefixed, and a string that contains one of
the last few values (a URL built from a name, an id repeated as text) is written as a reference
to that value plus the text around it. The legend itself is packed into two compressed streams.

**Decoder-defined format.** The specification describes how to read a message; how an encoder
finds repetitions (hashing, SIMD, heuristics) is not normative.

## 3. Evaluation

**Setup.** The 14 JSON documents of the
[simdjson-data](https://github.com/simdjson/simdjson-data) corpus (18.9 MB in total), Apple M1
Pro, Rust release build. Baselines: compact JSON with `serde_json`, JSON+gzip (level 6),
JSON+zstd (level 3), MessagePack (`rmp-serde`). Times are the median of 5 runs and include
parsing into an in-memory tree on decode. Full results: [bench_corpus.md](bench_corpus.md).

![Size relative to compact JSON per document for deDUP L4, JSON+zstd, JSON+gzip and MessagePack](docs/charts/size.svg)

**Size relative to compact JSON** (lower is better; best per row in bold):

| document | JSON size | MessagePack | JSON+gzip | JSON+zstd | deDUP L4 |
|---|--:|--:|--:|--:|--:|
| citm_catalog | 500 KB | 68.5% | 3.2% | 2.5% | **1.9%** |
| instruments | 108 KB | 78.1% | 2.7% | 2.9% | **2.7%** |
| twitter | 467 KB | 86.0% | 9.5% | 8.8% | **8.0%** |
| apache_builds | 95 KB | 88.8% | 10.9% | 12.2% | **8.4%** |
| random | 461 KB | 82.4% | 15.1% | 14.1% | **9.6%** |
| gsoc-2018 | 3.1 MB | 97.5% | 33.3% | 14.9% | **12.9%** |
| amazon_cellphones | 278 KB | 97.1% | 17.3% | 18.2% | **15.4%** |
| canada | 2.1 MB | 51.2% | 26.5% | 27.3% | **15.9%** |
| marine_ik | 1.8 MB | 83.9% | 22.4% | 23.7% | **16.6%** |
| github_events | 53 KB | 91.8% | 17.8% | 17.3% | **16.9%** |
| update-center | 533 KB | 89.3% | 22.2% | 21.9% | **18.8%** |
| mesh | 651 KB | 63.6% | 28.5% | 28.3% | **19.2%** |
| semanticscholar-corpus | 8.6 MB | 93.4% | 40.9% | 39.6% | **31.5%** |
| numbers | 150 KB | 60.0% | 45.6% | 45.1% | **35.7%** |
| **whole corpus** | **18.9 MB** | **85.9%** | **32.2%** | **28.7%** | **22.1%** |

![Encode and decode time per document on a logarithmic scale for deDUP L4, JSON+zstd, JSON+gzip and MessagePack](docs/charts/time.svg)

**Speed, whole corpus** (sum over the 14 documents):

| format | encode ms | decode ms |
|---|--:|--:|
| JSON | 19.9 | 65.3 |
| MessagePack | 9.9 | 51.6 |
| JSON+gzip | 432.4 | 119.5 |
| JSON+zstd | 82.7 | 81.6 |
| deDUP L4 | 162.0 | 46.2 |

Decoding deDUP L4 is about 1.4× faster than parsing uncompressed JSON and about 10% faster than
MessagePack in aggregate (faster on 9 of the 14 documents), while transferring less than a quarter
of the bytes. Encoding is about 2.7× faster than JSON+gzip and about 2× slower than JSON+zstd at
level 3.

## 4. Limitations

- **Encoding speed.** zstd at level 3 encodes faster; deDUP spends the difference on finding
  repetitions.
- **No random update in place.** Changing a value requires re-encoding the message; the
  format is designed for transfer, not as a mutable store.
- **JavaScript type mapping.** Dates map to `Date` (millisecond precision, offset not kept)
  and integers beyond 2⁵³ to `BigInt`.
- **Canonical encoding** is not defined yet: two conforming encoders may produce different
  bytes for the same data.

## 5. Related work

- **MessagePack, CBOR, BSON, Smile** — binary JSON-like encodings. Smile and CBOR (with the
  stringref extension) share repeated strings; none stores object shapes or uses entropy coding.
- **Protocol Buffers, FlatBuffers, Cap'n Proto, Avro** — schema-based; keys disappear, but the
  schema must be distributed separately.
- **Parquet, ORC, Arrow** — columnar formats for analytics storage; deDUP borrows typed
  columns but targets single self-contained messages of arbitrary nesting.
- **gzip, zstd, Brotli** — general-purpose byte compressors; zstd and Brotli also support
  external dictionaries, which deDUP avoids by carrying the legend in the message.

## 6. Implementations

| language | location | package | install |
|---|---|---|---|
| Rust (reference) | [`src/`](src) | — | — |
| Python ≥ 3.9 | [`bindings/python`](bindings/python) | `dedup-format` | wheel from [Releases](https://github.com/adapt-to-it/dedup/releases) |
| Node.js ≥ 18 | [`bindings/node`](bindings/node) | `dedup-format` | tarball from Releases |
| Browser / WebAssembly | [`bindings/wasm`](bindings/wasm) | `dedup-format-wasm` | tarball from Releases |
| C / C++ | [`bindings/c`](bindings/c) | `dedup.h` + `libdedup_c` | build from source |

All implementations share one API (`encode`, `decode`, `encode_many`, `decode_many`) and pass
the same [conformance suite](conformance/README.md): 27 cases, 63 encodings and 38 invalid
messages that must be rejected.

```python
import dedup

data = dedup.encode({"users": [{"id": 1, "name": "Ada"}, {"id": 2, "name": "Lin"}]})
assert dedup.decode(data)["users"][1]["name"] == "Lin"
```

```js
const dedup = require("dedup-format");

const bytes = dedup.encode({ id: 1, tags: ["a", "b"] });
dedup.decode(bytes); // { id: 1, tags: ["a", "b"] }
```

## 7. Reproducing the results

```sh
git clone https://github.com/simdjson/simdjson-data corpus-src
mkdir -p corpus && for f in amazon_cellphones.ndjson apache_builds.json canada.json citm_catalog.json \
  github_events.json gsoc-2018.json instruments.json marine_ik.json mesh.json numbers.json \
  random.json semanticscholar-corpus.json twitter.json update-center.json; do
  cp corpus-src/jsonexamples/$f corpus/; done
cargo run --release --example bench -- --corpus corpus
python3 scripts/charts.py   # redraw docs/charts/*.svg from bench_corpus.md
```

Development: `cargo test --release` (core), `sh conformance/all.sh` (all implementations),
`sh scripts/build-packages.sh` (packages in `dist/`). The bindings need Python 3 with
`maturin` in `.venv`, Node.js, the `wasm32-unknown-unknown` target and `wasm-bindgen-cli`
0.2.130. Release process: [RELEASING.md](RELEASING.md).

## Citation

If you use deDUP in research, please cite it using [CITATION.cff](CITATION.cff)
(GitHub shows a "Cite this repository" button).

## License

[PolyForm Noncommercial 1.0.0](LICENSE.md): free for any noncommercial use, including
research, education and personal projects. Commercial use requires a license from the
author — see [COMMERCIAL.md](COMMERCIAL.md).
