# deDUP — a compact binary serialization format with in-message deduplication

[![CI](https://github.com/adapt-to-it/dedup/actions/workflows/ci.yml/badge.svg)](https://github.com/adapt-to-it/dedup/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Format: v1](https://img.shields.io/badge/format-v1-informational)](SPEC.md)

**deDUP** is a self-describing binary serialization format for structured data and a
schema-free alternative to JSON, MessagePack and CBOR. Keys, object shapes and repeated
values are stored once in a legend that travels inside the message; an optional level adds
typed columns, LZ matching and Huffman entropy coding. The reference implementation is in
Rust, with bindings for Python, Node.js, WebAssembly (browser), C and PHP.

**[Try it in the browser](https://adapt-to-it.github.io/dedup/)**: paste a JSON document and
compare deDUP with JSON, MessagePack, gzip, Brotli and zstd. Everything runs locally in
WebAssembly; the data never leaves the page.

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
parsing into an in-memory tree on decode. Full results: [bench_corpus.md](bench_corpus.md); the contribution of each level is in
[bench_ablation.md](bench_ablation.md).

**OpenZL.** [OpenZL](https://github.com/meta/openzl) 0.3.0 has no JSON parser, so JSON goes
through its generic graph. Even trained on each document itself (training not counted), it reaches
25.8% on the whole corpus against 22.1% for deDUP L4; deDUP L4 is smaller on 11 of 14 documents (OpenZL wins on citm_catalog, github_events and
instruments).
Details: [bench_openzl.md](bench_openzl.md).

![Size relative to compact JSON per document for deDUP L4, JSON+zstd, JSON+gzip, MessagePack, JSON+zstd-19, JSON+brotli-11 and MessagePack+zstd-19](docs/charts/size.svg)

**Size relative to compact JSON** (lower is better; best per row in bold):

| document | JSON size | deDUP L4 | MessagePack | JSON+gzip | JSON+zstd | JSON+zstd-19 | JSON+brotli-11 | MessagePack+zstd-19 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| citm_catalog | 500 KB | 1.9% | 68.5% | 3.2% | 2.5% | 1.7% | **1.6%** | 1.8% |
| instruments | 108 KB | 2.7% | 78.1% | 2.7% | 2.9% | 2.2% | **2.0%** | 2.3% |
| twitter | 467 KB | 8.0% | 86.0% | 9.5% | 8.8% | 7.7% | **6.8%** | 8.0% |
| apache_builds | 95 KB | **8.4%** | 88.8% | 10.9% | 12.2% | 10.1% | 9.6% | 12.0% |
| random | 461 KB | 9.6% | 82.4% | 15.1% | 14.1% | 10.2% | **9.5%** | 10.3% |
| gsoc-2018 | 3.1 MB | 12.9% | 97.5% | 33.3% | 14.9% | 11.8% | **11.3%** | 12.1% |
| amazon_cellphones | 278 KB | 15.4% | 97.1% | 17.3% | 18.2% | 15.2% | **14.4%** | 16.3% |
| canada | 2.1 MB | **15.9%** | 51.2% | 26.5% | 27.3% | 20.7% | 20.9% | 19.7% |
| marine_ik | 1.8 MB | 16.6% | 83.9% | 22.4% | 23.7% | 17.1% | **16.4%** | 23.1% |
| github_events | 53 KB | 16.8% | 91.8% | 17.8% | 17.3% | 15.7% | **14.1%** | 16.9% |
| update-center | 533 KB | 18.8% | 89.3% | 22.2% | 21.9% | 18.3% | **17.2%** | 19.5% |
| mesh | 651 KB | **19.2%** | 63.6% | 28.5% | 28.3% | 22.4% | 21.7% | 23.3% |
| semanticscholar-corpus | 8.6 MB | 31.5% | 93.4% | 40.9% | 39.6% | 33.4% | **30.1%** | 33.7% |
| numbers | 150 KB | **35.7%** | 60.0% | 45.6% | 45.1% | 37.1% | 40.5% | 49.7% |
| **whole corpus** | **18.9 MB** | 22.1% | 85.9% | 32.2% | 28.7% | 23.4% | **21.8%** | 24.3% |

![Encode and decode time per document on a logarithmic scale for deDUP L4, JSON+zstd, JSON+gzip, MessagePack, JSON+zstd-19, JSON+brotli-11 and MessagePack+zstd-19](docs/charts/time.svg)

**Size and speed, whole corpus** (sum over the 14 documents):

| format | size | encode ms | decode ms |
|---|--:|--:|--:|
| JSON | 100.0% | 22.5 | 70.5 |
| deDUP L4 | 22.1% | 170.6 | 51.2 |
| MessagePack | 85.9% | 10.0 | 55.7 |
| JSON+gzip | 32.2% | 455.4 | 139.1 |
| JSON+zstd | 28.7% | 89.7 | 91.1 |
| JSON+zstd-19 | 23.4% | 6456 | 94.6 |
| JSON+brotli-11 | 21.8% | 21298 | 133.2 |
| MessagePack+zstd-19 | 24.3% | 4331 | 75.5 |

Decoding deDUP L4 is about 1.4× faster than parsing uncompressed JSON and about 9% faster than
MessagePack in aggregate (faster on 9 of the 14 documents), while transferring less than a quarter
of the bytes. Encoding is about 2.7× faster than JSON+gzip and about 1.9× slower than JSON+zstd at
level 3.

**Stronger compressor settings.** At their highest settings the byte compressors close the size
gap: Brotli quality 11 on JSON is slightly smaller than deDUP L4 in aggregate, at more than 100
times the encoding time. deDUP L4 is the smaller of the two on 7 of the 14 documents against
JSON+zstd-19, on 4 against JSON+Brotli-11 and on 11 against MessagePack+zstd-19.

**Small messages.** Each record of the six documents that hold a list of records, encoded as a
message of its own (sizes relative to compact JSON; full results:
[bench_corpus_small.md](bench_corpus_small.md)). The zstd dictionary is trained on other records
of the same document and has to be shared with the reader in advance.

| dataset | records | mean JSON size | deDUP L4 | MessagePack | JSON+zstd-19 | JSON+brotli-11 | JSON+zstd-3+dict | JSON+zstd-19+dict |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| instruments | 120 | 73 B | 84.7% | 72.5% | 94.0% | 97.8% | 31.7% | 37.1% |
| apache_builds | 437 | 106 B | 93.1% | 89.6% | 86.2% | 82.9% | 39.0% | 33.7% |
| random | 500 | 460 B | 82.7% | 82.5% | 71.3% | 58.5% | 19.8% | 16.6% |
| semanticscholar-corpus | 1000 | 1658 B | 62.8% | 93.3% | 55.3% | 46.0% | 40.4% | 36.4% |
| citm_catalog | 121 | 1869 B | 18.0% | 68.3% | 15.9% | 13.9% | 8.6% | 6.0% |
| twitter | 50 | 4746 B | 37.7% | 86.1% | 32.4% | 26.7% | 15.4% | 12.5% |
| **all records** | **2228** | | **58.7%** | **89.1%** | **51.6%** | **43.1%** | **32.9%** | **29.3%** |

![Size of single-record messages relative to compact JSON for MessagePack, JSON+zstd-19, JSON+brotli-11, deDUP L4 and JSON+zstd-19 with a shared dictionary](docs/charts/small.svg)

A self-contained message of one record has little to deduplicate. In aggregate deDUP L4 is
smaller than MessagePack, though not on the three datasets with records under 500 bytes; it is
larger than JSON+zstd-19 (58.7% against 51.6%) and than JSON+Brotli-11 (43.1%), and a shared
dictionary is far ahead (29.3%). Encoding all the records takes 49 ms with deDUP L4 against
300 ms with zstd-19; decoding takes 17 ms against 20 ms.

**Large JSON Lines files.** Three files of 200–310 MB: one hour of
[GH Archive](https://www.gharchive.org/) (`2024-01-14-3`) and the *All Beauty* reviews and
product metadata of [Amazon Reviews 2023](https://amazon-reviews-2023.github.io/). Size as % of
the compact text, encode time in seconds, single thread
([bench_jsonl.md](bench_jsonl.md), `scripts/bench_jsonl.py`):

| dataset | deDUP L4 | deDUP max | zstd-19 long | brotli-11 | xz -9e | Aqueous -9 |
|---|--:|--:|--:|--:|--:|--:|
| GH Archive (300 MB) | 5.83% (1.6) | **5.18%** (51) | 5.60% (79) | 5.92% (285) | 5.37% (112) | 6.56% (51) |
| Amazon reviews (312 MB) | 20.49% (4.4) | 17.73% (125) | 20.24% (155) | 19.60% (515) | 18.62% (207) | **17.52%** (41) |
| Amazon products (204 MB) | 13.16% (2.8) | 11.54% (72) | 12.15% (80) | 12.20% (295) | **11.14%** (103) | 11.56% (36) |

![Size and encode time on three large JSON Lines files for deDUP L4, deDUP max, zstd-3, zstd-19 long, brotli-11, xz -9e and Aqueous -9](docs/charts/jsonl.svg)

*deDUP max* is level 4 with optimal LZ parsing (`EncodeOptions::optimal`): same format and
decoder, 0.4–0.7 s to decode each file, never larger than level 4 (each stream keeps the smaller
of the optimal and the greedy parse), but it writes faster than xz -9e (in half to two thirds of its time). Level 4 alone is
the fast choice; on free text (reviews, descriptions) the gap to xz comes from its Huffman
coding, where context-modelling coders do better.

## 4. Limitations

- **Small messages.** A message of a single small record gains little: there is nothing to
  deduplicate, and byte compressors with a shared dictionary are much smaller (§3). Sending
  several records per message is where the format pays off.
- **Encoding speed.** zstd at level 3 encodes faster; deDUP spends the difference on finding
  repetitions. The optimal parsing option takes half to two thirds of the time of xz -9e (§3).
- **No random update in place.** Changing a value requires re-encoding the message; the
  format is designed for transfer, not as a mutable store.
- **JavaScript type mapping.** Dates map to `Date` (millisecond precision, offset not kept)
  and integers beyond 2⁵³ to `BigInt`.
- **Untrusted input.** A few bytes of a valid message can expand to gigabytes of values (a run
  of one byte, a long LZ match, a string referenced many times). For input you do not trust use
  `decode_with_limit` (or `decode_block_with_limit`, `BlockReader::with_limit`), which stops with
  `Error::Limit` before passing a memory budget; `decode` has none (SPEC §14). In the bindings:
  `max_bytes=` in Python, `{ maxBytes }` in Node and WebAssembly, `dd_reader_new_limit` in C,
  `$max_bytes` in PHP.
- **Nesting.** The decoder accepts values down to depth 512 (roots at depth 0), and `encode`
  refuses anything deeper rather than write a message nobody can read: `Error::Depth` in Rust,
  `DD_ERR_DEPTH` in C, `nesting deeper than 512 levels` in the other bindings.
  The decoder is fuzzed (RELEASING.md).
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
| Rust (reference) | [`src/`](src) | `dedup-format` (crate `dedup`) | `cargo add dedup-format` |
| Python ≥ 3.9 | [`bindings/python`](bindings/python) | `dedup-format` | `pip install dedup-format` |
| Node.js ≥ 18 | [`bindings/node`](bindings/node) | `dedup-format` | `npm install dedup-format` |
| Browser / WebAssembly | [`bindings/wasm`](bindings/wasm) | `dedup-format-wasm` | `npm install dedup-format-wasm` |
| C / C++ | [`bindings/c`](bindings/c) | `dedup.h` + `libdedup_c` | build from source |
| PHP 8.2 – 8.5 | [`bindings/php`](bindings/php) | extension `dedup` | see [PHP](#php) |

Wheels and npm tarballs for each version are also attached to the
[Releases](https://github.com/adapt-to-it/dedup/releases), with the static C library and the
PHP extension for Linux x86_64 and aarch64.

All implementations share one API (`encode`, `decode`, `encode_many`, `decode_many`), with an
`optimal` option for smaller output at a much slower encoding (`level4 = 2` in C), and pass
the same [conformance suite](conformance/README.md): 27 cases, 63 encodings and 38 invalid
messages that must be rejected. PHP is the exception for now: `dedup_encode` and `dedup_decode`
only, and day, time and decimal can be read but not written (see [PHP](#php)).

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

### PHP

A native extension (C, over `libdedup_c`) for answering HTTP requests in deDUP instead of
JSON. It maps values the way `json_encode` and `json_decode` do: lists and arrays with keys
0..n-1 are lists, other arrays and objects are maps (public properties; `JsonSerializable` is
not called), backed enums write their value.

```php
header('Content-Type: application/x-dedup');
echo dedup_encode(['users' => [['id' => 1, 'name' => 'Ada'], ['id' => 2, 'name' => 'Lin']]]);

$data = dedup_decode(file_get_contents('php://input'), assoc: true, max_bytes: 64 << 20);
```

`dedup_encode(mixed $value, bool $level4 = true, bool $optimal = false): string` and
`dedup_decode(string $data, bool $assoc = false, ?int $max_bytes = null): mixed`; signatures and
errors in [`dedup.stub.php`](bindings/php/dedup.stub.php). Pass `max_bytes` for request bodies.

Typed values. Any `DateTimeInterface` is written as a timestamp, with its UTC offset when it is
not 0 (a named zone such as `Europe/Rome` keeps only the offset of that instant); it is read back
as a `DateTimeImmutable` in UTC or at that fixed offset. A day is read as a `DateTimeImmutable` at
midnight UTC, a time of day as an `int` of microseconds since midnight, a decimal as an exact
`string` (`"12.50"`); PHP has no type that would write them back. Microseconds, the format's
precision, are kept. Refused with a `RuntimeException`: writing a date beyond ±292 000 years
(int64 microseconds) or with an offset in seconds (local mean time before 1900 or so); reading
an offset beyond ±99:59, a time of day past 24 hours or a decimal with more than 1024 decimal
places.

Installing. The extension is a module of the PHP interpreter, not a Composer library: on a web
server it must be installed and enabled by whoever administers PHP (on cPanel, WHM or the
hosting provider), and the web server's PHP must be restarted. On a shared plan where you
cannot add modules, use the C library through FFI or answer in JSON.

- Linux x86_64 / aarch64, glibc ≥ 2.28 (EL8 and later, Debian 10+, Ubuntu 20.04+): download
  `php_dedup-VERSION_phpX.Y-ARCH-linux-glibc-nts.zip` from the
  [Releases](https://github.com/adapt-to-it/dedup/releases), for your PHP version (`php -v`),
  copy `dedup.so` into `php -r 'echo ini_get("extension_dir");'` and add `extension=dedup` to
  the server's `php.ini`. Built without thread safety (NTS), which is what PHP-FPM, CGI and
  cPanel's EA-PHP use.
- Other systems, or a thread-safe PHP: build from source. With Rust installed,
  `cd bindings/php && phpize && ./configure && make && sudo make install` builds the library
  too; without Rust, extract `libdedup_c-VERSION-ARCH-linux-glibc.tar.gz` from the Releases and
  pass `./configure --with-dedup-lib=DIR`. Windows is not supported yet.

Without the extension, `dd_encode_json` (C) turns JSON text into a message in one call, for
example through FFI after `json_encode`. Use `json_encode($value, JSON_PRESERVE_ZERO_FRACTION)`:
without the flag `1.0` becomes `1` and is written as an integer, so it decodes as `int` in every
language. The extension needs no flag: it writes PHP floats as floats.

## 7. Reproducing the results

```sh
git clone https://github.com/simdjson/simdjson-data corpus-src
mkdir -p corpus && for f in amazon_cellphones.ndjson apache_builds.json canada.json citm_catalog.json \
  github_events.json gsoc-2018.json instruments.json marine_ik.json mesh.json numbers.json \
  random.json semanticscholar-corpus.json twitter.json update-center.json; do
  cp corpus-src/jsonexamples/$f corpus/; done
cargo run --release --example bench -- --corpus corpus
python3 scripts/charts.py   # redraw docs/charts/*.svg from bench_corpus.md and bench_corpus_small.md
cargo run --release --example ablation -- corpus   # contribution of each level: bench_ablation.md
cargo run --release --example bench -- --corpus corpus --dump-json dump   # the JSON measured above
python3 scripts/bench_openzl.py path/to/zli dump   # OpenZL (CLI built from source): bench_openzl.md
```

Large JSON Lines files (§3): GH Archive hour `2024-01-14-3`
(`https://data.gharchive.org/2024-01-14-3.json.gz`), and the All_Beauty reviews and product
metadata of [Amazon Reviews 2023](https://amazon-reviews-2023.github.io/), saved as
`gharchive.jsonl`, `amazon_reviews.jsonl` and `amazon_meta.jsonl` in one folder:

```sh
python3 scripts/bench_jsonl.py path/to/folder [--aqr path/to/aqr]   # bench_jsonl.md
```

Development: `cargo test --release` (core), `sh conformance/all.sh` (all implementations),
`sh bindings/php/test.sh` (PHP extension; `phpize` as argument for the installer's build),
`sh scripts/build-packages.sh` (packages in `dist/`). The bindings need Python 3 with
`maturin` in `.venv`, Node.js, the `wasm32-unknown-unknown` target and `wasm-bindgen-cli`
0.2.130. Release process and fuzzing: [RELEASING.md](RELEASING.md).

## Citation

If you use deDUP in research, please cite it using [CITATION.cff](CITATION.cff)
(GitHub shows a "Cite this repository" button).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option. This covers the code, the specification
([SPEC.md](SPEC.md)) and the conformance suite.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in deDUP by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
