# Releasing

1. Update the version in `Cargo.toml`, `bindings/*/Cargo.toml`, `bindings/python/pyproject.toml`
   and `bindings/*/package.json`.
2. Create and push the tag: `git tag v0.1.0 && git push origin v0.1.0`.
3. The **Release** workflow builds wheels (Linux x86_64/aarch64, macOS arm64/x86_64, Windows x64),
   Node addons for the same platforms and the WebAssembly package, and attaches them to a GitHub Release.

## Publishing to PyPI and npm (optional)

Runs only if the repository variable `PUBLISH` is `true`.

- **PyPI:** on pypi.org add a *trusted publisher* for `adapt-to-it/dedup`, workflow `release.yml`,
  environment `pypi`. No token to store.
- **npm:** create an automation token on npmjs.com and save it as the secret `NPM_TOKEN`
  in the repository's `npm` environment.
