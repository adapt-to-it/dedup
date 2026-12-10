# deDUP: taking the repetition out of JSON, inside the message

*Draft. Numbers are from the [benchmark](../bench_corpus.md) on the 14 documents of the
[simdjson-data](https://github.com/simdjson/simdjson-data) corpus (18.9 MB), unless stated otherwise.*

Most JSON that travels over a network is an array of similar objects: API responses, event
streams, exports. In that kind of data the same keys appear in every record, every element of an
array has the same layout, and a handful of values (statuses, countries, enum strings) repeat
thousands of times.

There are two usual ways to deal with that:

- **A binary encoding** such as MessagePack or CBOR removes the syntax, but keeps all the
  repetition. On the corpus MessagePack is 85.9% of compact JSON.
- **A byte compressor** such as gzip, zstd or Brotli finds the repetition, but it sees bytes, not
  structure. You pay a second pass on both ends, and the strongest settings are slow: Brotli at
  quality 11 takes about 20 seconds to compress the corpus.

deDUP is a binary format that removes the repetition at the level of the data model. Each message
carries its own legend of keys, object layouts and repeated values, so nothing has to be shared in
advance: no schema, no dictionary. An optional level then stores the values in typed columns and
compresses each one. The result is about as small as JSON+Brotli-11 (22.1% against 21.8% of the
JSON), encodes about 125 times faster, and decodes faster than parsing the JSON itself.

You can [try it in the browser](https://adapt-to-it.github.io/dedup/) on your own JSON.
This article explains how it works and where it does not win.

## 1. A legend that travels with the message

A deDUP message has a **legend** with four sections, and a **body** that refers to it by small
integer indices:

| section | holds | used for |
|---|---|---|
| keys | every distinct map key | maps refer to keys by index |
| shapes | ordered sets of keys | an object with a known layout is written as *shape + values* |
| values | scalars that repeat | a repeated value is written as a reference |
| tokens | frequent substrings | strings are written as tokens plus literal fragments |

Take the example from the [specification](../SPEC.md#9-example):

```json
[{"id":1,"name":"Mario","state":"active"},{"id":2,"name":"Luca","state":"active"}]
```

The legend holds the keys `id`, `name`, `state`, one shape `{id, name, state}` and one value,
`"active"`. Each object in the body is then one byte for "object of shape 0", followed by its
values only: `1`, `"Mario"`, a one-byte reference to `"active"`. The whole message is 57 bytes,
against 82 for the compact JSON. The legend is paid once, so the gain grows with the number of
records.

An entry goes into the legend only when it pays for itself: its occurrences times the bytes saved
per occurrence must exceed the cost of the entry. An encoder that finds nothing to deduplicate
still writes a valid message.

How much each section is worth, on the whole corpus (size relative to compact JSON; per document
in [bench_ablation.md](../bench_ablation.md)):

| encoding | size |
|---|--:|
| MessagePack (for reference) | 85.9% |
| deDUP, keys in the legend only | 72.4% |
| + shapes | 70.9% |
| + repeated values | 58.1% |
| + tokens (level 3) | 51.3% |
| keys and shapes + typed columns and entropy coding (level 4) | 22.1% |

Shapes save little on their own once keys are already indices: they mostly save the per-object
key list. Repeated values and tokens are where the legend earns its keep, and they vary a lot by
document: on `gsoc-2018` value references take the message from 92.9% to 36.4%, on `numbers`
nothing changes, because there is nothing but distinct floats.

Level 3 is already a usable format: no compression pass, every value directly readable. But half
of the JSON is still there, and the next level is where most of the bytes go. Level 4 does not
stack on level 3: it keeps keys and shapes and drops value references and tokens, because the
matching inside the columns finds the same repetitions, and references would break them up.

## 2. Level 4: columns

After the legend, what is left is mostly values: ids, timestamps, prices, names, URLs. In a
record-oriented body they are interleaved: an id, a name, a date, the next id, the next name.
Each kind of value has its own statistics, and interleaving them hides that.

Level 4 splits the body into **streams**, by walking the same grammar that a decoder walks:

- **Columns.** For an object with shape `s`, the bytes of field `i` go into a stream of their own,
  `c(s, i)`. All the `price` fields of a list of products end up next to each other, and so do all
  the `name` fields. Nested objects with a shape send their fields to their own columns.
- **Tuples.** A short list (2 to 8 elements) inside a list sends each position to its own stream.
  That is the typical list of coordinates: the x values and the y values have different ranges and
  are compressed apart.
- **Numbers.** An integer is written as the difference from the previous integer in the same
  stream, and the bytes of that difference are split into *byte planes*: all the low bytes
  together, then all the next bytes. Sequential ids and timestamps become runs of small, similar
  bytes. Dates (as microseconds) and decimal mantissas get the same treatment; float payloads are
  split into planes too.
- **Strings.** Strings lose their length prefix and are delimited by a byte that cannot occur in
  UTF-8. A string that contains one of the last few values seen (a URL built from a user name, an
  id repeated as text) is written as a reference to that value plus the text before and after it.

The decoder needs no separators between columns: it walks the grammar and knows, at each step,
which stream the next byte comes from. To know how many fields an object has it reads the shape
from the legend.

Each stream is then compressed on its own with an LZ77-style match finder and canonical Huffman
codes, and falls back to its plain bytes when that is smaller. The legend itself is packed into
two compressed streams.

## 3. Why not the legend followed by zstd?

The obvious objection: build the same legend and run zstd over the result. Level 4 uses keys and
shapes, so the fair input is a message with keys and shapes only. On the whole corpus (encode
times include the deDUP encoding; per document in [bench_ablation.md](../bench_ablation.md)):

| pipeline | size | encode |
|---|--:|--:|
| keys and shapes + zstd-3 | 28.2% | 60.9 ms |
| keys and shapes + zstd-19 | 23.9% | 3601 ms |
| level 3 + zstd-19 | 26.3% | 3073 ms |
| **level 4** | **22.1%** | **170.3 ms** |

Level 4 is smaller than the same legend followed by zstd at level 19, in about a twentieth of the
time. zstd at level 3 is faster, but 6 points larger. Value references and tokens even hurt a byte
compressor: level 3 followed by zstd-19 is larger than keys and shapes followed by zstd-19. A byte
compressor sees an interleaved stream; level 4 compresses each column with its own statistics, which is the same reason columnar formats such as Parquet compress well. The
difference is that deDUP keeps arbitrary nesting and a single self-contained message.

## 4. Results

![Size relative to compact JSON per document](charts/size.svg)

Over the whole corpus (sum of the 14 documents; Apple M1 Pro, Rust release build, median of 5
runs, decode time includes building the in-memory tree):

| format | size | encode | decode |
|---|--:|--:|--:|
| JSON | 100.0% | 22.5 ms | 70.5 ms |
| MessagePack | 85.9% | 10.0 ms | 55.7 ms |
| JSON+gzip-6 | 32.2% | 455.4 ms | 139.1 ms |
| JSON+zstd-3 | 28.7% | 89.7 ms | 91.1 ms |
| JSON+zstd-19 | 23.4% | 6456 ms | 94.6 ms |
| JSON+Brotli-11 | 21.8% | 21298 ms | 133.2 ms |
| **deDUP L4** | **22.1%** | **170.6 ms** | **51.2 ms** |
| OpenZL 0.3.0, trained per document | 25.8% | 232.2 ms | 78.5 ms |

![Encode and decode time per document](charts/time.svg)

In short:

- deDUP L4 is smaller than JSON+gzip and JSON+zstd-3 on all 14 documents, and decodes faster than
  both pipelines on all 14.
- Against the strongest settings it is about even in size: smaller than JSON+zstd-19 on 7 of the
  14 documents and in aggregate, smaller than JSON+Brotli-11 on 4 of 14 and 0.3 points larger in
  aggregate. It encodes 38 to 125 times faster than those two.
- It decodes about 1.4 times faster than parsing the uncompressed JSON, and about 2.6 times faster
  than JSON+Brotli-11.

It wins clearly on documents with structure and numbers: `canada` and `mesh` (lists of
coordinates, where tuples and byte planes help), `numbers`, and `apache_builds` (repeated
records). Where Brotli-11 wins, it is by up to 3 points, on text-heavy documents such as
`twitter`, `github_events` and `semanticscholar-corpus`.

[OpenZL](https://github.com/meta/openzl), Meta's format-aware compression framework, is the
closest idea. Version 0.3.0 has no JSON parser, so JSON goes through its generic graph; the row
above is trained on each document itself, with the training time (seconds to minutes) left out.
deDUP L4 is smaller on 11 of the 14 documents; OpenZL wins on `citm_catalog`, `github_events`
and `instruments`. Details in [bench_openzl.md](../bench_openzl.md).

### Large JSON Lines files

The corpus documents are 0.1–6 MB. Logs and dataset dumps are larger and come as JSON Lines, one
record per line. Three files of 200–310 MB: one hour of [GH Archive](https://www.gharchive.org/)
and the *All Beauty* reviews and product metadata of
[Amazon Reviews 2023](https://amazon-reviews-2023.github.io/). Size as % of the compact text,
encode time in seconds, single thread:

| dataset | deDUP L4 | deDUP max | zstd-19 long | brotli-11 | xz -9e | Aqueous -9 |
|---|--:|--:|--:|--:|--:|--:|
| GH Archive (300 MB) | 5.83% (1.6) | **5.18%** (51) | 5.60% (79) | 5.92% (285) | 5.37% (112) | 6.56% (51) |
| Amazon reviews (312 MB) | 20.49% (4.4) | 17.73% (125) | 20.24% (155) | 19.60% (515) | 18.62% (207) | **17.52%** (41) |
| Amazon products (204 MB) | 13.16% (2.8) | 11.54% (72) | 12.15% (80) | 12.20% (295) | **11.14%** (103) | 11.56% (36) |

![Size and encode time on three large JSON Lines files](charts/jsonl.svg)

*deDUP max* is level 4 with optimal LZ parsing: the encoder searches harder for the cheapest
sequence of literals and matches, and keeps the greedy parse of a stream when that is smaller; the
format and the decoder stay the same (0.4–0.7 s per file).
It is the smallest on GH Archive, where records share structure and identifiers. On the two Amazon
files, where most of the bytes are free text, it is within half a point of the smallest
([Aqueous](https://github.com/lifthrasiir/aqueous) `-9` on the reviews, xz on the products).
Level 4 alone writes about 25 to 30 times faster and stays within 3 points. Full table, with zstd-3, zstd-19 and the Aqueous default, in
[bench_jsonl.md](../bench_jsonl.md).

## 5. Where it does not win

- **Small messages.** A message with one small record has nothing to deduplicate. Encoding each
  record of the corpus as its own message, deDUP L4 averages 58.7% of the JSON, against 43.1% for
  Brotli-11 and 29.3% for zstd-19 with a dictionary trained in advance on similar records. Under
  about 500 bytes per record it is not even smaller than MessagePack. deDUP pays off when a message
  carries many records; for single tiny messages, a shared dictionary is the better tool.
- **Tiny documents at level 4.** The two-record example above is 57 bytes at level 3 and 66 at
  level 4: the column machinery has a fixed cost. For small messages with little repetition the
  encoder already switches to a form without legend (SPEC §4.2), but on documents of a few dozen
  bytes level 3 is the better choice.
- **Encoding speed.** zstd at level 3 encodes about twice as fast. deDUP spends that time finding
  repetitions.
- **Maturity.** The structure of the format is settled; some byte-level details are still marked
  provisional in the specification, and canonical encoding (one byte sequence per value) is not
  defined yet.

## 6. Try it

- **In the browser:** [adapt-to-it.github.io/dedup](https://adapt-to-it.github.io/dedup/). Paste
  JSON, or load a document of the corpus, and compare sizes and times. It runs locally in
  WebAssembly.
- **Rust:** `cargo add dedup-format`
- **Python:** `pip install dedup-format`
- **Node.js:** `npm install dedup-format` (native addon) or `dedup-format-wasm` (WebAssembly,
  browsers and Node)
- **C:** in [bindings/c](../bindings/c).

The [specification](../SPEC.md) describes how to read a message; how an encoder finds
repetitions is up to the implementation. It comes with a [conformance suite](../conformance/README.md) shared by all the implementations, and the code and the
specification are under MIT OR Apache-2.0. Feedback on the format, especially from people who
work on compression, is welcome in the [issues](https://github.com/adapt-to-it/dedup/issues).
