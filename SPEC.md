# deDUP — format specification v1

> Name: **deDUP**. Proposed extension: `.ddup`. Magic: `DDUP`.
> Status: **draft**. Sections marked *[DECIDED]* are fixed; those marked *[PROVISIONAL]* are proposals to be validated with the prototype and the benchmarks.

---

## 1. Principles *[DECIDED]*

1. **Start from the data, not from the text.** The format represents its own data model (§2); it is not an encoding of JSON.
2. **Self-contained message.** Everything needed to decode travels in the message: no external dictionary.
3. **Two-level legend.** A global legend for the message, plus an optional Δlegend for each block. A block depends only on the global legend, never on other blocks.
4. **Simple decoder, free encoder.** The specification describes *how to read*. How the encoder finds repetitions (hashing, SIMD, tokenization) is not normative: an encoder that deduplicates nothing still produces a valid message.
5. **Language-independent.** The specification is the contract. Every implementation must pass the conformance suite (§12).
6. **Never heavier than necessary.** If the legend does not pay for itself, the encoder may omit it and write everything in literal form.

---

## 2. Data model

| Type | Description | Status |
|---|---|---|
| `null` | absence of a value | DECIDED |
| `bool` | true/false | DECIDED |
| `int` | signed 64-bit integer | DECIDED |
| `float` | IEEE 754, 32 or 64 bit | DECIDED |
| `string` | valid UTF-8 sequence | DECIDED |
| `bytes` | raw binary | DECIDED |
| `list` | ordered sequence of values | DECIDED |
| `map` | key → value pairs, keys are `string` only | DECIDED |
| `date` | instant, instant with time zone, date, time (SQL style, §6.4) | DECIDED |
| `decimal` | exact decimal: integer mantissa + scale (§6.5) | DECIDED |

Mapping notes for languages:
- `int` beyond ±2⁵³ in JavaScript → `BigInt`.
- `map` preserves the insertion order of keys (needed for shapes, §5.2).

---

## 3. Encoding primitives *[DECIDED]*

- **varint**: unsigned LEB128 integer (7 bits per byte, high bit = "continue"). Values 0–127 take 1 byte, 128–16,383 take 2. All legend indices are varints.
- **zvarint**: signed integer in zigzag encoding (`(n << 1) ^ (n >> 63)`), then varint. Used by `date` and `decimal`.
- **float**: little-endian.
- **Strings**: raw UTF-8 bytes, preceded by the length in bytes.

---

## 4. Message structure *[DECIDED]*

```
┌──────────────────┐
│ HEADER           │
├──────────────────┤
│ GLOBAL LEGEND    │  keys, shapes, values, tokens
├──────────────────┤
│ BLOCK 1          │  Δlegend₁ (optional) + data
│ BLOCK 2          │  Δlegend₂ (optional) + data
│ ...              │
├──────────────────┤
│ BLOCK INDEX      │  optional
├──────────────────┤
│ TRAILER          │  optional, present if there is an index
└──────────────────┘
```

### 4.1 Header *[PROVISIONAL]*

| Field | Size | Content |
|---|---|---|
| magic | 4 bytes | `DDUP` (`0x44 0x44 0x55 0x50`) |
| version | 1 byte | `0x01` for v1; decoders reject versions they do not know. `0x00` was the drafts, no longer readable |
| flags | 1 byte | see below |
| global legend length | varint | bytes of the legend section (of §5, or packed with flag 6); `0` = no legend |

Flag bits:

| Bit | Meaning |
|---|---|
| 0 | level 1: shapes active |
| 1 | level 2: value references active |
| 2 | level 3: tokenized strings active |
| 3 | level 4: block data in columns with entropy coding (§7.1) |
| 4 | block index + trailer present |
| 5 | per-block CRC32C checksum present |
| 6 | the global legend is in packed form (§5.7) |
| 7 | message without legend (§4.2); no other bit may be set |

