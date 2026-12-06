# Releasing

1. Update the version in `Cargo.toml`, `bindings/*/Cargo.toml`, `playground/Cargo.toml`,
   `bindings/python/pyproject.toml` and `bindings/*/package.json`, then check them:
   `scripts/check-version.sh v0.1.0`.
2. Create and push the tag: `git tag v0.1.0 && git push origin v0.1.0`.
3. The **Release** workflow checks that every manifest carries the tag's version, builds wheels
   (Linux x86_64/aarch64, macOS arm64/x86_64, Windows x64), Node addons for the same platforms
   and the WebAssembly package, and attaches them to a GitHub Release.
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
