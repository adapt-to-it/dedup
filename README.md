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
Byte compressors at their highest settings come close in size (JSON+zstd-19 23.4%,
JSON+Brotli-11 21.8%) at 35 to 125 times the encoding time, and on messages of a single small
record they are smaller than deDUP (§3).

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

**Small messages.** At level 4 a message of a few kilobytes with little repetition is written
without a legend: keys in full and a single compressed stream (SPEC §4.2). The encoder decides
per message (SPEC §10); larger or repetitive messages are unchanged.

**Decoder-defined format.** The specification describes how to read a message; how an encoder
finds repetitions (hashing, SIMD, heuristics) is not normative.

## 3. Evaluation

**Setup.** The 14 JSON documents of the
[simdjson-data](https://github.com/simdjson/simdjson-data) corpus (18.9 MB in total), Apple M1
Pro, Rust release build. Baselines: compact JSON with `serde_json`, JSON+gzip (level 6),
JSON+zstd (level 3), MessagePack (`rmp-serde`); and, as stronger settings, zstd level 19 and
Brotli quality 11 on JSON, and zstd on MessagePack. Times are the median of 5 runs and include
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
| JSON | 20.9 | 64.2 |
| MessagePack | 10.1 | 52.2 |
| JSON+gzip | 434.9 | 121.5 |
| JSON+zstd | 80.1 | 87.3 |
| deDUP L4 | 157.7 | 45.4 |

Decoding deDUP L4 is about 1.4× faster than parsing uncompressed JSON and about 15% faster than
MessagePack in aggregate (faster on 9 of the 14 documents), while transferring less than a quarter
of the bytes. Encoding is about 2.8× faster than JSON+gzip and about 2.0× slower than JSON+zstd at
level 3.

**Stronger compressor settings, whole corpus.** At their highest settings the byte compressors
close the size gap: Brotli quality 11 on JSON is slightly smaller than deDUP L4 in aggregate, at
more than 100 times the encoding time.

| format | size | encode ms | decode ms | deDUP L4 smaller on |
|---|--:|--:|--:|--:|
| JSON+zstd-19 | 23.4% | 5604 | 88.9 | 7 of 14 |
| JSON+brotli-11 | 21.8% | 19862 | 135.0 | 4 of 14 |
| MessagePack+zstd-19 | 24.3% | 4277 | 78.3 | 11 of 14 |
| deDUP L4 | 22.1% | 158 | 45.4 |  |

**Small messages.** Each record of the six documents that hold a list of records, encoded as a
message of its own (sizes relative to compact JSON; full results:
[bench_corpus_small.md](bench_corpus_small.md)). The zstd dictionary is trained on other records
of the same document and has to be shared with the reader in advance.

| dataset | records | mean JSON size | MessagePack | JSON+zstd-19 | deDUP L4 | JSON+zstd-19+dict |
|---|--:|--:|--:|--:|--:|--:|
| instruments | 120 | 73 B | 72.5% | 94.0% | 84.7% | 37.1% |
| apache_builds | 437 | 106 B | 89.6% | 86.2% | 93.4% | 33.7% |
| random | 500 | 460 B | 82.5% | 71.3% | 83.1% | 16.6% |
| semanticscholar-corpus | 1000 | 1658 B | 93.3% | 55.3% | 64.5% | 36.4% |
| citm_catalog | 121 | 1869 B | 68.3% | 15.9% | 18.4% | 6.0% |
| twitter | 50 | 4746 B | 86.1% | 32.4% | 38.5% | 12.5% |
| **all records** | **2228** | | **89.1%** | **51.6%** | **60.0%** | **29.3%** |

A self-contained message of one record has little to deduplicate. In aggregate deDUP L4 is
smaller than MessagePack, though not on the three datasets with records under 500 bytes; it is
larger than JSON+zstd-19 (60.0% against 51.6%) and than JSON+Brotli-11 (43.1%), and a shared
dictionary is far ahead (29.3%). Encoding all the records
takes 45 ms with deDUP L4 against 287 ms with zstd-19; decoding takes 16 ms against 19 ms.

## 4. Limitations

- **Small messages.** A message of a single small record gains little: there is nothing to
  deduplicate, and byte compressors with a shared dictionary are much smaller (§3). Sending
  several records per message is where the format pays off.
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