Bits 0–2 are informative: the decoder accepts the corresponding tags even if the bit is `0`. Legend length `0` = all sections empty, no legend bytes.

### 4.2 Message without legend *[PROVISIONAL]*

With header bit 7 set the message has no legend, no blocks, no index and no trailer:

```
┌──────────────────┐
│ HEADER           │  magic, version, flags = 0x80
├──────────────────┤
│ STREAM           │  original length · mode 0–3 · body
└──────────────────┘
```

The header ends after the flags byte: there is no legend length. One stream follows, in the format of §7.1 (original length · mode `0–3` · body), with an LZ history that starts empty. Its bytes are the root values one after the other, in the encoding of §6, up to the end of the stream. A message with no roots has a stream of length `0`.

In these values every map is a map with the keys in full (tag `D`, §6.7). Nothing refers to a legend, and nothing of level 4 applies: no columns, no deltas, no delimited or derived strings.

A decoder rejects the message if another flag bit is set, if bytes follow the stream, or if a value has tag `5`, `8`, `9` or `A`. The limits of §7.1 on the stream length and on nesting apply.

It is meant for small messages with little repetition, where the legend and the column framing cost more than they save. When to use it is the encoder's choice (§10).

---

## 5. Legend *[DECIDED in structure, PROVISIONAL in bytes]*

The legend contains four sections, always in this order. Each section starts with the number of entries (varint); an empty section is the single byte `0x00`.

### 5.1 Keys
For each entry: `length (varint)` + UTF-8 bytes.

### 5.2 Shapes
A shape is an ordered set of keys shared by several objects.
For each entry: `number of keys (varint)` + `key index (varint)` × N.

### 5.3 Values
Repeated scalar values (typically strings). Each entry is a value encoded as in the body (§6), but only with tags `0`, `1`, `2`, `3`, `4`, `6`, `B`, `C` (no `list`, `map`, shapes, tokenized strings, references).

### 5.4 Tokens
String fragments (stems, prefixes, suffixes) used by tokenized strings (§6.3).
For each entry: `length (varint)` + bytes. A token is not necessarily valid UTF-8 on its own; the reconstructed string must be.

### 5.5 Index space
For each section, indices are unique:

```
0 … G−1        entries of the global legend
G … G+D−1      entries of the Δlegend of the current block
```

A block's Δlegend has the same structure as the global legend and is valid only within that block.

**Frequency order (recommended to the encoder, not normative).** In each section the entries should be sorted by decreasing number of uses. This way the most used fall at the lowest indices:

| Where | Indices with minimum cost |
|---|---|
| value reference, shape (parameter in the tag) | 0–14 → 1 byte in total |
| key, shape entry (varint) | 0–127 → 1 byte |
| token inside a tokenized string (`p = 2 × index`) | 0–63 → 1 byte |

The decoder does not depend on the order.

### 5.6 Repeating the global legend (lossy channels)
A block may contain a full copy of the global legend (block flag, §7). It serves those who join mid-stream or have lost the beginning. It is not used on reliable channels.

### 5.7 Packed legend *[PROVISIONAL]*
A legend (global, copy or Δ) may be in *packed* form; this is signalled by header flag 6 for the global one and block flag 2 for copy and Δ. The length that precedes it counts the packed bytes.

The packed form is made of two streams in the format of §7.1 (original length · mode `0–3` · body), with its own LZ history that starts empty and covers both:

1. **text**: the bytes of all keys (§5.1) and then of all tokens (§5.4), concatenated without separators;
2. **structure**: the legend of §5 without those bytes. What remains are the counts, the length of each key and each token, the shapes and the values.

The decoder reads the structure as a legend of §5 and takes the bytes of each key and each token from the text stream, in order. It rejects unconsumed bytes in the two streams or after them. The encoder chooses the shorter form (not normative); the prototype packs only with level 4.

---

## 6. Value encoding *[PROVISIONAL]*

