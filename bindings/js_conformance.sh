#!/bin/sh
# Verifica i binding Node e WebAssembly sugli stessi vettori di conformità.
set -e
cd "$(dirname "$0")/.."
cargo build -q --release -p dedup-node
cp target/release/libdedup_node.dylib bindings/node/dedup.node
cargo build -q --release -p dedup-wasm --target wasm32-unknown-unknown
wasm-bindgen --target nodejs --out-dir bindings/wasm/pkg target/wasm32-unknown-unknown/release/dedup_wasm.wasm
node bindings/js_conformance.mjs bindings/node/dedup.node conformance/vectors.json
node bindings/js_conformance.mjs bindings/wasm/pkg/dedup_wasm.js conformance/vectors.json
