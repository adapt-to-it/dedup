# Rilascio

1. Aggiorna la versione in `Cargo.toml`, `bindings/*/Cargo.toml`, `bindings/python/pyproject.toml`
   e `bindings/*/package.json`.
2. Crea e invia il tag: `git tag v0.1.0 && git push origin v0.1.0`.
3. Il workflow **Release** costruisce wheel (Linux x86_64/aarch64, macOS arm64/x86_64, Windows x64),
   addon Node per le stesse piattaforme e il pacchetto WebAssembly, e li allega a una GitHub Release.

## Pubblicazione su PyPI e npm (facoltativa)

Parte solo se la variabile di repository `PUBLISH` vale `true`.

- **PyPI:** su pypi.org aggiungi un *trusted publisher* per `adapt-to-it/dedup`, workflow `release.yml`,
  environment `pypi`. Nessun token da salvare.
- **npm:** crea un token di automazione su npmjs.com e salvalo come secret `NPM_TOKEN`
  nell'environment `npm` del repository.