Every value starts with a **tag byte**: high 4 bits = type, low 4 bits = short parameter. The parameter `0–14` is the direct value; `15` means "a varint follows".

| Type (hex) | Meaning | Low 4 bits |
|---|---|---|
| `0` | constant | `0` null, `1` false, `2` true |
| `1` | int ≥ 0 | value (0–14) or 15 → varint |
| `2` | int < 0 | n, with value = −1 − n |
| `3` | float | `0` = f32 (4 bytes), `1` = f64 (8 bytes), `2` = decimal, `3` = decimal with offset (§6.6) |
| `4` | literal string | length in bytes |
| `5` | tokenized string | number of parts |
| `6` | bytes | length |
| `7` | list | number of elements |
| `8` | free map | number of pairs |
| `9` | object with shape | shape index |
| `A` | value reference | index in the values section |
| `B` | date | subtype (§6.4) |
| `C` | decimal | subtype (§6.5) |
| `D` | map with keys in full | number of pairs; only in a message without legend (§4.2) |
| `E–F` | — | reserved |

### 6.1 Free map (`8`)
For each pair: `key index (varint)` + value. Keys are always in the legend (global or Δ), except in a message without legend (§6.7).

### 6.2 Object with shape (`9`)
Only the values follow, in the order of the shape's keys. No keys in the body.

### 6.3 Tokenized string (`5`)
N parts follow. Each part is a varint `p`:
- `p` even → token with index `p / 2`;
- `p` odd → literal of length `(p − 1) / 2`, followed by those bytes.

This way tokens and literal text are distinguished without escape characters.

Example: `"activity"` with token `T7 = "activ"` → `0x52` (2 parts) · `0x0E` (T7) · `0x07` (literal of 3 bytes) · `ity`.

### 6.4 Date (`B`) — SQL style

| Subtype | SQL equivalent | Followed by |
|---|---|---|
| `0` | `TIMESTAMP` UTC | zvarint: microseconds since 1970-01-01T00:00:00Z |
| `1` | `TIMESTAMP WITH TIME ZONE` | zvarint: UTC microseconds · zvarint: time zone offset in minutes |
| `2` | `DATE` | zvarint: days since 1970-01-01 |
| `3` | `TIME` | varint: microseconds since local midnight |
| `4–15` | — | reserved |

Subtype `1` stores the offset (e.g. `+60`), not the name of the time zone (`Europe/Rome`).

### 6.5 Decimal (`C`) — SQL style `DECIMAL(p, s)`

Value = `mantissa × 10^(−scale)`.

| Subtype | Followed by |
|---|---|
| `0` | zvarint: mantissa (within 64 bits) · varint: scale |
| `1` | varint: length N · N bytes: mantissa in big-endian two's complement · varint: scale |
| `2–15` | reserved |

Example: `123.45` → `0xC0` · zvarint(12345) · `0x02`.

---

### 6.6 Decimal float (tags `32`, `33`)

Payload: `zvarint(m)` followed by a scale byte `s`. The value is the float64 `m / 10^s`, computed as an IEEE division of `m` by `10^s`, both exact in float64. Constraints: `|m| ≤ 2^53` and `s ≤ 22`; outside these limits the decoder rejects the value. With these constraints the division is correctly rounded, so the result coincides with reading the decimal `m·10^-s`.

The encoder uses the shortest decimal representation that reads back exactly to the float (same bits) and chooses it only if it is shorter than the binary form (`30` or `31`). `-0.0`, NaN and infinities remain binary. A decoder must never produce a value different from `m / 10^s`.

**Decimal with offset (tag `33`).** Payload: `zvarint(m)`, the scale byte `s`, then `zvarint(k)`. With `g = m / 10^s` as for `32`, under the same constraints, the value is the float64 whose 64-bit pattern is the pattern of `g` plus `k`, modulo 2^64. The decoder rejects a result that is not finite. It serves floats that arithmetic left a few representable values away from a short decimal: `0.1 + 0.2` is `33` · zvarint(3) · `0x01` · zvarint(1), 4 bytes instead of 9.

