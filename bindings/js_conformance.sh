#!/bin/sh
# Check the Node and WebAssembly bindings against the same conformance vectors.
set -e
cd "$(dirname "$0")/.."
node bindings/node/build.mjs > /dev/null
node bindings/wasm/build.mjs > /dev/null
node bindings/js_conformance.mjs bindings/node/index.js conformance/vectors.json
node bindings/js_conformance.mjs bindings/wasm/pkg/node/dedup_wasm.js conformance/vectors.json
