# Changelog

## 0.4.0 (2026-12-15)

### Behaviour changes
- **`encode` refuses nesting the decoder rejects.** A value inside more than 512 containers
  (depth > 512, roots at depth 0) used to be written into a message that no decoder would read
  back. Now nothing is written and every API reports it:
  - Rust: `dedup::encode` returns `Result<Vec<u8>, Error>`, with the new `Error::Depth`
    (an incompatible change of the signature and of the `Error` enum, hence 0.4.0 and not 0.3.1);
  - C: the new code `DD_ERR_DEPTH` (-8), returned by the writer at the event that would open or
    place the value too deep, the writer unchanged;
  - Python `ValueError`, Node and WebAssembly `Error`, PHP `RuntimeException`, all with the
    message `nesting deeper than 512 levels`.
  Python, Node and WebAssembly check the depth while converting the value, so an input nested
  100 000 levels deep is refused instead of overflowing the native stack.

### Added
- PHP extension (`bindings/php`): `dedup_encode` and `dedup_decode`, built with
  `phpize && ./configure && make` or installed from the prebuilt Linux modules of the Release.
  Timestamps map to `DateTimeInterface` both ways; days, times of day and decimals are read as
  `DateTimeImmutable`, `int` microseconds and exact strings.
- C binding: `dd_encode_json`, a JSON document to a message in one call, and `DD_ERR_JSON`.

### Performance
- C binding: the reader walks the decoded values instead of flattening them into events with a
  copy of every string (reading the corpus 106.8 -> 64.3 ms); the writer and `dd_encode_json`
  share one allocation per distinct key. Output bytes unchanged.