The encoder (not normative) takes the smallest scale whose decimal is at most 63 patterns away from the float, so that `k` fits in one byte, and uses `33` only if it is shorter than the binary form; an exact decimal stays `32`.

### 6.7 Map with keys in full (`D`)

For each pair: `key length in bytes (varint)` + the UTF-8 bytes of the key + value. It is valid only in a message without legend (§4.2), where it replaces tags `8` and `9`; in any other message a decoder rejects it.

---

## 7. Blocks *[PROVISIONAL]*

The content of the message is a **sequence of root values**. A block contains only whole root values.

| Field | Content |
|---|---|
| block flags | 1 byte: bit 0 = contains a copy of the global legend; bit 1 = contains a Δlegend; bit 2 = copy and Δlegend are packed (§5.7) |
| [global legend copy] | if bit 0 |
| [Δlegend length + Δlegend] | if bit 1 |
| number of root values | varint |
| data length | varint, in bytes |
| data | the encoded root values |
| [CRC32C] | 4 bytes, if header flag bit 5 is set |

- Blocks follow one another until the end of the message, or until the index offset if flag 4 is set.
- The global legend copy and the Δlegend are preceded by their length in bytes (varint) and have the structure of §5, or the packed one of §5.7 if bit 2 is set.
- The CRC32C (little-endian) covers all the bytes of the block from the block flags to the last data byte.

A single very large root value (for example a huge `list`) should be split by the encoder into several root values: this is a choice of the application, not of the format.

### 7.1 Level 4: columns and entropy *[PROVISIONAL]*

With header bit 3 set, the **data** field of every block is in *packed* form; "data length" and CRC refer to the packed bytes. Unpacking yields exactly the data bytes of §6, which are decoded as usual. Header, index and trailer do not change; the legend can use the same streams (§5.7).

**Columns.** The data bytes are split into streams by walking the grammar of §6:
- stream `0` receives everything that is not inside a field of an object with shape;
- for an object with shape `s` (tag `9`), the bytes of the value of field `i` go into stream `c(s, i)`, including nested values; the tag `9` itself stays in the current stream;
- a nested object with shape sends its fields to its own columns;
- `c(s, i)` takes the values `1, 2, 3…` in the order in which the pair `(s, i)` first appears in the walk.

**Tuples.** A list (tag `7`) that is itself an element of a list and has from 2 to 8 elements sends each element to its own stream: with `S` the current stream, the tag of the list stays in `S` and the bytes of element `i` (from `0`), including nested values, go into stream `t(S, i)`. `t(S, i)` takes the next free number when the pair `(S, i)` first appears, like the columns. The other lists keep their elements in the current stream: those with 1 element or more than 8, and those that are a root, the value of a map pair or a field of an object with shape. This separates the coordinates of a list of points, which have different ranges.

