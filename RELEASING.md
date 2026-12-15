# Releasing

1. Update the version in `Cargo.toml`, `bindings/*/Cargo.toml`, `playground/Cargo.toml`,
   `bindings/python/pyproject.toml`, `bindings/*/package.json` and `PHP_DEDUP_VERSION` in
   `bindings/php/dedup.c`, then check them:
   `scripts/check-version.sh v0.4.0`.
2. Create and push the tag: `git tag v0.4.0 && git push origin v0.4.0`.
3. The **Release** workflow checks that every manifest carries the tag's version, builds wheels
   (Linux x86_64/aarch64, macOS arm64/x86_64, Windows x64), Node addons for the same platforms
   and the WebAssembly package; on Linux x86_64 and aarch64 (AlmaLinux 8, glibc 2.28) the static
   C library (`libdedup_c-VERSION-ARCH-linux-glibc.tar.gz`) and the PHP extension, NTS, for
   PHP 8.2 to 8.5 (`php_dedup-VERSION_phpX.Y-ARCH-linux-glibc-nts.zip`, the names PIE looks for).
   It attaches them all to a GitHub Release.
4. If the repository variable `PUBLISH` is `true`, it also publishes:

   | registry | package | job |
   |---|---|---|
   | crates.io | `dedup-format` (library name `dedup`) | `publish-crates` |
   | PyPI | `dedup-format` | `publish-pypi` |
   | npm | `dedup-format`, `dedup-format-wasm` | `publish-npm` |

A published version cannot be overwritten on any of the three registries: a fix needs a new version.

## One-time setup

Each registry publishes from its own GitHub environment (Settings → Environments), so a
token is readable only by its job.

- **crates.io:** sign in at crates.io with GitHub, create an API token with the
  `publish-new` and `publish-update` scopes, and save it as the secret
  `CARGO_REGISTRY_TOKEN` in the `crates-io` environment. After the first release,
  the token can be narrowed to `publish-update` for `dedup-format`, or replaced by trusted publishing.
- **PyPI:** on pypi.org, under *Publishing*, add a *pending trusted publisher*: project
  `dedup-format`, owner `adapt-to-it`, repository `dedup`, workflow `release.yml`,
  environment `pypi`. No token to store.
- **npm:** create a granular access token with read and write permission on packages and
  save it as the secret `NPM_TOKEN` in the `npm` environment. After the first release,
  it can be replaced by trusted publishing for both packages.
- Set the repository variable `PUBLISH` to `true` (Settings → Secrets and variables → Actions → Variables).

## Checking before a tag

- `cargo publish --dry-run -p dedup-format`: builds the crate as crates.io will see it.
- `scripts/build-packages.sh`: builds the wheel and both npm tarballs into `dist/` for this machine.

## Fuzzing

The decoder reads untrusted input, so it is fuzzed with [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz)
(libFuzzer, AddressSanitizer, overflow checks). The crate `fuzz/` has its own workspace and needs nightly:

```sh
rustup toolchain install nightly && cargo install cargo-fuzz
cargo run --manifest-path fuzz/Cargo.toml --example seed   # seed corpus: conformance vectors + tests/golden.rs
cargo +nightly fuzz run decode -- -max_total_time=3600 -rss_limit_mb=2048 -timeout=10
```

| target | input | checks |
|---|---|---|
| `decode` | arbitrary bytes | `decode_with_limit` (64 MiB) returns `Ok` or `Err`: no panic, overflow, hang or out-of-memory |
| `decode_block` | block number + arbitrary bytes | the same for `decode_block_with_limit` and `BlockReader::with_limit`, which must agree |
| `roundtrip` | arbitrary values and `EncodeOptions` | `decode(encode(v)) == v` (floats by bits), also with a budget and block by block with an index |
| `lz` | arbitrary bytes, or streams with repetitions | `lz::read_body` (the only `unsafe` code) appends exactly the declared bytes or nothing; `LzEncoder` → `read_body` rebuilds every stream |

A crash is saved in `fuzz/artifacts/<target>/`: reproduce it with `cargo +nightly fuzz run <target> <file>`,
shrink it with `cargo +nightly fuzz tmin <target> <file>`, and keep the shrunk input as a test in `tests/` (as in `tests/limits.rs`).
The targets decode with a budget: without it, inputs of a few bytes that legitimately expand to gigabytes
(SPEC §14) end in timeouts and hide every other finding.
Add `-fork=N -ignore_crashes=1` to use N cores and keep going after a crash. CI (`.github/workflows/fuzz.yml`)
builds the targets and runs each for two minutes on pull requests, ten minutes every Monday.
