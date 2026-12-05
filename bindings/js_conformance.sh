#!/bin/sh
# Verifica i binding Node e WebAssembly sugli stessi vettori di conformità.
set -e
cd "$(dirname "$0")/.."
node bindings/node/build.mjs > /dev/null
node bindings/wasm/build.mjs > /dev/null
node bindings/js_conformance.mjs bindings/node/index.js conformance/vectors.json
node bindings/js_conformance.mjs bindings/wasm/pkg/node/dedup_wasm.js conformance/vectors.json