Every byte (tag, varint, payload) goes into the current stream at the moment it is read, except for numbers and strings, which follow the rules below. Whoever unpacks walks the same grammar reading from the current stream, so the columns need no separators. To know the number of fields of a shape the legend is needed (global + the block's Δ).

**Numbers: delta and byte planes.** During the walk, in any stream `S`:
- an **int** (tag `1x`/`2x`) whose value `v` fits in an i64 is written to `S` as the marker `D0`, followed by `zvarint(v − prev_int[S])` (modular i64 subtraction); then `prev_int[S] = v`. Ints outside the i64 range keep their original bytes.
- a **UTC instant date** (tag `B0`) is written as the marker `D1`, followed by `zvarint(µs − prev_date[S])` (modular); then `prev_date[S] = µs`.
- `prev_int[S]` and `prev_date[S]` start at `0` in every block.
- a **decimal float** (tag `32`): tag and scale stay in `S`; the mantissa `m` is written as `zvarint(m − prev_dec[S])` (modular), then `prev_dec[S] = m`; `prev_dec[S]` starts at `0` in every block.
- a **decimal float with offset** (tag `33`) follows the same rule and shares `prev_dec[S]`: tag and scale stay in `S`, the mantissa goes as a delta. All the bytes of its `zvarint(k)` go into the *offset* stream `o(S)`.
- the bytes of the **delta varint** after `D0`/`D1`, of the **delta mantissa** of a decimal float and of the **payload of a float** (tag `30`/`31`) do not go into `S`: the byte at position `k` (from `0`) goes into the *plane* stream `p(S, k)`. The marker or the tag stay in `S`.
- plane streams receive the next free number at their first appearance, like the columns. So does `o(S)`, at the first `33` of `S`, after the planes of that value's mantissa.

Whoever unpacks, having read `D0`/`D1` in `S`, reads the varint from the planes of `S`, reconstructs the value and rewrites the encoding of §6 in minimal form (direct parameter up to 14). For this reason, with level 4, the encoder must use the minimal encoding for ints and `B0` dates. The markers `D0` and `D1` exist only in packed streams: in the data of §6 the type `D` remains reserved.

**Strings: delimited and derived.** In the packed data of a block a literal string (tag `4x`) has neither tag nor length. A *value* is every value of the grammar of §6 (roots, list elements, values of map pairs, fields of objects): parameters and the key indices of a free map are not values. A value *starts* in the stream that receives its first byte: for a list, a free map or an object that is the stream of its tag, whatever streams its children use. For every stream `S`, `str[S]` says whether the last value started in `S` was a literal string; it is false at the start of every block.

- **Delimited string.** If `str[S]` is false, the marker `D2` goes into `S`; then the bytes of the string and the terminator `FF`. If `str[S]` is true there is no marker: bytes and terminator only.
- **Derived string.** The marker `FD` goes into `S`, whatever `str[S]`; the *source index* `i`, one byte, goes into the stream `d(S)`; then, in `S`, the bytes before the source, `FF`, the bytes after the source, `FF`. The string is `prefix ‖ recent[i] ‖ suffix` (see below); prefix and suffix may be empty.
- **Any other value** started in `S` while `str[S]` is true is preceded, in `S`, by the escape `FE`. A string marker (`D2`, `FD`) right after the escape is rejected.
- After a literal string, delimited or derived, `str[S]` is true; after any other value it is false.

A string is valid UTF-8 and so contains none of the bytes `F8`–`FF`: terminator, escape and `FD` cannot be mistaken for its content. After a string the byte `D2` is content, the first byte of the next string, not a marker. Whoever unpacks takes the bytes up to the next `FF`; a string that is not valid UTF-8, delimited or rebuilt from a derived one, is rejected, and so is a stream that ends before the terminator.

Bytes (`6x`), tokenized strings (`5x`) and value references (`Ax`) are other values and keep their encoding. `d(S)` receives the next free number at the first derived string of `S`, like the planes. A tag `4x` in the packed data of a block is rejected. The packed legend (§5.7) is not walked: its strings keep tag and length.

**Recent values.** `recent` is the list of the last 8 recent values of the walk of the block, `recent[0]` being the latest; it is empty at the start of every block and is shared by all the streams. It is updated after each value, in walk order:

- a literal string of 4 to 255 bytes becomes `recent[0]`, whether delimited or derived; for a derived string the length is that of the whole rebuilt text, and the string reads `recent` before entering it;
- an int (tag `1x`/`2x`, whether written with `D0` or with its original bytes) whose decimal text is at least 4 bytes long becomes `recent[0]` as that text: its digits, preceded by `-` if negative;
- no other value enters the list.

A derived string whose index names a value that is not in the list is rejected.

*Example.* The list `["name-1", "http://x/name-1/", 123456, "123456"]` as the only root. Stream `0` receives:

```
74                         list of 4
D2 "name-1" FF             delimited, with marker: the previous value is the list
FD "http://x/" FF "/" FF   derived from recent[0] = "name-1": prefix, suffix
FE D0                      escape, then the int marker; its delta goes to the planes
FD FF FF                   derived from recent[0] = "123456": empty prefix and suffix
```

`d(0)` is stream `1` and receives the two source indices `00 00`; the three delta planes of the int are streams `2`–`4`.

When to write a string as derived is the encoder's choice (not normative). The reference encoder searches the strings of at least 4 bytes and takes the longest recent value they contain, the most recent among equals, at its first occurrence. A stream uses the result for the first 4 strings it searches and then only while at least half of the strings searched so far contained a recent value; it stops searching when fewer than 1 in 8 did, out of at least 32.

Whoever unpacks rewrites every string as a tag `4x` in minimal form (direct length up to 14): with level 4 the encoder must use the minimal encoding for the length of literal strings, as for ints. The markers `D2`, `FD`, `FE` and the terminator exist only in packed streams: in the data of §6 the types `D` and `F` remain reserved.

**Encoder choices with level 4 (not normative).** With level 4 the encoder uses neither value references nor tokens: the columns and the LZ with shared history find the same repetitions, and references would break them up. The format does not change: a decoder also accepts messages with references and tokens together with level 4.

**Decoder limits.** A decoder rejects a block in which the sum of the original lengths of the streams exceeds 2²⁸ bytes, and nesting beyond 512 levels (`list`, `map`, objects with shape). It also rejects a mode-3 sub-stream (literals, lengths, codes) longer than the stream that contains it. Nesting counts from the roots, at depth 0: a value at depth greater than 512 is rejected with or without level 4, and a conforming encoder refuses to write one. A conforming encoder splits at root boundaries the blocks that would exceed the limit; a single root beyond the limit cannot be encoded at level 4. A derived string yields at most 255 bytes more than it takes from the streams, because a recent value is at most 255 bytes long.

**Packed format.**

| Field | Content |
|---|---|
| header | varint `L·2 + u`: `L` = logical streams of §7.1 (stream `0`, columns, tuple streams, planes, offset and source-index streams), `u` = 1 if some are merged |
| merge map | only if `u = 1`: `⌈L/8⌉` bytes, bit `i` (bit `i mod 8` of byte `i div 8`) = 1 if logical stream `i` is merged; at least one bit set, bits beyond `L` are 0 |
| for each physical stream | original length (varint) · mode (1 byte) · body |

Without merging, the physical streams are the logical streams, in the same order. With merging, the physical streams are the non-merged logical ones, in their order, followed by a single *common* stream: all the bytes of the merged streams go into the common one, in the order in which the walk writes them (hence interleaved). Whoever unpacks reads each merged stream from the common one, in the same order. The encoder merges small streams, where the Huffman table and the header weigh more than the data (not normative).

| Mode | Body |
|---|---|
| `0` raw | the bytes as they are |
| `1` Huffman | length table (see *Huffman table*) · length in bytes of the bit stream (varint) · bits |
| `2` constant | 1 byte, repeated for the original length |
| `3` LZ | number of sequences (varint) · 4 sub-streams in the format of this table, modes `0–2` only: *literals*, *L codes*, *M codes*, *C codes* · extra bits (see *LZ mode*) |

**LZ mode.** The stream is a series of sequences `(L, M, C)`: copy the next `L` bytes from the *literals* sub-stream, then copy `M + 4` bytes starting `D` bytes before the current position (copies may overlap, as in LZ77). After the last sequence the remaining literals are copied.

*Codes with extra bits.* Each value `v` among `L`, `M`, `C` is written as a *code* byte in its own sub-stream plus some *extra bits*: `v < 16` → code `v`, no extra bits; otherwise, with `n` = position of the highest bit of `v` (`n ≥ 4`) and `t` = the bit below it, code `16 + 2·(n − 4) + t` and extra bits = the low `n − 1` bits of `v`. The extra bits of all the sequences are in a single bit sub-stream, in the order of the sequences and, for each sequence, `L`, `M`, `C`; each value starting from the least significant bit, bytes filled starting from the least significant bit. Codes beyond `16 + 2·59 + 1 = 135` are invalid.

Body of mode `3`: number of sequences (varint) · sub-streams *literals*, *L codes*, *M codes*, *C codes* (each with original length, mode `0–2` and body) · length in bytes of the extra bits (varint) · extra bits. The decoder rejects unconsumed extra bits, except for the padding of the last byte, which must be zero.

*Shared history.* The current position is counted over the concatenation of the original bytes of all the streams of the block already decoded (in id order, whatever their mode) followed by the stream in progress: `D` can reach back into the previous streams. The sub-streams of the LZ mode are not part of the history.

*Repeated distances.* Every stream in LZ mode starts with `rep = [1, 4, 8]`. The code `C` is: `0`, `1`, `2` → `D = rep[C]`, and that value moves to the front of `rep`; `C ≥ 3` → `D = C − 2`, inserted at the front of `rep` (the last one drops out).

The decoder rejects a distance beyond the history bytes already produced, sub-streams not fully consumed and a total different from the original length. How to find matches is a choice of the encoder (not normative): the reference encoder parses greedily by default and, with the *optimal* option, chooses the sequences by their estimated cost in bits, a slower search that the decoder does not see.

**Huffman table.** It starts with a varint `n`:

| `n` | Table |
|---|---|
| `1–256` | *pairs*: `n` pairs *(symbol, code length 1–12)*, 2 bytes each, distinct symbols |
| `0` | *range*: `lo`, `hi` (1 byte each, `lo ≤ hi`), then `⌈(hi − lo + 1)/2⌉` bytes with one nibble for each symbol from `lo` to `hi`: code length `1–12`, `0` = symbol absent. Symbol `lo + i` is in byte `i div 2`, low nibble if `i` is even |

In the range form `lo` and `hi` have non-zero length, nibbles `13–15` are invalid and the padding nibble of the last byte is `0`. The two forms describe the same code; the encoder chooses the shorter (not normative). In both, the decoder rejects lengths that violate the Kraft inequality.

**Canonical Huffman.** Codes are assigned by sorting the symbols by increasing (length, byte value), starting from code `0`, as in deflate. Bits are written from the most significant, the last byte padded with zeros. Maximum code length is 12 bits. A stream with a single symbol uses mode `2`.

The encoder chooses the mode for each stream (normally the shortest). The decoder accepts all four.

---

## 8. Block index and trailer *[PROVISIONAL]*

**Index:** number of blocks (varint), then for each block `offset from the start of the message (varint)` + `number of root values (varint)`.

**Trailer:** 8 fixed bytes at the end of the message = offset of the index (u64 little-endian). A reader that wants random access reads the last 8 bytes, then the index, then the global legend, then jumps to the block.

---

## 9. Example

Data:
```
[ {id: 1, name: "Mario", state: "active"},
  {id: 2, name: "Luca",  state: "active"} ]
```

Global legend:
- keys: `#0 "id"`, `#1 "name"`, `#2 "state"` → 15 bytes
- shapes: `F0 = {#0, #1, #2}` → 5 bytes
- values: `V0 "active"` → 8 bytes
- tokens: none → 1 byte

Body:
```
0x72              list of 2
  0x90            object, shape F0
    0x11          id = 1
    0x45 "Mario"  string of 5
    0xA0          reference V0
  0x90
    0x12
    0x44 "Luca"
    0xA0
```
Body = 18 bytes. Total with header and block ≈ 57 bytes, against 82 for compact JSON. The advantage grows with the number of records, because the legend is paid for only once.

---

## 10. Convenience rule (encoder, not normative)

An entry goes into the legend only if:

```
occurrences × (literal_cost − reference_cost) > legend_entry_cost
```

An entry goes into the global legend if it is used in several blocks, otherwise into the block's Δlegend.

**Message without legend (§4.2).** The reference encoder writes it when level 4 is requested with a single block, no index and no CRC, and all of these hold:

- the body, before entropy coding, is at most 8000 bytes;
- no sequence of keys occurs in more than 2 maps (empty maps aside);
- ints and floats together are at most 16.

It writes the body once and stops at the first limit passed, then falls back to the normal form. The limits come from messages of 1 to 512 records and subtrees cut from the 14 documents of the benchmark corpus: within them the form is on average 4% smaller than level 4 (at worst 0.6% larger on a group of that corpus) and faster to write and to read; beyond them, repeated shapes and numbers are served better by the columns of level 4.

---

## 11. Hardware acceleration (encoder, not normative)

Guaranteed baseline: **SSE2** (x86-64) and **NEON** (ARMv8).
- Fragment hashing: `CRC32C` (SSE4.2 / ARMv8 CRC) or 64×64 multiplication.
- Counting tables: Swiss Table sized for L1/L2.
- Comparing and extending matches: `PCMPEQB`+`PMOVMSKB` / `CMEQ`+`SHRN`, then `TZCNT` / `RBIT`+`CLZ`.
- Optional, chosen at runtime: AVX2, AVX-512 (`VPCONFLICT`), SVE2 (`MATCH`, `HISTCNT`).

---

## 12. Conformance

- **Vectors:** in `conformance/` (format and rules in `conformance/README.md`), generated by the Rust core with `cargo run --release --example conformance`. `conformance/all.sh` runs them on Rust, Python, Node, WebAssembly and C.
- **Decoder:** a suite of reference files `bytes → expected data`, including the messages to reject. Today the messages to reject are truncations and altered bytes; targeted cases for reserved bits, indices outside the legend, invalid UTF-8 and wrong CRC are still missing.
- **Encoder:** verified by round-trip, `data → bytes → data` identical. For another implementation the bytes produced are not binding: the encoder is free to optimize. The reference bindings nevertheless check for identical bytes where the values can be represented without loss.
- **Canonical encoding:** deferred to a future version of the format.

---

## 13. Deferred decisions

| Topic | Destination | Note |
|---|---|---|
| Canonical encoding | v1 | requires standardizing the whole encoder algorithm |
| Token selection algorithm | encoder, not normative | prototype: natural boundaries + common prefix between sorted strings; learned BPE as a future option |
| Level 4: per-column dictionary of repeated strings | future version | measured on the corpus: smaller on few documents, larger on others; needs a per-column choice by the encoder |
| Level 4: literals coded by context | future version | estimated gain of a few percent on string-heavy documents; four Huffman tables per stream and a slower decoder |

---

## 14. Security considerations (not normative)

A message can describe far more data than it takes. Level 4 is the obvious case: a stream in mode 2 repeats one byte up to its declared length, and a mode-3 match copies up to the whole stream, so about a dozen bytes can declare a stream of 2²⁸ null tags. Value references (tag `A`, §6) and tokens (§6.3) amplify without any compression: a long string in the legend, referenced from every record, is copied once per reference. The limits of §7.1 bound the data of one block, not of a message, and not the memory of the values built from it, which in a typical implementation is tens of bytes per value.

A decoder that reads untrusted input should therefore bound the memory it allocates for a message, and check the bound before allocating: when it reads a declared length or count, not after building the values. The reference implementation offers `decode_with_limit`, `decode_block_with_limit` and `BlockReader::with_limit`, which fail with `Error::Limit` once the estimate of the decoded data passes the budget given; `decode` has no budget. The reference decoder is fuzzed with cargo-fuzz (`fuzz/`, described in `RELEASING.md`).
